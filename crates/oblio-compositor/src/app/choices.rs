// The world decides where windows go, so it has the only copy of what you chose about that. The settings file has the same things in other
// words. This is the way from one to the other, and nothing here knows what they mean.
//
// Both name every field, so a new one doesn't build until it's here too.

use oblio_settings::Arrangement;
use oblio_world::{Choices, Sizes, TitleBars};

/// What the file says, for the world.
pub fn from_file(arrangement: Arrangement) -> Choices {
    let Arrangement {
        border_width: border,
        title_bar_height: title_bar,
        inner_gap,
        outer_gap,
        desktops,
        title_bars: all,
        title_bars_of_apps: apps,
    } = arrangement;
    // Nobody chooses this one.
    let smallest = Sizes::default().smallest;
    let sizes = Sizes { border, title_bar, inner_gap, outer_gap, smallest };
    Choices { sizes, title_bars: TitleBars { all, apps }, desktops }
}

/// What's true now, for what's wrong in the file.
pub fn as_in_file(choices: &Choices) -> Arrangement {
    let Choices { sizes, title_bars: TitleBars { all, apps }, desktops } = choices;
    let Sizes { border, title_bar, inner_gap, outer_gap, smallest: _ } = *sizes;
    Arrangement {
        border_width: border,
        title_bar_height: title_bar,
        inner_gap,
        outer_gap,
        desktops: *desktops,
        title_bars: *all,
        title_bars_of_apps: apps.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back_nothing_gets_lost_or_mixed_up() {
        let arrangement = Arrangement {
            border_width: 1,
            title_bar_height: 2,
            inner_gap: 3,
            outer_gap: 4,
            desktops: 5,
            title_bars: true,
            title_bars_of_apps: [("one".into(), false), ("two".into(), true)].into(),
        };
        let choices = from_file(arrangement.clone());
        assert_eq!((choices.sizes.border, choices.sizes.title_bar), (1, 2));
        assert_eq!((choices.sizes.inner_gap, choices.sizes.outer_gap), (3, 4));
        assert_eq!(as_in_file(&choices), arrangement);
    }

    /// The world has to start with something, before anyone has read a file. Only the number of desktops differs, and `Choices` says why.
    #[test]
    fn the_world_starts_with_what_a_new_person_gets() {
        let desktops = Choices::default().desktops;
        assert_eq!(from_file(Arrangement { desktops, ..Arrangement::default() }), Choices::default());
    }
}
