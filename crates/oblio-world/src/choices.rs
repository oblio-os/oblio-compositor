use serde::{Deserialize, Serialize};

use crate::{Sizes, TitleBars};

/// What you can choose about windows. The world has the only copy, because it decides with it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choices {
    /// Borders, title bars and gaps.
    pub sizes: Sizes,
    /// Which apps have a title bar.
    pub title_bars: TitleBars,
    /// How many desktops there are. Until you choose, it's as many as there are number keys: like that, no window has to move before we
    /// know it.
    pub desktops: i32,
}

impl Default for Choices {
    fn default() -> Self {
        Self { sizes: Sizes::default(), title_bars: TitleBars::default(), desktops: 10 }
    }
}
