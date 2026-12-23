// The pictures apps draw.

use smithay::{
    backend::renderer::utils::on_commit_buffer_handler,
    delegate_compositor, delegate_shm,
    reexports::wayland_server::{
        Client,
        backend::ClientData,
        protocol::{wl_buffer::WlBuffer, wl_surface::WlSurface},
    },
    wayland::{
        buffer::BufferHandler,
        compositor::{CompositorClientState, CompositorHandler, CompositorState},
        shm::{ShmHandler, ShmState},
    },
};

use super::drawn_size;
use crate::app::Oblio;

/// What we keep for each connected app.
#[derive(Default)]
pub struct ClientState {
    compositor: CompositorClientState,
}
impl ClientData for ClientState {}

impl CompositorHandler for Oblio {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.wayland.compositor
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client.get_data::<ClientState>().expect("every app gets one when it connects").compositor
    }

    /// An app has a new picture ready. For something new there's no picture yet: the app asks what it should look like.
    fn commit(&mut self, surface: &WlSurface) {
        let before = drawn_size(surface);
        on_commit_buffer_handler::<Self>(surface);
        // A popup appeared or changed its size, maybe right under the pointer.
        if drawn_size(surface) != before && self.popups.find(surface).is_some() {
            self.look_again();
        }
        self.window_has_news(surface);
        self.tell_popup_its_place(surface);
        self.layer_has_news(surface);
        // What you can't see doesn't cost a new picture.
        self.changed |= !self.is_hidden(surface);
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
