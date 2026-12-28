use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight, fontdb::Query};

/// The font for titles.
pub struct Fonts {
    pub all: FontSystem,
    /// How tall capitals are, as a part of the font's size.
    pub capitals: f32,
    /// Its name, if it's installed. Otherwise it's whatever the system uses for text.
    family: Option<String>,
}

impl Fonts {
    pub fn load() -> Self {
        Self { all: FontSystem::new(), capitals: 0.7, family: None }
    }

    /// From now on, titles are in this font.
    pub fn choose(&mut self, name: &str) {
        // Some files have the whole family in one font, with a longer name.
        let names = [name.to_owned(), format!("{name} Variable")];
        let installed = |name: &String| {
            self.all.db().query(&Query { families: &[Family::Name(name)], ..Query::default() }).is_some()
        };
        self.family = names.into_iter().find(installed);
        if self.family.is_none() {
            oblio_say::say!("the font {name} isn't installed, so you get another one");
        }

        // The only sure way to know which font we get is to write something with it.
        let mut letter = Buffer::new(&mut self.all, Metrics::new(10.0, 10.0));
        letter.set_text("H", &self.attributes(), Shaping::Advanced, None);
        letter.shape_until_scroll(&mut self.all, false);
        let used = letter.layout_runs().next().and_then(|run| Some(run.glyphs.first()?.font_id));
        let capitals = used.and_then(|font| {
            let font = self.all.get_font(font, Weight::MEDIUM)?;
            let about = font.metrics();
            Some(about.cap_height? / f32::from(about.units_per_em))
        });
        self.capitals = capitals.filter(|share| *share > 0.0).unwrap_or(0.7);
    }

    pub fn attributes(&self) -> Attrs<'_> {
        let family = self.family.as_deref().map_or(Family::SansSerif, Family::Name);
        Attrs::new().family(family).weight(Weight::MEDIUM)
    }
}
