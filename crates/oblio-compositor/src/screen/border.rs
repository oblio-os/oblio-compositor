use oblio_world::Place;
use smithay::{
    backend::renderer::{
        Color32F,
        gles::{
            GlesError, GlesFrame, GlesPixelProgram, GlesRenderer, GlesTexProgram, Uniform, UniformName, UniformType,
        },
    },
    utils::{Physical, Rectangle, Size, Transform},
};

/// The border around a window: everything between these two places.
#[derive(Clone, Copy)]
pub struct Border {
    pub outer: Place,
    pub inner: Place,
    /// How round the window is inside the border. The outside follows the same curve.
    pub radius: i32,
    pub color: Color32F,
}

/// Small programs for the graphics card: one draws borders, the other cuts the corners off what's inside.
pub struct BorderPrograms {
    border: GlesPixelProgram,
    picture: GlesTexProgram,
}

impl BorderPrograms {
    pub fn new(renderer: &mut GlesRenderer) -> Result<Self, GlesError> {
        use UniformType::{_1f, _4f};
        let rounded = |program: &str| program.replace("//_ROUNDED_", include_str!("rounded.glsl"));
        let names = |names: &[(&'static str, UniformType)]| -> Vec<UniformName<'static>> {
            names.iter().map(|(name, kind)| UniformName::new(*name, *kind)).collect()
        };
        let border = [("color", _4f), ("outer", _4f), ("inner", _4f), ("outer_radius", _1f), ("inner_radius", _1f)];
        let picture = [("window", _4f), ("radius", _1f)];
        Ok(Self {
            border: renderer.compile_custom_pixel_shader(rounded(include_str!("border.frag")), &names(&border))?,
            picture: renderer.compile_custom_texture_shader(rounded(include_str!("picture.frag")), &names(&picture))?,
        })
    }

    pub fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        border: &Border,
        screen: Size<i32, Physical>,
        turned: Transform,
    ) -> Result<(), GlesError> {
        let Place { x, y, width, height } = border.outer;
        if border.inner == border.outer || width <= 0 || height <= 0 {
            return Ok(());
        }
        let radius = border.inner_radius();
        let outer_radius = if radius > 0.0 { radius + (border.inner.x - x) as f32 } else { 0.0 };
        let color = border.color;
        let place = Rectangle::new((x, y).into(), (width, height).into());
        let size = (width, height).into();
        let about = [
            Uniform::new("color", (color.r(), color.g(), color.b(), color.a())),
            Uniform::new("outer", on_canvas(border.outer, screen, turned)),
            Uniform::new("inner", on_canvas(border.inner, screen, turned)),
            Uniform::new("outer_radius", outer_radius),
            Uniform::new("inner_radius", radius),
        ];
        frame.render_pixel_shader_to(&self.border, Rectangle::from_size(size).to_f64(), place, size, None, 1.0, &about)
    }

    /// From now on, everything drawn is cut to the inside of this border, until `stop_cutting`.
    pub fn cut(&self, frame: &mut GlesFrame<'_, '_>, border: &Border, screen: Size<i32, Physical>, turned: Transform) {
        let window = Uniform::new("window", on_canvas(border.inner, screen, turned));
        let radius = Uniform::new("radius", border.inner_radius());
        frame.override_default_tex_program(self.picture.clone(), vec![window, radius]);
    }

    pub fn stop_cutting(&self, frame: &mut GlesFrame<'_, '_>) {
        frame.clear_tex_program_override();
    }
}

impl Border {
    /// A small window can't be rounder than a circle.
    fn inner_radius(&self) -> f32 {
        self.radius.min(self.inner.width / 2).min(self.inner.height / 2).max(0) as f32
    }
}

/// We count from the top of the screen. On a canvas that's upside down, the graphics card counts from the bottom.
fn on_canvas(place: Place, screen: Size<i32, Physical>, turned: Transform) -> (f32, f32, f32, f32) {
    let start = if turned == Transform::Flipped180 { screen.h - place.y - place.height } else { place.y };
    (place.x as f32, start as f32, place.width as f32, place.height as f32)
}
