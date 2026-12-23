use std::{error::Error, mem};

use oblio_world::Fit;
use smithay::{
    backend::{
        egl::{context::GlAttributes, ffi::egl},
        renderer::{
            Frame, Renderer,
            element::{
                Kind, RenderElement,
                memory::MemoryRenderBufferRenderElement,
                surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
                utils::RescaleRenderElement,
            },
            gles::{GlesError, GlesFrame, GlesRenderer},
            utils::import_surface_tree,
        },
        winit::{self, WinitEventLoop, WinitGraphicsBackend},
    },
    reexports::{
        wayland_server::protocol::wl_surface::WlSurface,
        winit::{dpi::LogicalSize, window::Window},
    },
    utils::{Logical, Physical, Point, Rectangle, Size, Transform},
};

use super::{
    border::{Border, BorderPrograms},
    cursor::Cursor,
};
use crate::{
    theme::Theme,
    title_bar::{Painter, TitleBar},
};

/// All there is to draw, everywhere the one in front first.
pub struct Scene {
    /// In front of the windows, like bars and their menus.
    pub front: Vec<Drawing>,
    pub windows: Vec<Picture>,
    /// Windows that are gone, but still on the screen until others fill their place.
    pub leaving: Vec<u64>,
    /// Behind them, like the wallpaper.
    pub back: Vec<Drawing>,
}

/// What a program drew, and where it goes. We put nothing around it.
pub struct Drawing {
    pub surface: WlSurface,
    pub fit: Fit,
}

/// An app's window: what it drew, where that goes, and what we draw around it.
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

/// What a program drew, in its place.
type Part = RescaleRenderElement<WaylandSurfaceRenderElement<GlesRenderer>>;

/// A window in its place, ready to be drawn.
struct Ready {
    window: u64,
    parts: Vec<Part>,
    border: Border,
    bar: Option<MemoryRenderBufferRenderElement<GlesRenderer>>,
    popups: Vec<Part>,
}

/// What we draw on. For now that's a window on the desktop we run in.
pub struct Screen {
    window: WinitGraphicsBackend<GlesRenderer>,
    painter: Painter,
    borders: BorderPrograms,
    /// The windows in the last picture, with everything it takes to draw them again. Also when their app is gone.
    last: Vec<Ready>,
}

impl Screen {
    /// The screen, and what the person does with it.
    pub fn open() -> Result<(Self, WinitEventLoop), Box<dyn Error>> {
        // Our own window goes through X11 when it can: on Wayland, showing a picture can hold everything else up.
        // Apps inside are not affected.
        if std::env::var_os("DISPLAY").is_some() {
            // SAFETY: nothing else runs yet that could be reading it.
            unsafe { std::env::remove_var("WAYLAND_DISPLAY") };
        }
        // "Transparent" because Smithay draws in a format that has transparency, and NVIDIA refuses to mix the two on X11.
        // Nothing shines through: the background is solid.
        let size = LogicalSize::new(1280, 800);
        let window = Window::default_attributes().with_title("Oblio").with_inner_size(size).with_transparent(true);
        // Smithay's own choice for `cargo run` is a slower debug mode.
        let graphics = GlAttributes { version: (3, 0), profile: None, debug: false, vsync: false };

        let (mut window, person) = winit::init_from_attributes_with_gl_attr::<GlesRenderer>(window, graphics)?;
        let borders = BorderPrograms::new(window.renderer())?;
        Ok((Self { window, borders, painter: Painter::new(), last: Vec::new() }, person))
    }

    /// How big it is at this moment. It can change any time.
    pub fn size(&self) -> Size<i32, Physical> {
        self.window.window_size()
    }

    /// We draw the cursor ourselves, so the desktop we run in must hide its own. Unless we have none.
    pub fn hide_other_cursor(&self, cursor: &Cursor) {
        let window = self.window.window();
        if let Cursor::NoTheme(icon) = cursor {
            window.set_cursor(*icon);
        }
        window.set_cursor_visible(matches!(cursor, Cursor::NoTheme(_)));
    }

    /// Give the graphics card what an app drew. That's the slow part of drawing, and it doesn't depend on the screen's size.
    pub fn load(&mut self, surface: &WlSurface) -> Result<(), GlesError> {
        import_surface_tree(self.window.renderer(), surface)
    }

    /// Draw everything, from back to front, with the cursor on top.
    pub fn draw(
        &mut self,
        size: Size<i32, Physical>,
        theme: &Theme,
        scene: &Scene,
        cursor: &Cursor,
    ) -> Result<(), Box<dyn Error>> {
        let mut ready = self.prepare(theme, &scene.windows)?;
        // They're behind the others: those are in front of where it was, or don't touch it.
        ready.extend(mem::take(&mut self.last).into_iter().filter(|old| scene.leaving.contains(&old.window)));
        let (front, back) = (self.parts(&scene.front), self.parts(&scene.back));
        let cursor = cursor.prepare(self.window.renderer())?;
        {
            let (renderer, mut canvas) = self.window.bind()?;
            let mut frame = renderer.render(&mut canvas, size, Transform::Flipped180)?;
            frame.clear(theme.background, &[Rectangle::from_size(size)])?;
            for part in back.iter().rev() {
                draw_part(&mut frame, part)?;
            }
            for Ready { parts, border, bar, popups, .. } in ready.iter().rev() {
                self.borders.draw(&mut frame, border, size)?;
                self.borders.cut(&mut frame, border, size);
                for part in parts.iter().rev() {
                    draw_part(&mut frame, part)?;
                }
                if let Some(bar) = bar {
                    draw_part(&mut frame, bar)?;
                }
                self.borders.stop_cutting(&mut frame);
                // A popup may stick out of its window.
                for part in popups.iter().rev() {
                    draw_part(&mut frame, part)?;
                }
            }
            for part in front.iter().rev() {
                draw_part(&mut frame, part)?;
            }
            cursor.draw(&mut frame)?;
            let _ = frame.finish()?;
        }
        self.last = ready;
        self.window.submit(None)?;
        self.dont_wait()
    }

    /// Put everything in its place, and paint the title bars that changed.
    fn prepare(&mut self, theme: &Theme, pictures: &[Picture]) -> Result<Vec<Ready>, GlesError> {
        let mut ready = Vec::new();
        for Picture { window, surface, skip, fit, border, bar, popups } in pictures {
            let popups = self.parts(popups);
            let renderer = self.window.renderer();
            let parts = parts_of(renderer, surface, fit, *skip);
            let bar = bar.as_ref().map(|bar| {
                let picture = self.painter.picture(bar, theme);
                let corner = (f64::from(bar.place.x), f64::from(bar.place.y));
                let kind = Kind::Unspecified;
                MemoryRenderBufferRenderElement::from_buffer(renderer, corner, &picture, None, None, None, kind)
            });
            ready.push(Ready { window: *window, parts, border: *border, bar: bar.transpose()?, popups });
        }
        let windows: Vec<u64> = pictures.iter().filter_map(|picture| Some(picture.bar.as_ref()?.window)).collect();
        self.painter.keep_only(&windows);
        Ok(ready)
    }

    fn parts(&mut self, drawings: &[Drawing]) -> Vec<Part> {
        let renderer = self.window.renderer();
        drawings
            .iter()
            .flat_map(|Drawing { surface, fit }| parts_of(renderer, surface, fit, Point::default()))
            .collect()
    }

    /// Hand over a picture and carry on. Otherwise the graphics driver makes us stand still until the screen is ready, up to
    /// 17 ms for every picture. Smithay has a setting for this, but doesn't pass it on. It only works after the first picture.
    fn dont_wait(&mut self) -> Result<(), Box<dyn Error>> {
        let display = self.window.renderer().egl_context().display().get_display_handle();
        // SAFETY: the display is open for as long as we hold its handle.
        let done = unsafe { egl::SwapInterval(**display, 0) };
        if done == egl::FALSE { Err("the graphics driver won't stop waiting for the screen".into()) } else { Ok(()) }
    }
}

/// What a program drew, put in its place. Skip is where the part that counts starts in it.
fn parts_of(renderer: &mut GlesRenderer, surface: &WlSurface, fit: &Fit, skip: Point<i32, Logical>) -> Vec<Part> {
    let corner = Point::from(fit.corner);
    let start = corner + Point::from(fit.start) - skip.to_physical(1);
    let parts: Vec<WaylandSurfaceRenderElement<GlesRenderer>> =
        render_elements_from_surface_tree(renderer, surface, start, 1.0, 1.0, Kind::Unspecified);
    parts.into_iter().map(|part| RescaleRenderElement::from_element(part, corner, fit.stretch)).collect()
}

/// Draw one picture as if every pixel may be see-through. Where the app says it isn't, the graphics card would take a shortcut,
/// and that would leave black corners.
pub(super) fn draw_part(
    frame: &mut GlesFrame<'_, '_>,
    part: &impl RenderElement<GlesRenderer>,
) -> Result<(), GlesError> {
    let place = part.geometry(1.0.into());
    part.draw(frame, part.src(), place, &[Rectangle::from_size(place.size)], &[])
}
