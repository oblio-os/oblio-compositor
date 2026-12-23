// Cursor themes, the way every Linux desktop has them: a folder with the theme's name in ~/.local/share/icons, ~/.icons or
// /usr/share/icons. The folder `cursors` in it has a file for each cursor, like "text" or "ns-resize".

use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    input::pointer::CursorIcon,
    utils::{Logical, Point, Transform},
};
use xcursor::{
    CursorTheme,
    parser::{Image, parse_xcursor},
};

use crate::settings::CursorSettings;

/// The name of the theme that the system itself uses.
const SYSTEM: &str = "default";

/// One picture of a cursor.
#[derive(Clone)]
pub struct CursorImage {
    pub picture: MemoryRenderBuffer,
    /// The spot in the picture that points, like the tip of the arrow.
    pub tip: Point<i32, Logical>,
    /// How long you see it before the next one.
    lasts: Duration,
}

/// The cursors you chose. Each is read when it's needed for the first time.
pub struct Cursors {
    settings: CursorSettings,
    /// The theme you chose, and the system's for when that one isn't there.
    themes: [CursorTheme; 2],
    /// Most have one picture. One that moves has more.
    loaded: HashMap<CursorIcon, Vec<CursorImage>>,
    start: Instant,
}

impl Cursors {
    pub fn new(settings: CursorSettings) -> Self {
        let themes = [CursorTheme::load(&settings.theme), CursorTheme::load(SYSTEM)];
        if settings.theme != SYSTEM && file(&themes[0], CursorIcon::Default).is_none() {
            eprintln!("settings: there's no cursor theme called {:?}, so you get the system's", settings.theme);
        }
        Self { settings, themes, loaded: HashMap::new(), start: Instant::now() }
    }

    pub fn settings(&self) -> &CursorSettings {
        &self.settings
    }

    /// What it looks like now, and for how long if it moves. A cursor that no theme has is an arrow, and without any theme
    /// there's nothing.
    pub fn image(&mut self, icon: CursorIcon) -> Option<(CursorImage, Option<Duration>)> {
        let (themes, size) = (&self.themes, self.settings.size);
        let load = || [icon, CursorIcon::Default].into_iter().find_map(|icon| read(themes, icon, size));
        let images = self.loaded.entry(icon).or_insert_with(|| load().unwrap_or_default());
        let lasts: Vec<Duration> = images.iter().map(|image| image.lasts).collect();
        let (now, left) = turn(&lasts, self.start.elapsed())?;
        Some((images[now].clone(), left))
    }

    /// Some apps draw the cursor themselves. This is how they know which one.
    pub fn for_apps(&self) -> [(&'static str, String); 2] {
        [("XCURSOR_THEME", self.settings.theme.clone()), ("XCURSOR_SIZE", self.settings.size.to_string())]
    }
}

fn read(themes: &[CursorTheme], icon: CursorIcon, size: i32) -> Option<Vec<CursorImage>> {
    let read = |theme| Some(nearest(parse_xcursor(&fs::read(file(theme, icon)?).ok()?)?, size));
    let images = themes.iter().filter_map(read).find(|images| !images.is_empty())?;
    Some(images.iter().map(picture).collect())
}

fn picture(image: &Image) -> CursorImage {
    let (size, format) = ((image.width as i32, image.height as i32), Fourcc::Argb8888);
    CursorImage {
        picture: MemoryRenderBuffer::from_slice(&image.pixels_rgba, format, size, 1, Transform::Normal, None),
        tip: (image.xhot as i32, image.yhot as i32).into(),
        // Some themes say 0. That can't keep us drawing all the time.
        lasts: Duration::from_millis(image.delay.max(16).into()),
    }
}

/// A theme's file for this cursor. Older themes use other names for the same one. A theme can build on another theme, and then
/// its own file under an old name comes before the other theme's file under the new name.
fn file(theme: &CursorTheme, icon: CursorIcon) -> Option<PathBuf> {
    let names = [icon.name()].into_iter().chain(icon.alt_names().iter().copied());
    let files = names.filter_map(|name| theme.load_icon_with_depth(name));
    files.min_by_key(|(_, themes_away)| *themes_away).map(|(file, _)| file)
}

/// Themes have each cursor in a few sizes, and all pictures of one that moves in each size.
pub(super) fn nearest(mut images: Vec<Image>, size: i32) -> Vec<Image> {
    let nearest = images.iter().map(|image| image.size).min_by_key(|has| (*has as i32 - size).abs());
    images.retain(|image| Some(image.size) == nearest);
    images
}

/// Whose turn it is after this much time, and how long until the next one. They go round and round. One alone stays forever.
pub(super) fn turn(lasts: &[Duration], time: Duration) -> Option<(usize, Option<Duration>)> {
    if lasts.len() < 2 {
        return (!lasts.is_empty()).then_some((0, None));
    }
    let round: Duration = lasts.iter().sum();
    let mut time = Duration::from_nanos((time.as_nanos() % round.as_nanos().max(1)) as u64);
    for (at, lasts) in lasts.iter().enumerate() {
        if time < *lasts {
            return Some((at, Some(*lasts - time)));
        }
        time -= *lasts;
    }
    None
}
