/// A colour, as 0xRRGGBB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u32);

impl Color {
    /// The way people write it: "#e6c784".
    pub(crate) fn from_text(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6)?;
        // `from_str_radix` would also take a plus sign.
        let digits = Some(digits).filter(|digits| digits.bytes().all(|digit| digit.is_ascii_hexdigit()))?;
        u32::from_str_radix(digits, 16).ok().map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::Color;

    #[test]
    fn only_six_digits_after_a_hash_are_a_colour() {
        assert_eq!(["#e6c784", "#E6C784"].map(Color::from_text), [Some(Color(0xE6C784)); 2]);
        for wrong in ["", "#", "e6c784", "#e6c78", "#e6c7841", "#+6c784", "#é6c78", "#ggg000", "blue", " #e6c784"] {
            assert_eq!(Color::from_text(wrong), None, "{wrong}");
        }
    }
}
