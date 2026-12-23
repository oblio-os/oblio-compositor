// Who draws the frame around a window: always us. Apps shouldn't draw a title bar.
//
// There are two ways to talk about that, and apps know one or the other. Some apps want their own bar anyway, because their
// buttons are in it. We remember which.

use smithay::{
    delegate_kde_decoration, delegate_xdg_decoration,
    reexports::{
        wayland_protocols::xdg::decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode,
        wayland_protocols_misc::server_decoration::server::org_kde_kwin_server_decoration::{
            Mode as KdeMode, OrgKdeKwinServerDecoration,
        },
        wayland_server::{WEnum, protocol::wl_surface::WlSurface},
    },
    wayland::shell::{
        kde::decoration::{KdeDecorationHandler, KdeDecorationState},
        xdg::{ToplevelSurface, decoration::XdgDecorationHandler},
    },
};

use crate::app::Oblio;

impl XdgDecorationHandler for Oblio {
    fn new_decoration(&mut self, window: ToplevelSurface) {
        self.we_draw_the_frame(&window, false);
    }
    fn request_mode(&mut self, window: ToplevelSurface, mode: Mode) {
        self.we_draw_the_frame(&window, mode == Mode::ClientSide);
    }
    fn unset_mode(&mut self, window: ToplevelSurface) {
        self.we_draw_the_frame(&window, false);
    }
}
delegate_xdg_decoration!(Oblio);

impl KdeDecorationHandler for Oblio {
    fn kde_decoration_state(&self) -> &KdeDecorationState {
        &self.wayland.frames
    }
    fn new_decoration(&mut self, window: &WlSurface, _: &OrgKdeKwinServerDecoration) {
        self.wants_its_own_bar(window, false);
    }
    fn request_mode(&mut self, window: &WlSurface, frame: &OrgKdeKwinServerDecoration, mode: WEnum<KdeMode>) {
        if let WEnum::Value(mode) = mode {
            // The answer has to be the same, or some apps keep asking.
            frame.mode(mode);
            self.wants_its_own_bar(window, mode == KdeMode::Client);
        }
    }
}
delegate_kde_decoration!(Oblio);

impl Oblio {
    fn we_draw_the_frame(&mut self, window: &ToplevelSurface, wants_its_own: bool) {
        window.with_pending_state(|state| state.decoration_mode = Some(Mode::ServerSide));
        self.wants_its_own_bar(window.wl_surface(), wants_its_own);
    }

    fn wants_its_own_bar(&mut self, surface: &WlSurface, its_own: bool) {
        if let Some(window) = self.windows.iter().find(|window| window.surface.wl_surface() == surface) {
            self.world.draws_its_own_bar(window.id, its_own);
            self.changed = true;
        }
    }
}
