use oblio_world::Fit;
use smithay::{
    backend::renderer::{
        element::{
            Kind,
            memory::MemoryRenderBufferRenderElement,
            render_elements,
            surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
            utils::RescaleRenderElement,
        },
        gles::GlesRenderer,
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::Point,
};

use super::{fill::Fill, part::Part};

type FromApp = RescaleRenderElement<WaylandSurfaceRenderElement<GlesRenderer>>;
type FromUs = MemoryRenderBufferRenderElement<GlesRenderer>;

// Everything that can be on the screen. Each one knows where it is and says what's different in it since the last picture. Only that is
// drawn again, so what can look different without saying so leaves old pixels on the screen.
render_elements! {
    pub Thing<=GlesRenderer>;
    // What a program drew.
    Apps=Part<FromApp>,
    // Title bars and the cursor.
    Ours=Part<FromUs>,
    Fill=Fill,
}

/// What a program drew, put in its place, the one in front first.
pub fn things_of(renderer: &mut GlesRenderer, surface: &WlSurface, fit: &Fit, kind: Kind) -> Vec<Thing> {
    let corner = Point::from(fit.corner);
    let start = corner + Point::from(fit.start);
    let pictures: Vec<WaylandSurfaceRenderElement<GlesRenderer>> =
        render_elements_from_surface_tree(renderer, surface, start, 1.0, 1.0, kind);
    let stretched = fit.stretch != (1.0, 1.0);
    let part = |picture| {
        let picture = RescaleRenderElement::from_element(picture, corner, fit.stretch);
        Thing::Apps(Part { picture, stretched, corners: None })
    };
    pictures.into_iter().map(part).collect()
}
