use std::{env, error::Error};

use smithay::{
    backend::renderer::{
        gles::{GlesRenderer, GlesTarget},
        sync::SyncPoint,
    },
    input::pointer::CursorIcon,
    reexports::calloop::LoopHandle,
    utils::{Physical, Size, Transform},
};

use super::{News, Terminals, real, window};

/// Something to draw on. You draw a picture on what `canvas` gives, and then you `show` it.
#[expect(clippy::large_enum_variant, reason = "there's only one of it")]
pub enum Host {
    Window(window::Window),
    Real(real::Screen),
}

/// Hears what happens outside.
#[expect(clippy::large_enum_variant, reason = "there's only one of it")]
pub enum Listener {
    Window(window::Listener),
    Real(real::Listener),
}

/// We may use what we run on.
pub enum Turn {
    Window,
    Real(real::Turn),
}

impl Turn {
    /// Inside another desktop we're a window. Without one, we take the screen, the keyboard and the mouse. That can only be when
    /// you're not in a text terminal, so this can take as long as you want.
    pub fn wait() -> Result<Self, Box<dyn Error>> {
        let another_desktop = ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|name| env::var_os(name).is_some());
        Ok(if another_desktop { Self::Window } else { Self::Real(real::Turn::wait()?) })
    }
}

impl Host {
    pub fn open(turn: Turn) -> Result<(Self, Listener, Terminals), Box<dyn Error>> {
        match turn {
            Turn::Window => {
                let (window, listener) = window::open()?;
                Ok((Self::Window(window), Listener::Window(listener), Terminals::none()))
            }
            Turn::Real(turn) => {
                let (screen, listener, terminals) = real::open(turn)?;
                Ok((Self::Real(screen), Listener::Real(listener), terminals))
            }
        }
    }

    /// How big it is at this moment. A window can change any time.
    pub fn size(&self) -> Size<i32, Physical> {
        match self {
            Self::Window(window) => window.size(),
            Self::Real(screen) => screen.size(),
        }
    }

    /// How many pictures it shows in 1000 seconds.
    pub fn refresh(&self) -> i32 {
        match self {
            Self::Window(_) => 60_000,
            Self::Real(screen) => screen.refresh(),
        }
    }

    /// Can it take a picture now? If not, there's news when it can.
    pub fn is_ready(&self) -> bool {
        match self {
            Self::Window(_) => true,
            Self::Real(screen) => screen.is_ready(),
        }
    }

    pub fn renderer(&mut self) -> &mut GlesRenderer {
        match self {
            Self::Window(window) => window.renderer(),
            Self::Real(screen) => screen.renderer(),
        }
    }

    /// What the next picture goes on.
    pub fn canvas(&mut self) -> Result<(&mut GlesRenderer, GlesTarget<'_>), Box<dyn Error>> {
        match self {
            Self::Window(window) => window.canvas(),
            Self::Real(screen) => screen.canvas(),
        }
    }

    /// Which way up the canvas is. A window counts its rows from the bottom.
    pub fn turned(&self) -> Transform {
        match self {
            Self::Window(_) => Transform::Flipped180,
            Self::Real(_) => Transform::Normal,
        }
    }

    /// The picture is finished once the graphics card is `done`.
    pub fn show(&mut self, done: SyncPoint) -> Result<(), Box<dyn Error>> {
        match self {
            Self::Window(window) => window.show(),
            Self::Real(screen) => screen.show(done),
        }
    }

    /// The cursor of the desktop we run in, if there is one.
    pub fn set_other_cursor(&self, cursor: Option<CursorIcon>) {
        if let Self::Window(window) = self {
            window.set_other_cursor(cursor);
        }
    }
}

impl Listener {
    /// From now on, `tell` hears it.
    pub fn listen<T: 'static>(self, on: &LoopHandle<'static, T>, tell: fn(&mut T, News)) -> Result<(), Box<dyn Error>> {
        match self {
            Self::Window(listener) => listener.listen(on, tell),
            Self::Real(listener) => listener.listen(on, tell),
        }
    }
}
