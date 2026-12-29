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

type Places = Vec<Rectangle<i32, Physical>>;

/// A picture, and how we show it.
pub struct Part<E> {
    pub picture: E,
    /// It has another size than what was drawn, so each pixel has something of a few.
    pub stretched: bool,
    pub corners: Option<Corners>,
}

/// How the corners are cut off a picture.
#[derive(Clone)]
pub struct Corners {
    pub inside: Inside,
    pub program: GlesTexProgram,
    pub canvas: Canvas,
}

/// The inside of a border. What's drawn doesn't come out of it, also not in its round corners.
#[derive(Clone, Copy)]
pub struct Inside {
    pub place: Place,
    pub radius: f32,
}

impl Inside {
    /// Where nothing is cut off: everything between the corners.
    fn whole(&self) -> [Rectangle<i32, Physical>; 3] {
        let Place { x, y, width, height } = self.place;
        let round = self.radius.ceil() as i32;
        let between = Place { x: x + round, width: width - 2 * round, height: round, ..self.place };
        [
            Place { x, y: y + round, width, height: height - 2 * round },
            Place { y, ..between },
            Place { y: y + height - round, ..between },
        ]
        .map(rectangle)
    }

    /// These places of a picture that starts here, in two: where it looks like any other picture, and where a corner is. Around the
    /// inside there's nothing of it at all.
    fn split(&self, places: &[Rectangle<i32, Physical>], start: Point<i32, Physical>) -> (Places, Places) {
        let from_start = |mut place: Rectangle<i32, Physical>| {
            place.loc -= start;
            place
        };
        let (whole, inside) = (self.whole().map(from_start), from_start(rectangle(self.place)));
        let in_both =
            |place: &Rectangle<i32, Physical>, other| place.intersection(other).filter(|both| !both.is_empty());
        let plain = places.iter().flat_map(|place| whole.iter().filter_map(|whole| in_both(place, *whole)));
        let shown = places.iter().filter_map(|place| in_both(place, inside));
        (plain.collect(), Rectangle::subtract_rects_many_in_place(shown.collect(), whole))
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
        let (start, whole) = (self.geometry(scale).loc, corners.inside.whole());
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
        let Some(corners) = &self.corners else { return self.picture.draw(frame, src, place, different, solid) };
        // Cutting takes the card longer, and only the corners need it.
        let (plain, cut) = corners.inside.split(different, place.loc);
        if !plain.is_empty() {
            self.picture.draw(frame, src, place, &plain, solid)?;
        }
        if cut.is_empty() {
            return Ok(());
        }
        let Corners { inside: Inside { place: inside, radius }, program, canvas } = corners;
        let window = Uniform::new("window", canvas.place(*inside));
        frame.override_default_tex_program(program.clone(), vec![window, Uniform::new("radius", *radius)]);
        let drawn = self.picture.draw(frame, src, place, &cut, solid);
        frame.clear_tex_program_override();
        drawn
    }

    /// The screen can only take it as it is when we do nothing with it.
    fn underlying_storage(&self, renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        if self.corners.is_some() { None } else { self.picture.underlying_storage(renderer) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pixel_inside_is_drawn_once_and_the_corners_are_cut() {
        for radius in [0.0, 7.5, 20.0] {
            let inside = Inside { place: Place { x: 30, y: 20, width: 60, height: 40 }, radius };
            // The picture starts before its window, and sticks out on all sides. Two places of it are different.
            let start = (25, 12).into();
            let places =
                [(0, 0, 50, 100), (55, 3, 40, 30)].map(|(x, y, w, h)| Rectangle::new((x, y).into(), (w, h).into()));
            let (plain, cut) = inside.split(&places, start);
            let round = radius.ceil() as i32;
            for (x, y) in (0..100).flat_map(|x| (0..100).map(move |y| (x, y))) {
                let times =
                    |places: &[Rectangle<i32, Physical>]| places.iter().filter(|place| place.contains((x, y))).count();
                let (from_left, from_top) = (x + 25 - 30, y + 12 - 20);
                let is_inside = (0..60).contains(&from_left) && (0..40).contains(&from_top);
                let in_corner = from_left.min(59 - from_left) < round && from_top.min(39 - from_top) < round;
                let drawn = usize::from(is_inside && times(&places) > 0);
                let right = if in_corner { (0, drawn) } else { (drawn, 0) };
                assert_eq!((times(&plain), times(&cut)), right, "{x}, {y}, with {radius}");
            }
        }
    }
}
