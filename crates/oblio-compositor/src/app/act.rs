use super::Oblio;
use crate::{
    apps,
    host::Card,
    request::{Folder, Request},
    settings::DefaultApp,
    window::AppWindow,
};

impl Oblio {
    /// The one door: whoever asks for something, it goes through here, and it gets written down. This knows who does it, and never how.
    ///
    /// A new thing that you can ask for is a new line here. Nobody has to be told of what it changes: `tell.rs` does that.
    pub(super) fn act(&mut self, request: impl Into<Request>) {
        let request = request.into();
        // What the world does, it writes down itself.
        if !matches!(request, Request::World(_)) {
            self.log.note(&format!("{request:?}"), &self.world);
        }
        match request {
            Request::World(action) => {
                self.world.act(action.clone());
                self.save_title_bars(&action);
            }
            Request::Open(which, folder) => self.open_default(which, folder),
            Request::AskToClose(id) => self.windows.get(id).into_iter().for_each(AppWindow::ask_to_close),
            Request::GoToTerminal(number) => self.terminals.go_to(number),
        }
    }

    /// Open the app that you chose for this in the settings.
    fn open_default(&self, which: DefaultApp, Folder(folder): Folder) {
        let id = self.settings.default_apps.id(which);
        let card = self.card.as_ref().and_then(Card::for_apps);
        let hears =
            [("WAYLAND_DISPLAY", self.socket.clone())].into_iter().chain(self.mouse.theme_for_apps()).chain(card);
        if let Err(error) = apps::open(id, folder.as_deref(), hears) {
            oblio_say::say!("can't open {id}: {error}");
        }
    }
}
