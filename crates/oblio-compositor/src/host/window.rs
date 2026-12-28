// A window on the desktop we run in.

use std::{env, error::Error};

use smithay::{
    backend::{
        egl::{context::GlAttributes, ffi::egl},
        renderer::{Color32F, damage::OutputDamageTracker, element::RenderElement, gles::GlesRenderer},
        winit::{self, WinitEvent, WinitEventLoop, WinitGraphicsBackend},
    },
    input::pointer::CursorIcon,
    reexports::{
        calloop::LoopHandle,
        winit::{dpi::LogicalSize, window::Window as OtherWindow},
    },
    utils::{Physical, Size, Transform},
};

use super::News;

pub struct Window(WinitGraphicsBackend<GlesRenderer>);

pub struct Listener(WinitEventLoop);

pub(super) fn open() -> Result<(Window, Listener), Box<dyn Error>> {
    // Our own window goes through X11 when it can: on Wayland, showing a picture can hold everything else up.
    // Apps inside are not affected.
    if env::var_os("DISPLAY").is_some() {
        // SAFETY: nothing else runs yet that could be reading it.
        unsafe { env::remove_var("WAYLAND_DISPLAY") };
    }
    // "Transparent" because Smithay draws in a format that has transparency, and NVIDIA refuses to mix the two on X11.
    // Nothing shines through: the background is solid.
    let size = LogicalSize::new(1280, 800);
    let window = OtherWindow::default_attributes().with_title("Oblio").with_inner_size(size).with_transparent(true);
    // Smithay's own choice for `cargo run` is a slower debug mode.
    let graphics = GlAttributes { version: (3, 0), profile: None, debug: false, vsync: false };
    let (window, events) = winit::init_from_attributes_with_gl_attr::<GlesRenderer>(window, graphics)?;
    Ok((Window(window), Listener(events)))
}

impl Window {
    pub(super) fn size(&self) -> Size<i32, Physical> {
        self.0.window_size()
    }

    pub(super) fn renderer(&mut self) -> &mut GlesRenderer {
        self.0.renderer()
    }

    /// Always all of it. What's still there from the last picture depends on the desktop and the graphics driver, and a window is only for
    /// trying things.
    pub(super) fn show<T: RenderElement<GlesRenderer>>(
        &mut self,
        things: &[T],
        background: Color32F,
    ) -> Result<bool, Box<dyn Error>> {
        let mut everything = OutputDamageTracker::new(self.size(), 1.0, Transform::Flipped180);
        let (renderer, mut canvas) = self.0.bind()?;
        everything.render_output(renderer, &mut canvas, 0, things, background)?;
        drop(canvas);
        self.0.submit(None)?;
        self.dont_wait()?;
        Ok(true)
    }

    /// Hand over a picture and carry on. Otherwise the graphics driver makes us stand still until the screen is ready, up to
    /// 17 ms for every picture. Smithay has a setting for this, but doesn't pass it on. It only works after the first picture.
    fn dont_wait(&mut self) -> Result<(), Box<dyn Error>> {
        let display = self.0.renderer().egl_context().display().get_display_handle();
        // SAFETY: the display is open for as long as we hold its handle.
        let done = unsafe { egl::SwapInterval(**display, 0) };
        if done == egl::FALSE { Err("the graphics driver won't stop waiting for the screen".into()) } else { Ok(()) }
    }

    pub(super) fn set_other_cursor(&self, cursor: Option<CursorIcon>) {
        if let Some(icon) = cursor {
            self.0.window().set_cursor(icon);
        }
        self.0.window().set_cursor_visible(cursor.is_some());
    }
}

impl Listener {
    pub(super) fn listen<T: 'static>(
        self,
        on: &LoopHandle<'static, T>,
        tell: fn(&mut T, News),
    ) -> Result<(), Box<dyn Error>> {
        on.insert_source(self.0, move |event, _, told| match event {
            WinitEvent::Input(event) => tell(told, News::InWindow(event)),
            // The next picture asks for the size itself.
            WinitEvent::Resized { .. } | WinitEvent::Redraw => tell(told, News::DrawAgain),
            WinitEvent::CloseRequested => tell(told, News::Closed),
            WinitEvent::Focus(false) => tell(told, News::KeyboardGone),
            WinitEvent::Focus(true) => {}
        })
        .map_err(|failed| failed.error)?;
        Ok(())
    }
}
