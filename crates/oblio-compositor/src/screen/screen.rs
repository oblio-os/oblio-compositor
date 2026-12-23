use std::error::Error;

use smithay::{
    backend::{
        egl::{context::GlAttributes, ffi::egl},
        renderer::{
            Color32F, Frame, Renderer,
            element::{
                Kind,
                surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
            },
            gles::GlesRenderer,
            utils::draw_render_elements,
        },
        winit::{self, WinitEventLoop, WinitGraphicsBackend},
    },
    reexports::{
        wayland_server::protocol::wl_surface::WlSurface,
        winit::{dpi::LogicalSize, window::Window},
    },
    utils::{Logical, Physical, Point, Rectangle, Size, Transform},
};

const BACKGROUND: Color32F = Color32F::new(0.10, 0.11, 0.15, 1.0);

/// What an app drew, and where it goes.
pub struct Picture {
    pub surface: WlSurface,
    pub corner: Point<i32, Logical>,
}

/// What we draw on. For now that's a window on the desktop we run in.
pub struct Screen {
    window: WinitGraphicsBackend<GlesRenderer>,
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

        let (window, person) = winit::init_from_attributes_with_gl_attr::<GlesRenderer>(window, graphics)?;
        Ok((Self { window }, person))
    }

    pub fn size(&self) -> Size<i32, Physical> {
        self.window.window_size()
    }

    /// Draw the background, then the windows on it. The one in front goes first in the list.
    pub fn draw(&mut self, pictures: &[Picture]) -> Result<(), Box<dyn Error>> {
        let size = self.size();
        let everything = Rectangle::from_size(size);
        {
            let (renderer, mut canvas) = self.window.bind()?;
            let mut parts: Vec<WaylandSurfaceRenderElement<GlesRenderer>> = Vec::new();
            for Picture { surface, corner } in pictures {
                let corner = corner.to_physical(1);
                parts.extend(render_elements_from_surface_tree(renderer, surface, corner, 1.0, 1.0, Kind::Unspecified));
            }
            let mut frame = renderer.render(&mut canvas, size, Transform::Flipped180)?;
            frame.clear(BACKGROUND, &[everything])?;
            draw_render_elements(&mut frame, 1.0, &parts, &[everything])?;
            let _ = frame.finish()?;
        }
        self.window.submit(Some(&[everything]))?;
        self.dont_wait()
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
