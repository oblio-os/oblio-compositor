use oblio_world::Place;
use smithay::{
    backend::renderer::{
        element::{Element, Id, Kind, RenderElement, UnderlyingStorage},
        gles::{GlesError, GlesFrame, GlesRenderer, GlesTexProgram, Uniform},
        utils::{CommitCounter, DamageSet, OpaqueRegions},
    },
    utils::{Buffer, Physical, Point, Rectangle, Scale, Transform},
};

use super::{canvas::Canvas, fill::rectangle};

/// A picture, and how we show it.
pub struct Part<E> {
    pub picture: E,
    /// It has another size than what the app drew.
    pub stretched: bool,
    pub corners: Option<Corners>,
}

/// The inside of a border. What's drawn doesn't come out of it, also not in its round corners.
#[derive(Clone)]
pub struct Corners {
    pub inside: Place,
    pub radius: f32,
    pub program: GlesTexProgram,
    pub canvas: Canvas,
}

impl Corners {
    /// Where nothing is cut off: everything between the corners.
    fn whole(&self) -> [Rectangle<i32, Physical>; 3] {
        let Place { x, y, width, height } = self.inside;
        let round = self.radius.ceil() as i32;
        let between = Place { x: x + round, width: width - 2 * round, height: round, ..self.inside };
        [
            Place { x, y: y + round, width, height: height - 2 * round },
            Place { y, ..between },
            Place { y: y + height - round, ..between },
        ]
        .map(rectangle)
    }
}

impl<E: Element> Element for Part<E> {
    fn id(&self) -> &Id {
        self.picture.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.picture.current_commit()
    }

    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        self.picture.location(scale)
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        self.picture.src()
    }

    fn transform(&self) -> Transform {
        self.picture.transform()
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.picture.geometry(scale)
    }

    /// In a stretched picture, each pixel also has something of the ones next to it. So one that's different changes more than itself.
    fn damage_since(&self, scale: Scale<f64>, then: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        if self.stretched && then != Some(self.current_commit()) {
            return DamageSet::from_slice(&[Rectangle::from_size(self.geometry(scale).size)]);
        }
        self.picture.damage_since(scale, then)
    }

    /// Where you can't see through it, so what's behind it isn't drawn. Its app says where, but it doesn't know what we cut off. In a
    /// stretched picture that place has no sharp edge.
    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        if self.stretched {
            return OpaqueRegions::default();
        }
        let Some(corners) = &self.corners else { return self.picture.opaque_regions(scale) };
        let (start, whole) = (self.geometry(scale).loc, corners.whole());
        let solid = self.picture.opaque_regions(scale).into_iter().flat_map(|mut solid| {
            solid.loc += start;
            whole.into_iter().filter_map(move |whole| whole.intersection(solid))
        });
        let from_start = |mut solid: Rectangle<i32, Physical>| {
            solid.loc -= start;
            solid
        };
        solid.filter(|solid| !solid.is_empty()).map(from_start).collect()
    }

    fn alpha(&self) -> f32 {
        self.picture.alpha()
    }

    fn kind(&self) -> Kind {
        self.picture.kind()
    }
}

impl<E: RenderElement<GlesRenderer>> RenderElement<GlesRenderer> for Part<E> {
    fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        place: Rectangle<i32, Physical>,
        different: &[Rectangle<i32, Physical>],
        solid: &[Rectangle<i32, Physical>],
    ) -> Result<(), GlesError> {
        if let Some(Corners { inside, radius, program, canvas }) = &self.corners {
            let window = Uniform::new("window", canvas.place(*inside));
            frame.override_default_tex_program(program.clone(), vec![window, Uniform::new("radius", *radius)]);
        }
        let drawn = self.picture.draw(frame, src, place, different, solid);
        frame.clear_tex_program_override();
        drawn
    }

    /// The screen can only take it as it is when we do nothing with it.
    fn underlying_storage(&self, renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        if self.corners.is_some() { None } else { self.picture.underlying_storage(renderer) }
    }
}
