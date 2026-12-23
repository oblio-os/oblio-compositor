use smithay::{
    backend::renderer::{
        element::{
            Kind,
            memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
            surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
        },
        gles::{GlesError, GlesFrame, GlesRenderer},
    },
    input::pointer::CursorIcon,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
};

use super::screen::draw_part;

/// The cursor, on top of everything. The corner is where its picture starts.
pub enum Cursor {
    Hidden,
    /// From the cursor theme.
    Theme {
        picture: MemoryRenderBuffer,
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

/// The cursor, ready to be drawn.
pub(super) enum ReadyCursor {
    Nothing,
    Theme(Box<MemoryRenderBufferRenderElement<GlesRenderer>>),
    App(Vec<WaylandSurfaceRenderElement<GlesRenderer>>),
}

impl Cursor {
    pub(super) fn prepare(&self, renderer: &mut GlesRenderer) -> Result<ReadyCursor, GlesError> {
        const KIND: Kind = Kind::Cursor;
        Ok(match self {
            Self::Hidden | Self::NoTheme(_) => ReadyCursor::Nothing,
            Self::Theme { picture, corner } => {
                let corner = corner.to_physical(1).to_f64();
                let part =
                    MemoryRenderBufferRenderElement::from_buffer(renderer, corner, picture, None, None, None, KIND);
                ReadyCursor::Theme(Box::new(part?))
            }
            Self::App { surface, corner } => {
                let corner = corner.to_physical(1);
                ReadyCursor::App(render_elements_from_surface_tree(renderer, surface, corner, 1.0, 1.0, KIND))
            }
        })
    }
}

impl ReadyCursor {
    pub(super) fn draw(&self, frame: &mut GlesFrame<'_, '_>) -> Result<(), GlesError> {
        match self {
            Self::Nothing => Ok(()),
            Self::Theme(part) => draw_part(frame, &**part),
            Self::App(parts) => parts.iter().rev().try_for_each(|part| draw_part(frame, part)),
        }
    }
}
