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

use super::{Button, Layout, canvas::Canvas, fonts::Fonts};
use crate::theme::Theme;

/// A title bar, as it should look now.
#[derive(Clone)]
pub struct TitleBar {
    pub window: u64,
    pub place: Place,
    pub title: String,
    pub in_use: bool,
    /// The button under the pointer, and whether you're pressing it.
    pub lit: Option<(Button, bool)>,
}

impl TitleBar {
    /// The same picture? Where it is on the screen doesn't matter.
    fn looks_like(&self, other: &Self) -> bool {
        (self.window, self.place.width, self.place.height) == (other.window, other.place.width, other.place.height)
            && (&self.title, self.in_use, self.lit) == (&other.title, other.in_use, other.lit)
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
        let layout = Layout { width: bar.place.width, height: bar.place.height };
        let mut canvas = Canvas::filled(layout.width, layout.height, back);

        for button in Button::ALL {
            if let Some(x) = layout.button(button) {
                let lit = bar.lit.filter(|(lit, _)| *lit == button).map(|(_, pressed)| pressed);
                paint_button(&mut canvas, &layout, button, x, lit, text, theme);
            }
        }
        self.paint_title(&mut canvas, &layout, &bar.title, text);
        canvas
    }

    /// In the middle of the bar while it fits, and cut with "…" when it's too long.
    fn paint_title(&mut self, canvas: &mut Canvas, layout: &Layout, title: &str, color: Color32F) {
        if let Some(loading) = self.loading.take() {
            self.fonts = loading.join().ok();
        }
        let Some(fonts) = &mut self.fonts else { return };
        let (from, to) = layout.title();
        let height = layout.height as f32;

        // Capitals are equally tall in every font: 32% of the bar.
        let capitals = fonts.capitals;
        let size = (height * 0.32 / capitals).round().max(6.0);
        if to - from < size as i32 {
            return;
        }

        let mut line = Buffer::new(&mut fonts.all, Metrics::new(size, height));
        line.set_wrap(Wrap::None);
        line.set_ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(1)));
        line.set_size(Some((to - from) as f32), Some(height));
        // A title is one line, whatever the app puts in it.
        let title: String = title.chars().map(|letter| if letter.is_control() { ' ' } else { letter }).collect();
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
fn paint_button(
    canvas: &mut Canvas,
    layout: &Layout,
    button: Button,
    x: i32,
    lit: Option<bool>,
    text: Color32F,
    theme: &Theme,
) {
    let thick = (layout.share(30) / 10).max(1);
    // All odd or all even, like the line: then the icon is exactly in the middle of its circle.
    let like_the_line = |size: i32| if (size - thick) % 2 == 0 { size } else { size + 1 };
    let icon = like_the_line(layout.share(30).max(8));
    let circle = like_the_line(layout.share(72));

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

    let start = (layout.height - icon) / 2;
    let half = thick as f32 / 2.0;
    let (left, top) = ((x + start) as f32 + half, start as f32 + half);
    let (right, bottom) = (left + (icon - thick) as f32, top + (icon - thick) as f32);
    let corners = [(left, top), (right, top), (right, bottom), (left, bottom)];
    let lines: &[(usize, usize)] = match button {
        Button::Minimise => &[(3, 2)],
        Button::Maximise => &[(0, 1), (1, 2), (2, 3), (3, 0)],
        Button::Close => &[(0, 2), (1, 3)],
    };
    for (from, to) in lines {
        canvas.line(corners[*from], corners[*to], thick as f32, color);
    }
}
