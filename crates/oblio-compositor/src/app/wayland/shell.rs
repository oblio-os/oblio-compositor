// The shell listens, and asks.

use std::path::PathBuf;

use oblio_settings::DefaultApp;
use oblio_world::{Action, DesktopNumber};
use smithay::reexports::wayland_server::{Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, WEnum};

use super::ClientState;
use crate::{
    app::Oblio,
    request::{self, Folder},
    shell::{Kind, OblioShellV1, Request},
};

impl GlobalDispatch<OblioShellV1, ()> for Oblio {
    fn bind(
        oblio: &mut Self,
        _: &DisplayHandle,
        _: &Client,
        shell: New<OblioShellV1>,
        (): &(),
        start: &mut DataInit<'_, Self>,
    ) {
        oblio.shells.listens(start.init(shell, ()));
    }

    /// An app doesn't even see that it's there.
    fn can_view(app: Client, (): &()) -> bool {
        ClientState::is_the_shell(&app)
    }
}

impl Dispatch<OblioShellV1, ()> for Oblio {
    fn request(
        oblio: &mut Self,
        _: &Client,
        _: &OblioShellV1,
        request: Request,
        (): &(),
        _: &DisplayHandle,
        _: &mut DataInit<'_, Self>,
    ) {
        match request {
            Request::GoTo { desktop } => oblio.act(Action::GoTo(DesktopNumber(desktop.into()))),
            Request::OpenDefault { kind: WEnum::Value(kind), folder } => {
                let which = match kind {
                    Kind::Terminal => DefaultApp::Terminal,
                    Kind::Files => DefaultApp::Files,
                    Kind::Browser => DefaultApp::Browser,
                };
                let folder = Some(PathBuf::from(folder)).filter(|folder| folder.is_absolute());
                oblio.act(request::Request::Open(which, Folder(folder)));
            }
            // A newer shell can know kinds that we don't.
            Request::OpenDefault { kind: WEnum::Unknown(_), .. } => {}
        }
    }
}
