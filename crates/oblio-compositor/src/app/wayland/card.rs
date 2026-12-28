// Pictures that apps draw on the graphics card. They hand over the picture itself, and nobody has to copy it.

use std::error::Error;

use smithay::{
    backend::allocator::dmabuf::{Dmabuf, DmabufSource},
    delegate_dmabuf,
    reexports::{
        calloop::Interest,
        wayland_server::{DisplayHandle, protocol::wl_surface::WlSurface},
    },
    wayland::{
        compositor::{BufferAssignment, SurfaceAttributes, with_states},
        dmabuf::{DmabufFeedbackBuilder, DmabufGlobal, DmabufHandler, DmabufState, ImportNotifier, get_dmabuf},
    },
};

use crate::{app::Oblio, host::Card};

pub struct CardPictures {
    state: DmabufState,
    /// Apps made these, and want to know whether we can read them.
    asked: Vec<(Dmabuf, ImportNotifier)>,
}

impl CardPictures {
    pub fn new() -> Self {
        Self { state: DmabufState::new(), asked: Vec::new() }
    }

    /// Tell apps which card draws the screen, and what it can read. Without this they copy everything through normal memory.
    pub fn offer(&mut self, card: &Card, display: &DisplayHandle) -> Result<(), Box<dyn Error>> {
        let about = DmabufFeedbackBuilder::new(card.number, card.reads.clone()).build()?;
        self.state.create_global_with_default_feedback::<Oblio>(display, &about);
        Ok(())
    }

    /// Each app hears whether the card can read its picture. When it can't, that's only a problem for that app.
    pub fn answer(&mut self, mut can_read: impl FnMut(&Dmabuf) -> bool) {
        for (picture, app) in self.asked.drain(..) {
            if can_read(&picture) {
                // It only fails when the app is gone.
                let _ = app.successful::<Oblio>();
            } else {
                app.failed();
            }
        }
    }
}

/// The card may still be drawing the picture that an app just handed over here. Then this is what tells when it's finished.
pub fn still_drawing(surface: &WlSurface) -> Option<DmabufSource> {
    let picture =
        with_states(surface, |states| match &states.cached_state.get::<SurfaceAttributes>().pending().buffer {
            Some(BufferAssignment::NewBuffer(buffer)) => get_dmabuf(buffer).ok().cloned(),
            _ => None,
        });
    DmabufSource::new(picture?, Interest::READ).ok()
}

impl DmabufHandler for Oblio {
    fn dmabuf_state(&mut self) -> &mut DmabufState {
        &mut self.wayland.card_pictures.state
    }

    fn dmabuf_imported(&mut self, _: &DmabufGlobal, picture: Dmabuf, app: ImportNotifier) {
        self.wayland.card_pictures.asked.push((picture, app));
    }
}
delegate_dmabuf!(Oblio);
