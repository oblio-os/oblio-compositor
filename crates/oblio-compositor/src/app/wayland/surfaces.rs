// The pictures apps draw.

use smithay::{
    backend::renderer::utils::on_commit_buffer_handler,
    delegate_compositor, delegate_shm, delegate_viewporter,
    reexports::wayland_server::{
        Client,
        backend::ClientData,
        protocol::{wl_buffer::WlBuffer, wl_surface::WlSurface},
    },
    wayland::{
        buffer::BufferHandler,
        compositor::{CompositorClientState, CompositorHandler, CompositorState, add_pre_commit_hook},
        shm::{ShmHandler, ShmState},
    },
};

use crate::app::Oblio;

/// What we keep for each connected app.
pub struct ClientState {
    /// It hears more than an app does, and only that one can draw things like bars.
    is_the_shell: bool,
    compositor: CompositorClientState,
}
impl ClientData for ClientState {}

impl ClientState {
    pub fn new(is_the_shell: bool) -> Self {
        Self { is_the_shell, compositor: CompositorClientState::default() }
    }

    /// What only the shell may use, others don't even see. When they ask for it anyway, they're cut off.
    pub(super) fn is_the_shell(app: &Client) -> bool {
        app.get_data::<Self>().is_some_and(|app| app.is_the_shell)
    }
}

impl CompositorHandler for Oblio {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.wayland.compositor
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client.get_data::<ClientState>().expect("every app gets one when it connects").compositor
    }

    /// Whatever an app does with a surface, we look at it first. Once for each surface: it can be a window, go away, and be one again.
    fn new_surface(&mut self, surface: &WlSurface) {
        add_pre_commit_hook::<Self, _>(surface, |oblio, _, surface| {
            oblio.app_draws(surface);
            oblio.layers.look_after(surface);
        });
    }

    /// An app has a new picture ready. For something new there's no picture yet: the app asks what it should look like.
    fn commit(&mut self, surface: &WlSurface) {
        on_commit_buffer_handler::<Self>(surface);
        self.window_has_news(surface);
        self.popup_has_news(surface);
        self.layers.learn(surface);
        self.app_drew(surface);
    }
}
delegate_compositor!(Oblio);

impl BufferHandler for Oblio {
    fn buffer_destroyed(&mut self, _buffer: &WlBuffer) {}
}

impl ShmHandler for Oblio {
    fn shm_state(&self) -> &ShmState {
        &self.wayland.shm
    }
}
delegate_shm!(Oblio);
// An app can show its picture in another size than it drew it. For one colour, one pixel is enough.
delegate_viewporter!(Oblio);
