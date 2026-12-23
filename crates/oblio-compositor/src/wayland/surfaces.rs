// The pictures apps draw.

use smithay::{
    backend::renderer::utils::{on_commit_buffer_handler, with_renderer_surface_state},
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

    /// An app has a new picture ready. For a new window there's no picture yet: the app asks what it should look like.
    fn commit(&mut self, surface: &WlSurface) {
        let size = |surface| with_renderer_surface_state(surface, |state| state.surface_size()).flatten();
        let before = size(surface);
        on_commit_buffer_handler::<Self>(surface);
        // A popup appeared or changed its size, maybe right under the pointer.
        if size(surface) != before && self.popups.find(surface).is_some() {
            self.tell_pointer(0);
        }
        if let Some(window) = self.windows.iter_mut().find(|window| window.surface.wl_surface() == surface)
            // The window has another shape now, so something else may be under the pointer.
            && window.has_new_picture()
        {
            self.tell_pointer(0);
        }
        self.is_there_now(surface);
        self.tell_app_its_first_state(surface);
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
