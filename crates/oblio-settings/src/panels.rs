use std::ops::RangeInclusive;

use crate::table::Tables;

/// [menu]: how every menu of Oblio looks.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuSettings {
    pub corner_radius: i32,
}

/// [bar] and [dock]: where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelSettings {
    pub show: bool,
    pub edge: Edge,
    /// How thick it is. It's always as long as its edge.
    pub size: i32,
}

/// Of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

impl MenuSettings {
    pub(crate) fn read(file: &Tables, now: Option<&Self>) -> Self {
        let menu = file.table("menu", now);
        Self { corner_radius: menu.number("corner_radius", 0..=30, |now| now.corner_radius) }
    }
}

impl PanelSettings {
    pub(crate) fn bar(file: &Tables, now: Option<&Self>) -> Self {
        Self::read(file, "bar", 24..=56, now)
    }

    pub(crate) fn dock(file: &Tables, now: Option<&Self>) -> Self {
        Self::read(file, "dock", 40..=96, now)
    }

    fn read(file: &Tables, name: &'static str, sizes: RangeInclusive<i32>, now: Option<&Self>) -> Self {
        let panel = file.table(name, now);
        Self {
            show: panel.yes_or_no("show", |now| now.show),
            edge: panel.word("edge", Edge::from_text, |now| now.edge),
            size: panel.number("size", sizes, |now| now.size),
        }
    }
}

impl Edge {
    /// The left or the right one. What's along it goes down.
    pub fn is_on_a_side(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    fn from_text(text: &str) -> Option<Self> {
        match text {
            "top" => Some(Self::Top),
            "bottom" => Some(Self::Bottom),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            _ => None,
        }
    }
}
