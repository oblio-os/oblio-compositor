use std::{collections::VecDeque, error::Error};

use smithay::{
    backend::{
        allocator::Fourcc,
        egl::{EGLContext, EGLDevice, EGLDisplay},
        renderer::{
            Bind, Color32F, ExportMem, Offscreen,
            damage::OutputDamageTracker,
            element::{Element, Id, Kind, RenderElement, UnderlyingStorage},
            gles::{GlesError, GlesFrame, GlesRenderbuffer, GlesRenderer},
            utils::CommitCounter,
        },
    },
    reexports::wayland_server::protocol::wl_shm::Format,
    utils::{Buffer, Physical, Point, Rectangle, Scale, Size, Transform},
    wayland::shm::with_buffer_contents,
};

use super::last_picture::LastPicture;

/// As many as a graphics card uses in turn.
const CANVASES: usize = 3;

/// What's in a cursor, and where it is.
type Laid = (Id, CommitCounter, Rectangle<i32, Physical>);

/// A screen that nobody sees. It draws every picture twice: once only what's different, like a real screen, and once all of it. They have
/// to be the same, to the last pixel.
pub struct Nowhere {
    renderer: GlesRenderer,
    size: Size<i32, Physical>,
    different: OutputDamageTracker,
    /// The one that was used longest ago first.
    canvases: VecDeque<GlesRenderbuffer>,
    all: GlesRenderbuffer,
    /// What you see.
    pixels: Vec<u8>,
    /// Was the last picture another one than before it?
    pub is_new: bool,
    /// How much was drawn in all pictures together. 1 is the whole screen.
    pub drawn: f64,
    /// Leave the cursor out when a graphics card could lay it over the picture itself.
    lays_cursor: bool,
    last: LastPicture,
    /// The one that was left out of the last picture.
    laid: Option<Laid>,
}

impl Nowhere {
    /// The processor does the drawing, so that this is the same on every computer. Nothing when it doesn't know how.
    pub fn new(size: (i32, i32)) -> Option<Self> {
        let device = EGLDevice::enumerate().ok()?.find(EGLDevice::is_software)?;
        // SAFETY: nobody else uses this display.
        let display = unsafe { EGLDisplay::new(device) }.ok()?;
        // SAFETY: we only use it here, on one thread.
        let mut renderer = unsafe { GlesRenderer::new(EGLContext::new(&display).ok()?) }.ok()?;
        let mut canvas = || renderer.create_buffer(Fourcc::Abgr8888, size.into()).unwrap();
        let (canvases, all) = ((0..CANVASES).map(|_| canvas()).collect(), canvas());
        let different = OutputDamageTracker::new(size, 1.0, Transform::Normal);
        let (pixels, is_new, drawn) = (Vec::new(), false, 0.0);
        Some(Self {
            renderer,
            size: size.into(),
            different,
            canvases,
            all,
            pixels,
            is_new,
            drawn,
            lays_cursor: true,
            last: LastPicture::default(),
            laid: None,
        })
    }

    pub fn size(&self) -> Size<i32, Physical> {
        self.size
    }

    pub fn renderer(&mut self) -> &mut GlesRenderer {
        &mut self.renderer
    }

    /// Not every card can lay it.
    pub fn draws_the_cursor(&mut self) {
        self.lays_cursor = false;
        self.last.is_unknown();
    }

    pub fn show<T: RenderElement<GlesRenderer>>(
        &mut self,
        things: &[T],
        background: Color32F,
    ) -> Result<bool, Box<dyn Error>> {
        let looks_different = self.last.becomes(things, background, self.size);
        let Self { renderer, size, different, canvases, all, .. } = self;
        let first = things.first().filter(|first| self.lays_cursor && a_card_lays(*first, renderer));
        let laid = first.map(|cursor| (cursor.id().clone(), cursor.current_commit(), cursor.geometry(1.0.into())));
        let things = &things[usize::from(laid.is_some())..];
        let mut whole = OutputDamageTracker::new(*size, 1.0, Transform::Normal);
        let simply: Vec<Simply<T>> = things.iter().map(Simply).collect();
        draw(renderer, &mut whole, all, 0, &simply, background)?;
        let pixels = read(renderer, all, *size)?;
        let moved = self.laid != laid;
        self.is_new = self.pixels != pixels || moved;
        self.laid = laid;
        if !looks_different {
            assert!(!self.is_new, "it looks different, and we wouldn't have drawn it");
            return Ok(false);
        }

        // At the start there's nothing on them yet.
        let age = if self.pixels.is_empty() { 0 } else { CANVASES };
        let drawn = draw(renderer, different, &mut canvases[0], age, things, background)?;
        if let Some(places) = &drawn {
            let area: i64 = places.iter().map(|place| i64::from(place.size.w) * i64::from(place.size.h)).sum();
            self.drawn += area as f64 / (f64::from(size.w) * f64::from(size.h));
            // It's on the screen now, and the next picture goes on another one.
            canvases.rotate_left(1);
        }
        if age == 0 {
            for canvas in canvases.iter_mut().take(CANVASES - 1) {
                draw(renderer, different, canvas, 0, things, background)?;
            }
        }
        let seen = read(renderer, &mut canvases[CANVASES - 1], *size)?;
        same(&seen, &pixels, *size, drawn.as_deref());
        self.pixels = pixels;
        Ok(drawn.is_some() || moved)
    }
}

/// The biggest cursor that a common graphics card can lay over a picture.
const BIGGEST_CURSOR: i32 = 256;

/// What Smithay asks of a cursor before it gives it to the card: small, and plain pixels that it can copy as they are.
fn a_card_lays<T: RenderElement<GlesRenderer>>(thing: &T, renderer: &mut GlesRenderer) -> bool {
    let (size, src) = (thing.geometry(1.0.into()).size, thing.src());
    let as_it_is = src.loc == Point::default() && src.size == (f64::from(size.w), f64::from(size.h)).into();
    let plain = match thing.underlying_storage(renderer) {
        Some(UnderlyingStorage::Memory(memory)) => memory.format() == Fourcc::Argb8888,
        Some(UnderlyingStorage::Wayland(buffer)) => {
            with_buffer_contents(buffer, |_, _, about| about.format == Format::Argb8888).unwrap_or(false)
        }
        None => false,
    };
    let small = size.w <= BIGGEST_CURSOR && size.h <= BIGGEST_CURSOR;
    thing.kind() == Kind::Cursor && thing.transform() == Transform::Normal && small && as_it_is && plain
}

/// Draws it over what's behind it, without saying where you can't see through. A real screen skips what's behind there, and that has to
/// look the same.
struct Simply<'a, T>(&'a T);

impl<T: Element> Element for Simply<'_, T> {
    fn id(&self) -> &Id {
        self.0.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.0.current_commit()
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        self.0.src()
    }

    fn transform(&self) -> Transform {
        self.0.transform()
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.0.geometry(scale)
    }

    fn alpha(&self) -> f32 {
        self.0.alpha()
    }
}

impl<T: RenderElement<GlesRenderer>> RenderElement<GlesRenderer> for Simply<'_, T> {
    fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        place: Rectangle<i32, Physical>,
        different: &[Rectangle<i32, Physical>],
        _: &[Rectangle<i32, Physical>],
    ) -> Result<(), GlesError> {
        self.0.draw(frame, src, place, different, &[])
    }
}

type Places = Vec<Rectangle<i32, Physical>>;

/// Returns where it drew, if there was anything to draw.
fn draw<T: RenderElement<GlesRenderer>>(
    renderer: &mut GlesRenderer,
    tracker: &mut OutputDamageTracker,
    on: &mut GlesRenderbuffer,
    age: usize,
    things: &[T],
    background: Color32F,
) -> Result<Option<Places>, Box<dyn Error>> {
    let mut canvas = renderer.bind(on)?;
    Ok(tracker.render_output(renderer, &mut canvas, age, things, background)?.damage.cloned())
}

fn read(
    renderer: &mut GlesRenderer,
    from: &mut GlesRenderbuffer,
    size: Size<i32, Physical>,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let canvas = renderer.bind(from)?;
    let picture =
        renderer.copy_framebuffer(&canvas, Rectangle::from_size((size.w, size.h).into()), Fourcc::Abgr8888)?;
    Ok(renderer.map_texture(&picture)?.to_vec())
}

fn same(seen: &[u8], right: &[u8], size: Size<i32, Physical>, drawn: Option<&[Rectangle<i32, Physical>]>) {
    if seen == right {
        return;
    }
    let pixels = seen.chunks(4).zip(right.chunks(4)).enumerate();
    // A stretched picture that's drawn in pieces is rounded a bit differently. That's a 1 more or less, and nobody sees it.
    let differs = |seen: &[u8], right: &[u8]| seen.iter().zip(right).any(|(seen, right)| seen.abs_diff(*right) > 1);
    let wrong = pixels.filter(|(_, (seen, right))| differs(seen, right));
    let wrong: Vec<_> = wrong.map(|(at, pixel)| (at % size.w as usize, at / size.w as usize, pixel)).collect();
    assert!(wrong.is_empty(), "{} old pixels, like {:?}. Drawn: {drawn:?}", wrong.len(), &wrong[..wrong.len().min(5)]);
}
