use std::{collections::HashMap, mem};

use oblio_world::Place;
use smithay::{
    backend::renderer::{
        Color32F,
        element::{Element, Id, RenderElement},
        gles::{GlesError, GlesFrame, GlesPixelProgram, GlesRenderer, Uniform},
        utils::{CommitCounter, DamageSet},
    },
    utils::{Buffer, Physical, Rectangle, Scale},
};

use super::canvas::Canvas;

/// A colour everywhere in the first place, but not in the second. Each has how round it is.
#[derive(Clone, Copy, PartialEq)]
pub struct Shape {
    pub outer: (Place, f32),
    pub inner: (Place, f32),
    pub color: Color32F,
}

/// Whose it is. There's one of each in a picture.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Whose {
    /// The border of this window.
    Window(u64),
    Outline,
    InsideOutline,
}

/// Knows what was filled in the last picture, so that everyone can say what's different now.
#[derive(Default)]
pub struct Fills {
    before: HashMap<Whose, Known>,
    now: HashMap<Whose, Known>,
}

#[derive(Clone)]
struct Known {
    id: Id,
    shape: Shape,
    changed: CommitCounter,
    /// The last time that more than its colour changed.
    reshaped: CommitCounter,
}

/// One that's ready to be drawn.
pub struct Fill {
    known: Known,
    program: GlesPixelProgram,
    canvas: Canvas,
}

impl Fills {
    /// What's not in the next one is forgotten.
    pub fn next_picture(&mut self) {
        self.before = mem::take(&mut self.now);
    }

    pub fn fill(&mut self, whose: Whose, shape: Shape, program: &GlesPixelProgram, canvas: Canvas) -> Fill {
        let new = || Known { id: Id::new(), shape, changed: 0.into(), reshaped: 0.into() };
        let mut known = self.before.remove(&whose).unwrap_or_else(new);
        known.becomes(shape);
        self.now.insert(whose, known.clone());
        Fill { known, program: program.clone(), canvas }
    }
}

impl Known {
    fn becomes(&mut self, shape: Shape) {
        if self.shape == shape {
            return;
        }
        self.changed.increment();
        if (self.shape.outer, self.shape.inner) != (shape.outer, shape.inner) {
            self.reshaped = self.changed;
        }
        self.shape = shape;
    }

    /// Everywhere that it can be different since then, counted from its own corner. The corners of a window are cut along its border, so
    /// when the shape changes that's everything in it, and not only the border.
    fn different_since(&self, then: Option<CommitCounter>) -> Vec<Place> {
        let (outer, _) = self.shape.outer;
        let everything = Place { x: 0, y: 0, ..outer };
        match then {
            Some(then) if then == self.changed => Vec::new(),
            Some(then) if self.reshaped <= then => self.shape.around(),
            _ => vec![everything],
        }
    }
}

impl Shape {
    /// Which of these places can have any colour. They count from its own corner.
    fn colored(&self, places: &[Rectangle<i32, Physical>]) -> Vec<Rectangle<i32, Physical>> {
        let around: Vec<_> = self.around().into_iter().map(rectangle).collect();
        let colored = places.iter().flat_map(|place| around.iter().filter_map(|side| side.intersection(*place)));
        colored.filter(|place| !place.is_empty()).collect()
    }

    /// The four sides. Only there it has any colour. The round corners are in the top and the bottom.
    fn around(&self) -> Vec<Place> {
        let ((outer, _), (inner, radius)) = (self.outer, self.inner);
        let (width, height, round) = (outer.width, outer.height, radius.ceil() as i32);
        let left = inner.x - outer.x;
        let top = inner.y - outer.y + round;
        let right = outer.x + width - inner.x - inner.width;
        let bottom = outer.y + height - inner.y - inner.height + round;
        let sides_meet = left + right >= width || top + bottom >= height;
        if sides_meet || [left, top, right, bottom].iter().any(|side| *side < 0) {
            return vec![Place { x: 0, y: 0, width, height }];
        }
        let sides = [
            Place { x: 0, y: 0, width, height: top },
            Place { x: 0, y: height - bottom, width, height: bottom },
            Place { x: 0, y: top, width: left, height: height - top - bottom },
            Place { x: width - right, y: top, width: right, height: height - top - bottom },
        ];
        sides.into_iter().filter(|side| side.width > 0 && side.height > 0).collect()
    }
}

pub fn rectangle(place: Place) -> Rectangle<i32, Physical> {
    Rectangle::new((place.x, place.y).into(), (place.width.max(0), place.height.max(0)).into())
}

impl Element for Fill {
    fn id(&self) -> &Id {
        &self.known.id
    }

    fn current_commit(&self) -> CommitCounter {
        self.known.changed
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        let size = self.geometry(1.0.into()).size;
        Rectangle::from_size((f64::from(size.w), f64::from(size.h)).into())
    }

    fn geometry(&self, _: Scale<f64>) -> Rectangle<i32, Physical> {
        rectangle(self.known.shape.outer.0)
    }

    fn damage_since(&self, _: Scale<f64>, then: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.known.different_since(then).into_iter().map(rectangle).collect()
    }
}

impl RenderElement<GlesRenderer> for Fill {
    fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        place: Rectangle<i32, Physical>,
        different: &[Rectangle<i32, Physical>],
        _: &[Rectangle<i32, Physical>],
    ) -> Result<(), GlesError> {
        let Shape { outer: (outer, outer_radius), inner: (inner, inner_radius), color } = self.known.shape;
        // What's in a border can be seen through, and then all of this is behind it. There's nothing to draw in there.
        let colored = self.known.shape.colored(different);
        if inner == outer || colored.is_empty() {
            return Ok(());
        }
        let about = [
            Uniform::new("color", (color.r(), color.g(), color.b(), color.a())),
            Uniform::new("outer", self.canvas.place(outer)),
            Uniform::new("inner", self.canvas.place(inner)),
            Uniform::new("outer_radius", outer_radius),
            Uniform::new("inner_radius", inner_radius),
        ];
        let size = (place.size.w, place.size.h).into();
        frame.render_pixel_shader_to(&self.program, src, place, size, Some(&colored), 1.0, &about)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color32F = Color32F::new(1.0, 0.0, 0.0, 1.0);
    const BLUE: Color32F = Color32F::new(0.0, 0.0, 1.0, 1.0);

    fn border(width: i32, color: Color32F) -> Shape {
        let outer = Place { x: 50, y: 60, width, height: 100 };
        let inner = Place { x: 52, y: 62, width: width - 4, height: 96 };
        Shape { outer: (outer, 12.0), inner: (inner, 10.0), color }
    }

    fn covers(places: &[Place], x: i32, y: i32) -> bool {
        places.iter().any(|place| place.contains(x, y))
    }

    #[test]
    fn another_colour_is_only_different_around_the_window() {
        let mut known = Known { id: Id::new(), shape: border(200, RED), changed: 0.into(), reshaped: 0.into() };
        let first = known.changed;
        assert!(known.different_since(Some(first)).is_empty());
        known.becomes(border(200, BLUE));
        let different = known.different_since(Some(first));
        for (x, y) in [(0, 0), (199, 99), (100, 1), (1, 50), (198, 50), (11, 11), (188, 88)] {
            assert!(covers(&different, x, y), "{x}, {y}");
        }
        // An app's picture is in there, and it's still the same.
        assert!(!covers(&different, 100, 50) && !covers(&different, 2, 13));
        // And nothing is drawn there, also when everything is different.
        let everything = Place { x: 0, y: 0, width: 200, height: 100 };
        let colored = known.shape.colored(&[rectangle(everything)]);
        assert_eq!(colored, different.iter().copied().map(rectangle).collect::<Vec<_>>());
        assert!(known.shape.colored(&[rectangle(Place { x: 50, y: 40, width: 9, height: 9 })]).is_empty());
        // They never do anything twice.
        assert_eq!(different.iter().map(|place| place.width * place.height).sum::<i32>(), 200 * 100 - 196 * 76);
    }

    #[test]
    fn another_shape_is_different_everywhere_also_when_the_colour_changed_after_it() {
        let mut known = Known { id: Id::new(), shape: border(200, RED), changed: 0.into(), reshaped: 0.into() };
        let first = known.changed;
        known.becomes(border(300, RED));
        let second = known.changed;
        known.becomes(border(300, BLUE));
        assert!(covers(&known.different_since(Some(first)), 100, 50));
        assert!(!covers(&known.different_since(Some(second)), 100, 50));
        assert!(covers(&known.different_since(None), 100, 50));
    }

    #[test]
    fn a_window_thats_all_corners_is_different_everywhere() {
        let small = Place { x: 0, y: 0, width: 20, height: 20 };
        let inner = Place { x: 2, y: 2, width: 16, height: 16 };
        let shape = Shape { outer: (small, 10.0), inner: (inner, 8.0), color: RED };
        assert_eq!(shape.around(), [small]);
    }
}
