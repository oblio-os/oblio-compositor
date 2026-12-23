use std::thread::{self, JoinHandle};

use cosmic_text::{Buffer, Color, Ellipsize, EllipsizeHeightLimit, Metrics, Shaping, SwashCache, Wrap};
use oblio_world::Place;
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{Color32F, element::memory::MemoryRenderBuffer},
    },
    utils::Transform,
};

use super::{Button, Layout, canvas::Canvas, fonts::Fonts, icon};
use crate::{settings::TitleBarSettings, theme::Theme};

/// A title bar, as it should look now.
#[derive(Clone)]
pub struct TitleBar {
    pub window: u64,
    pub place: Place,
    pub title: String,
    pub in_use: bool,
    pub maximised: bool,
    pub look: TitleBarSettings,
    /// The button under the pointer, and whether you're pressing it.
    pub lit: Option<(Button, bool)>,
}

impl TitleBar {
    /// The same picture? Where it is on the screen doesn't matter.
    fn looks_like(&self, other: &Self) -> bool {
        (self.window, self.place.width, self.place.height) == (other.window, other.place.width, other.place.height)
            && (&self.title, self.in_use, self.lit) == (&other.title, other.in_use, other.lit)
            && (self.maximised, self.look) == (other.maximised, other.look)
    }
}

/// Paints title bars, and only again when one looks different.
pub struct Painter {
    /// Finding every font takes up to half a second, so that happens on the side while we start.
    loading: Option<JoinHandle<Fonts>>,
    fonts: Option<Fonts>,
    letters: SwashCache,
    painted: Vec<(TitleBar, MemoryRenderBuffer)>,
}

impl Painter {
    pub fn new(theme: &Theme) -> Self {
        let wanted = theme.fonts;
        Self {
            loading: Some(thread::spawn(|| Fonts::load(wanted))),
            fonts: None,
            letters: SwashCache::new(),
            painted: Vec::new(),
        }
    }

    pub fn picture(&mut self, bar: &TitleBar, theme: &Theme) -> MemoryRenderBuffer {
        if let Some((_, picture)) = self.painted.iter().find(|(old, _)| old.looks_like(bar)) {
            return picture.clone();
        }
        let canvas = self.paint(bar, theme);
        let size = (canvas.width, canvas.height);
        let picture =
            MemoryRenderBuffer::from_slice(&canvas.pixels, Fourcc::Abgr8888, size, 1, Transform::Normal, None);
        self.painted.retain(|(old, _)| old.window != bar.window);
        self.painted.push((bar.clone(), picture.clone()));
        picture
    }

    /// Forget the bars of windows that aren't on the screen any more.
    pub fn keep_only(&mut self, windows: &[u64]) {
        self.painted.retain(|(bar, _)| windows.contains(&bar.window));
    }

    fn paint(&mut self, bar: &TitleBar, theme: &Theme) -> Canvas {
        let (back, text) = if bar.in_use { (theme.bar_in_use, theme.text) } else { (theme.bar, theme.text_dim) };
        let layout = Layout::new(bar.place.width, bar.place.height, &bar.look);
        let mut canvas = Canvas::filled(layout.width, layout.height, back);

        for (button, x) in layout.buttons() {
            let lit = bar.lit.filter(|(lit, _)| *lit == button).map(|(_, pressed)| pressed);
            paint_button(&mut canvas, &layout, bar, button, x, lit, text, theme);
        }
        if bar.look.show_title {
            self.paint_title(&mut canvas, &layout, bar, text);
        }
        canvas
    }

    /// In the middle of the bar while it fits, and cut with "…" when it's too long.
    fn paint_title(&mut self, canvas: &mut Canvas, layout: &Layout, bar: &TitleBar, color: Color32F) {
        if let Some(loading) = self.loading.take() {
            self.fonts = loading.join().ok();
        }
        let Some(fonts) = &mut self.fonts else { return };
        let (from, to) = layout.title();
        let height = layout.height as f32;

        // The same size in every font: what counts is how tall its capitals are, and usually that's 70%.
        let capitals = fonts.capitals;
        let size = (bar.look.fitting_title(layout.height) as f32 * 0.7 / capitals).round().max(1.0);
        if to - from < size as i32 {
            return;
        }

        let mut line = Buffer::new(&mut fonts.all, Metrics::new(size, height));
        line.set_wrap(Wrap::None);
        line.set_ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(1)));
        line.set_size(Some((to - from) as f32), Some(height));
        // A title is one line, whatever the app puts in it.
        let title: String = bar.title.chars().map(|letter| if letter.is_control() { ' ' } else { letter }).collect();
        line.set_text(&title, &fonts.attributes(), Shaping::Advanced, None);
        line.shape_until_scroll(&mut fonts.all, false);
        let Some((width, baseline)) = line.layout_runs().next().map(|run| (run.line_w.ceil() as i32, run.line_y))
        else {
            return;
        };

        let x = ((layout.width - width) / 2).min(to - width).max(from);
        let y = ((height + capitals * size) / 2.0 - baseline).round() as i32;
        let [red, green, blue, solid] = color.components().map(|part| (part * 255.0).round() as u8);
        let color = Color::rgba(red, green, blue, solid);
        line.draw(&mut fonts.all, &mut self.letters, color, |left, top, wide, high, color| {
            let [red, green, blue, cover] = color.as_rgba().map(|part| f32::from(part) / 255.0);
            for (down, across) in (0..high as i32).flat_map(|down| (0..wide as i32).map(move |across| (down, across))) {
                canvas.mix(x + left + across, y + top + down, Color32F::new(red, green, blue, 1.0), cover);
            }
        });
    }
}

/// An icon, in a circle while the pointer is on it. `lit` says whether you're pressing it.
#[allow(clippy::too_many_arguments)]
fn paint_button(
    canvas: &mut Canvas,
    layout: &Layout,
    bar: &TitleBar,
    button: Button,
    x: i32,
    lit: Option<bool>,
    text: Color32F,
    theme: &Theme,
) {
    let size = bar.look.fitting_icon(layout.height);
    let thick = icon::thickness(size);
    // All odd or all even, like the line: then the icon is exactly in the middle of its circle.
    let like_the_line = |size: i32| if (size - thick) % 2 == 0 { size } else { size + 1 };
    let size = like_the_line(size);
    // A big icon gets a bigger circle, as far as the bar allows.
    let circle = like_the_line(layout.share(72).max(size * 3 / 2).min(layout.height - 2));

    let mut color = text;
    if let Some(pressed) = lit {
        let closes = button == Button::Close;
        let behind = if closes { theme.close } else { theme.hover };
        let solid = behind.a() * if pressed { 0.8 } else { 1.0 };
        let behind = Color32F::new(behind.r(), behind.g(), behind.b(), solid);
        let start = (layout.height - circle) / 2;
        let middle = ((x + start) as f32 + circle as f32 / 2.0, start as f32 + circle as f32 / 2.0);
        canvas.line(middle, middle, circle as f32, behind);
        if closes {
            color = theme.close_text;
        }
    }
    let start = (layout.height - size) / 2;
    icon::draw(canvas, button, bar.maximised, (x + start, start), size, color);
}
