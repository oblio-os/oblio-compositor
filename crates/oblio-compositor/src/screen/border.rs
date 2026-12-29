use oblio_world::Place;
use smithay::backend::renderer::{
    Color32F,
    gles::{GlesError, GlesPixelProgram, GlesRenderer, GlesTexProgram, UniformName, UniformType},
};

use super::{
    canvas::Canvas,
    fill::Shape,
    part::{Corners, Inside},
};

/// The border around a window: everything between these two places.
#[derive(Clone, Copy, PartialEq)]
pub struct Border {
    pub outer: Place,
    pub inner: Place,
    /// How round the window is inside the border. The outside follows the same curve.
    pub radius: i32,
    pub color: Color32F,
}

/// Where the window that you're dragging would come, if you let go of it now.
#[derive(Clone, Copy, PartialEq)]
pub struct Outline {
    /// The window. The outline is right behind it, and in front of all others.
    pub window: u64,
    pub border: Border,
}

/// How much of the colour is inside an outline. You still see what's behind it.
const OUTLINE_INSIDE: f32 = 0.2;

/// Small programs for the graphics card: one fills a shape, the other cuts the corners off what's inside a border.
pub struct Programs {
    pub fill: GlesPixelProgram,
    picture: GlesTexProgram,
}

impl Programs {
    pub fn new(renderer: &mut GlesRenderer) -> Result<Self, GlesError> {
        use UniformType::{_1f, _4f};
        let rounded = |program: &str| program.replace("//_ROUNDED_", include_str!("rounded.glsl"));
        let names = |names: &[(&'static str, UniformType)]| -> Vec<UniformName<'static>> {
            names.iter().map(|(name, kind)| UniformName::new(*name, *kind)).collect()
        };
        let fill = [("color", _4f), ("outer", _4f), ("inner", _4f), ("outer_radius", _1f), ("inner_radius", _1f)];
        let picture = [("window", _4f), ("radius", _1f)];
        Ok(Self {
            fill: renderer.compile_custom_pixel_shader(rounded(include_str!("border.frag")), &names(&fill))?,
            picture: renderer.compile_custom_texture_shader(rounded(include_str!("picture.frag")), &names(&picture))?,
        })
    }

    pub fn corners(&self, border: &Border, canvas: Canvas) -> Corners {
        let inside = Inside { place: border.inner, radius: border.inner_radius() };
        Corners { inside, program: self.picture.clone(), canvas }
    }
}

impl Border {
    pub fn shape(&self) -> Shape {
        let radius = self.inner_radius();
        let outer_radius = if radius > 0.0 { radius + (self.inner.x - self.outer.x) as f32 } else { 0.0 };
        Shape { outer: (self.outer, outer_radius), inner: (self.inner, radius), color: self.color }
    }

    /// Some of its colour, everywhere inside it.
    pub fn inside(&self) -> Shape {
        // Nothing is left out of it: this is a place without a size, and not on the screen.
        let nothing = (Place { x: -9, y: -9, width: 0, height: 0 }, 0.0);
        let color = Color32F::new(self.color.r(), self.color.g(), self.color.b(), OUTLINE_INSIDE);
        Shape { outer: (self.inner, self.inner_radius()), inner: nothing, color }
    }

    /// A small window can't be rounder than a circle.
    fn inner_radius(&self) -> f32 {
        self.radius.min(self.inner.width / 2).min(self.inner.height / 2).max(0) as f32
    }
}
