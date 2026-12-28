use std::rc::Rc;

use oblio_world::Fit;
use smithay::{
    backend::renderer::{
        element::{
            Kind,
            memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
        },
        gles::{GlesError, GlesRenderer},
    },
    input::pointer::CursorIcon,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
};

use super::{
    part::Part,
    thing::{Thing, things_of},
};

/// The cursor, on top of everything. The corner is where its picture starts.
pub enum Cursor {
    Hidden,
    /// From the cursor theme.
    Theme {
        picture: Rc<MemoryRenderBuffer>,
        corner: Point<i32, Logical>,
    },
    /// An app drew it.
    App {
        surface: WlSurface,
        corner: Point<i32, Logical>,
    },
    /// There's no cursor theme at all. The desktop we run in has one.
    NoTheme(CursorIcon),
}

impl PartialEq for Cursor {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Hidden, Self::Hidden) => true,
            // Each picture of a theme is read once, so it's the same one or it isn't.
            (Self::Theme { picture, corner }, Self::Theme { picture: other, corner: there }) => {
                Rc::ptr_eq(picture, other) && corner == there
            }
            (Self::App { surface, corner }, Self::App { surface: other, corner: there }) => {
                surface == other && corner == there
            }
            (Self::NoTheme(icon), Self::NoTheme(other)) => icon == other,
            _ => false,
        }
    }
}

impl Cursor {
    pub(super) fn things(&self, renderer: &mut GlesRenderer) -> Result<Vec<Thing>, GlesError> {
        const KIND: Kind = Kind::Cursor;
        Ok(match self {
            Self::Hidden | Self::NoTheme(_) => Vec::new(),
            Self::Theme { picture, corner } => {
                let corner = corner.to_physical(1).to_f64();
                let part =
                    MemoryRenderBufferRenderElement::from_buffer(renderer, corner, picture, None, None, None, KIND);
                vec![Thing::Ours(Part { picture: part?, stretched: false, corners: None })]
            }
            Self::App { surface, corner } => things_of(renderer, surface, &Fit::exact((corner.x, corner.y)), KIND),
        })
    }
}
