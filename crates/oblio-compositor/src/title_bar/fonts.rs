use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight, fontdb::Query};

/// The font for titles.
pub struct Fonts {
    pub all: FontSystem,
    /// How tall capitals are, as a part of the font's size.
    pub capitals: f32,
    family: Family<'static>,
}

impl Fonts {
    /// The first of these fonts that's installed, or else whatever the system uses for text.
    pub fn load(wanted: &[&'static str]) -> Self {
        let mut all = FontSystem::new();
        let installed =
            |name: &&&str| all.db().query(&Query { families: &[Family::Name(name)], ..Query::default() }).is_some();
        let family = wanted.iter().find(installed).map_or(Family::SansSerif, |name| Family::Name(name));

        // The only sure way to know which font we get is to write something with it.
        let mut letter = Buffer::new(&mut all, Metrics::new(10.0, 10.0));
        letter.set_text("H", &attributes(family), Shaping::Advanced, None);
        letter.shape_until_scroll(&mut all, false);
        let used = letter.layout_runs().next().and_then(|run| Some(run.glyphs.first()?.font_id));
        let capitals = used.and_then(|font| {
            let font = all.get_font(font, Weight::MEDIUM)?;
            let about = font.metrics();
            Some(about.cap_height? / f32::from(about.units_per_em))
        });
        Self { all, capitals: capitals.filter(|share| *share > 0.0).unwrap_or(0.7), family }
    }

    pub fn attributes(&self) -> Attrs<'static> {
        attributes(self.family)
    }
}

fn attributes(family: Family<'static>) -> Attrs<'static> {
    Attrs::new().family(family).weight(Weight::MEDIUM)
}
