// The one place that tells everyone what's true now. What changes something doesn't have to say so, or know who should hear it: after
// everything that happens, this compares what each of them heard last with what's true, and tells them what's different.

use std::time::Instant;

use oblio_world::DesktopNumber;
use smithay::{
    backend::allocator::dmabuf::Dmabuf,
    reexports::wayland_server::{Display, protocol::wl_surface::WlSurface},
    utils::{Physical, SERIAL_COUNTER, Size},
};

use super::Oblio;
use crate::{layer::Layer, screen::Look, shell::News, window::AppWindow};

impl Oblio {
    /// Do what it's time for, and what the apps ask. It never waits for anything.
    /// `can_read` says whether the graphics card can read a picture that an app drew on it.
    pub fn round(
        &mut self,
        display: &mut Display<Self>,
        can_read: impl FnMut(&Dmabuf) -> bool,
    ) -> Result<(), std::io::Error> {
        // Every part that can have to wait for something hears what time it is.
        self.repeat.due(Instant::now()).into_iter().for_each(|shortcut| self.shortcut(shortcut));
        display.dispatch_clients(self)?;
        self.wayland.card_pictures.answer(can_read);
        self.stop_waiting_for_apps();
        self.tell();
        Ok(())
    }

    /// Who has the keyboard and the mouse, and what the shell shows.
    pub(super) fn tell(&mut self) {
        // A menu and what you hold are only there for as long as they make sense.
        self.close_old_menu();
        self.hold_on();
        self.tell_keyboard();
        self.tell_pointer();
        self.tell_shell();
    }

    fn tell_shell(&mut self) {
        // There are never that many.
        let number = |desktop: DesktopNumber| desktop.0.try_into().unwrap_or(u32::MAX);
        let on_screen = self.world.desktop();
        self.shells.tell(News {
            desktops: number(self.world.last_desktop()),
            on_screen: number(on_screen),
            tiles_new_windows: self.world.tiles_new_windows(on_screen),
            mistakes: self.mistakes.text(),
        });
    }

    fn tell_keyboard(&mut self) {
        let (keyboard, typing) = (self.wayland.keyboard.clone(), self.typing_in());
        if keyboard.current_focus() != typing {
            keyboard.set_focus(self, typing, SERIAL_COUNTER.next_serial());
        }
    }

    /// What hears the keys: an open menu, something like a launcher, or the window in use.
    fn typing_in(&self) -> Option<WlSurface> {
        let layer = || self.layers.in_use().map(Layer::surface).cloned();
        let window = || self.in_use().and_then(|id| self.windows.get(id)).map(AppWindow::surface).cloned();
        self.popups.typing_in().or_else(layer).or_else(window)
    }

    /// An app has something new on this surface. What you can't see doesn't cost a new picture.
    pub(super) fn app_drew(&mut self, surface: &WlSurface) {
        self.new_pixels |= !self.is_hidden(surface);
    }

    /// The rest goes at the pace of the screen: which tiles change, what each app hears about its windows, and what there is to see.
    /// Returns that, and whether there's more to tell the next time.
    ///
    /// `load` gives the screen what the apps drew, and says how big the screen is after that and how often it shows a picture. That
    /// can change any moment and loading is slow, so everything here uses this one size.
    pub fn next_look(&mut self, load: impl FnOnce(Vec<WlSurface>) -> (Size<i32, Physical>, i32)) -> (Look, bool) {
        self.change_tiles();
        self.direction_guide.show_in_time(Instant::now());
        let (size, refresh) = load(self.surfaces());
        self.resize(size, refresh);
        let more = self.tell_apps_their_state();
        self.layers.tell();
        // Something else can be under the mouse now.
        self.tell();
        (
            Look {
                size,
                theme: self.settings.theme.clone(),
                scene: self.scene(),
                cursor: self.mouse.cursor(self.world.holding()),
            },
            more,
        )
    }

    /// Is this another picture than the last one? The same things in the same places can have something new in them.
    pub fn is_new(&mut self, look: &Look, last: Option<&Look>) -> bool {
        std::mem::take(&mut self.new_pixels) || last != Some(look)
    }
}
