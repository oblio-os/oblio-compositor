use std::{env, error::Error, time::Instant};

use smithay::{
    backend::renderer::{Color32F, element::RenderElement, gles::GlesRenderer},
    input::pointer::CursorIcon,
    reexports::calloop::LoopHandle,
    utils::{Physical, Size, Transform},
};

use super::{Card, News, Terminals, Touchpads, real, window};

/// Something that shows pictures.
#[expect(clippy::large_enum_variant, reason = "there's only one of it")]
pub enum Host {
    Window(window::Window),
    Real(real::Screen),
    /// For the tests.
    #[cfg(test)]
    Nowhere(super::Nowhere),
}

/// Hears what happens outside.
#[expect(clippy::large_enum_variant, reason = "there's only one of it")]
pub enum Listener {
    Window(window::Listener),
    Real(real::Listener),
}

/// We may use what we run on.
#[expect(clippy::large_enum_variant, reason = "there's only one of it")]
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
    pub fn open(turn: Turn) -> Result<(Self, Listener, Terminals, Touchpads), Box<dyn Error>> {
        match turn {
            Turn::Window => {
                let (window, listener) = window::open()?;
                Ok((Self::Window(window), Listener::Window(listener), Terminals::none(), Touchpads::default()))
            }
            Turn::Real(turn) => {
                let (screen, listener, terminals, touchpads) = real::open(turn)?;
                Ok((Self::Real(screen), Listener::Real(listener), terminals, touchpads))
            }
        }
    }

    /// How big it is at this moment. A window can change any time.
    pub fn size(&self) -> Size<i32, Physical> {
        match self {
            Self::Window(window) => window.size(),
            Self::Real(screen) => screen.size(),
            #[cfg(test)]
            Self::Nowhere(nowhere) => nowhere.size(),
        }
    }

    /// How many pictures it shows in 1000 seconds.
    pub fn refresh(&self) -> i32 {
        match self {
            Self::Window(_) => 60_000,
            Self::Real(screen) => screen.refresh(),
            #[cfg(test)]
            Self::Nowhere(_) => 60_000,
        }
    }

    /// Can it take a picture now? If not, there's news when it can.
    pub fn is_ready(&self) -> bool {
        match self {
            Self::Window(_) => true,
            Self::Real(screen) => screen.is_ready(),
            #[cfg(test)]
            Self::Nowhere(_) => true,
        }
    }

    /// When it's time to stop waiting for that.
    pub fn too_long_at(&self) -> Option<Instant> {
        match self {
            Self::Window(_) => None,
            Self::Real(screen) => screen.too_long_at(),
            #[cfg(test)]
            Self::Nowhere(_) => None,
        }
    }

    /// Stop waiting when it's time. Returns whether the last picture may be gone because of it.
    pub fn starts_over(&mut self, now: Instant) -> bool {
        match self {
            Self::Window(_) => false,
            Self::Real(screen) => screen.starts_over(now),
            #[cfg(test)]
            Self::Nowhere(_) => false,
        }
    }

    pub fn renderer(&mut self) -> &mut GlesRenderer {
        match self {
            Self::Window(window) => window.renderer(),
            Self::Real(screen) => screen.renderer(),
            #[cfg(test)]
            Self::Nowhere(nowhere) => nowhere.renderer(),
        }
    }

    /// The graphics card that draws, if it's a real one.
    pub fn card(&mut self) -> Option<Card> {
        Card::of(self.renderer())
    }

    /// Which way up the canvas is. A window counts its rows from the bottom.
    pub fn turned(&self) -> Transform {
        match self {
            Self::Window(_) => Transform::Flipped180,
            Self::Real(_) => Transform::Normal,
            #[cfg(test)]
            Self::Nowhere(_) => Transform::Normal,
        }
    }

    /// Here's everything, the one in front first. Returns whether any of it is different from the last picture: otherwise nothing's drawn,
    /// and there's no news of it either.
    pub fn show<T: RenderElement<GlesRenderer>>(
        &mut self,
        things: &[T],
        background: Color32F,
    ) -> Result<bool, Box<dyn Error>> {
        match self {
            Self::Window(window) => window.show(things, background),
            Self::Real(screen) => screen.show(things, background),
            #[cfg(test)]
            Self::Nowhere(nowhere) => nowhere.show(things, background),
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
