use smithay::backend::renderer::Color32F;

/// A colour the way people write it: "#e6c784".
pub fn from_text(text: &str) -> Option<Color32F> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    // `from_str_radix` would also take a plus sign.
    let number =
        digits.bytes().all(|digit| digit.is_ascii_hexdigit()).then(|| u32::from_str_radix(digits, 16).ok())??;
    Some(crate::theme::hex(number))
}
