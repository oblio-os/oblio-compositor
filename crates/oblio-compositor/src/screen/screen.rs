use std::{error::Error, mem, time::Instant};

use oblio_settings::Theme;
use oblio_world::Fit;
use smithay::{
    backend::allocator::dmabuf::Dmabuf,
    backend::renderer::{
        ImportDma,
        element::{Kind, memory::MemoryRenderBufferRenderElement},
        gles::GlesError,
        utils::import_surface_tree,
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Physical, Point, Size},
};

use super::{
    border::{Border, Outline, Programs},
    canvas::Canvas,
    cursor::Cursor,
    fill::{Fills, Whose},
    part::Part,
    thing::{Thing, things_of},
};
use crate::{
    host::{Card, Host},
    theme::drawn,
    title_bar::{Painter, TitleBar},
};

/// Everything that makes a picture what it is. Two that are equal look the same, as long as no app has drawn something new.
#[derive(PartialEq)]
pub struct Look {
    pub size: Size<i32, Physical>,
    pub theme: Theme,
    pub scene: Scene,
    pub cursor: Cursor,
}

/// All there is to draw, everywhere the one in front first.
#[derive(PartialEq)]
pub struct Scene {
    /// In front of the windows, like bars and their menus.
    pub front: Vec<Drawing>,
    pub windows: Vec<Picture>,
    /// Windows that are gone, but still on the screen until others fill their place.
    pub leaving: Vec<u64>,
    pub outline: Option<Outline>,
    /// Behind them, like the wallpaper.
    pub back: Vec<Drawing>,
}

/// What a program drew, and where it goes. We put nothing around it.
#[derive(PartialEq)]
pub struct Drawing {
    pub surface: WlSurface,
    pub fit: Fit,
}

/// An app's window: what it drew, where that goes, and what we draw around it.
#[derive(PartialEq)]
pub struct Picture {
    pub window: u64,
    pub surface: WlSurface,
    /// Where the part that counts starts in it. Before that is only a shadow, for example.
    pub skip: Point<i32, Logical>,
    pub fit: Fit,
    pub border: Border,
    pub bar: Option<TitleBar>,
    /// Its menus and tooltips.
    pub popups: Vec<Drawing>,
}

/// A window, ready to be drawn.
struct Ready {
    window: u64,
    /// The one in front first.
    things: Vec<Thing>,
}

/// Draws on what we run on.
pub struct Screen {
    host: Host,
    painter: Painter,
    programs: Programs,
    fills: Fills,
    /// The windows in the last picture, with everything it takes to draw them again. Also when their app is gone.
    last: Vec<Ready>,
}

impl Screen {
    pub fn new(mut host: Host) -> Result<Self, GlesError> {
        let programs = Programs::new(host.renderer())?;
        // Everything we draw with is ready now. What the driver made it with stays in memory, unless we say that we're done with it.
        // SAFETY: if it's needed again after all, it starts again.
        host.renderer().with_context(|gl| unsafe { gl.ReleaseShaderCompiler() })?;
        // SAFETY: it only gives the system back what nobody uses. Otherwise that stays with us until we need it.
        unsafe { libc::malloc_trim(0) };
        Ok(Self { host, programs, fills: Fills::default(), painter: Painter::new(), last: Vec::new() })
    }

    /// How big it is at this moment. It can change any time.
    pub fn size(&self) -> Size<i32, Physical> {
        self.host.size()
    }

    pub fn refresh(&self) -> i32 {
        self.host.refresh()
    }

    /// Can it take a picture now?
    pub fn is_ready(&self) -> bool {
        self.host.is_ready()
    }

    /// When it's time to stop waiting for that.
    pub fn too_long_at(&self) -> Option<Instant> {
        self.host.too_long_at()
    }

    /// Stop waiting when it's time. Returns whether the last picture may be gone because of it.
    pub fn starts_over(&mut self, now: Instant) -> bool {
        self.host.starts_over(now)
    }

    /// We draw the cursor ourselves, so the desktop we run in must hide its own. Unless we have none.
    fn hide_other_cursor(&self, cursor: &Cursor) {
        self.host.set_other_cursor(if let Cursor::NoTheme(icon) = cursor { Some(*icon) } else { None });
    }

    /// The graphics card that draws, if it's a real one. An app can draw on it too, and hand over the result as it is.
    pub fn card(&mut self) -> Option<Card> {
        self.host.card()
    }

    /// What a test sees of it.
    #[cfg(test)]
    pub fn nowhere(&mut self) -> Option<&mut crate::host::Nowhere> {
        if let Host::Nowhere(nowhere) = &mut self.host { Some(nowhere) } else { None }
    }

    /// Can the card read this picture that an app drew on it?
    pub fn read(&mut self, picture: &Dmabuf) -> Result<(), GlesError> {
        self.host.renderer().import_dmabuf(picture, None).map(drop)
    }

    /// Give the graphics card what an app drew. That's the slow part of drawing, and it doesn't depend on the screen's size.
    pub fn load(&mut self, surface: &WlSurface) -> Result<(), GlesError> {
        import_surface_tree(self.host.renderer(), surface)
    }

    /// Show this. Only what's different from the last picture is drawn. Returns whether there was anything.
    pub fn draw(&mut self, look: &Look) -> Result<bool, Box<dyn Error>> {
        let Look { size, theme, scene, cursor } = look;
        self.hide_other_cursor(cursor);
        self.fills.next_picture();
        let canvas = Canvas { size: *size, turned: self.host.turned() };
        let mut windows = self.windows(theme, scene, canvas)?;
        // They're behind the others: those are in front of where it was, or don't touch it.
        windows.extend(mem::take(&mut self.last).into_iter().filter(|old| scene.leaving.contains(&old.window)));

        let cursor = cursor.things(self.host.renderer())?;
        let (front, back) = (self.drawings(&scene.front), self.drawings(&scene.back));
        let between = windows.iter().flat_map(|window| &window.things);
        let everything: Vec<&Thing> = cursor.iter().chain(&front).chain(between).chain(&back).collect();
        let shown = self.host.show(&everything, drawn(theme.background))?;
        self.last = windows;
        Ok(shown)
    }

    /// Put every window in its place, and paint the title bars that changed.
    fn windows(&mut self, theme: &Theme, scene: &Scene, canvas: Canvas) -> Result<Vec<Ready>, GlesError> {
        let mut windows = Vec::new();
        for picture in &scene.windows {
            let outline = scene.outline.filter(|outline| outline.window == picture.window);
            let things = self.things(theme, picture, outline, canvas)?;
            windows.push(Ready { window: picture.window, things });
        }
        let bars = scene.windows.iter().filter_map(|picture| Some(picture.bar.as_ref()?.window));
        self.painter.keep_only(&bars.collect::<Vec<u64>>());
        Ok(windows)
    }

    /// All there is of a window, the one in front first. The outline is behind it.
    fn things(
        &mut self,
        theme: &Theme,
        picture: &Picture,
        outline: Option<Outline>,
        canvas: Canvas,
    ) -> Result<Vec<Thing>, GlesError> {
        let Picture { window, surface, skip, fit, border, bar, popups } = picture;
        // A popup may stick out of its window. The rest may not.
        let mut things = self.drawings(popups);
        let corners = Some(self.programs.corners(border, canvas));
        let renderer = self.host.renderer();
        if let Some(bar) = bar {
            let painted = self.painter.picture(bar, theme);
            let (corner, kind) = ((f64::from(bar.place.x), f64::from(bar.place.y)), Kind::Unspecified);
            let picture =
                MemoryRenderBufferRenderElement::from_buffer(renderer, corner, &painted, None, None, None, kind)?;
            things.push(Thing::Ours(Part { picture, stretched: false, corners: corners.clone() }));
        }
        // Where the part that counts starts.
        let start = (fit.start.0 - skip.x, fit.start.1 - skip.y);
        for mut thing in things_of(renderer, surface, &Fit { start, ..*fit }, Kind::Unspecified) {
            if let Thing::Apps(part) = &mut thing {
                part.corners.clone_from(&corners);
            }
            things.push(thing);
        }
        let mut fill =
            |whose, shape| things.push(Thing::Fill(self.fills.fill(whose, shape, &self.programs.fill, canvas)));
        fill(Whose::Window(*window), border.shape());
        if let Some(Outline { border, .. }) = outline {
            fill(Whose::Outline, border.shape());
            fill(Whose::InsideOutline, border.inside());
        }
        Ok(things)
    }

    fn drawings(&mut self, drawings: &[Drawing]) -> Vec<Thing> {
        let renderer = self.host.renderer();
        let things = |drawing: &Drawing| things_of(renderer, &drawing.surface, &drawing.fit, Kind::Unspecified);
        drawings.iter().flat_map(things).collect()
    }
}
