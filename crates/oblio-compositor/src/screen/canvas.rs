use oblio_world::Place;
use smithay::utils::{Physical, Size, Transform};

/// What we draw on: how big it is, and which way up.
#[derive(Clone, Copy)]
pub struct Canvas {
    pub size: Size<i32, Physical>,
    pub turned: Transform,
}

impl Canvas {
    /// We count from the top of the screen. On a canvas that's upside down, the graphics card counts from the bottom.
    pub fn place(self, place: Place) -> (f32, f32, f32, f32) {
        let upside_down = self.turned == Transform::Flipped180;
        let start = if upside_down { self.size.h - place.y - place.height } else { place.y };
        (place.x as f32, start as f32, place.width as f32, place.height as f32)
    }
}
