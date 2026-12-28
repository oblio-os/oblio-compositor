use std::{cell::RefCell, ops::Range};

/// Something in the settings file that we can't use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mistake {
    /// Where it is, if it's in one place.
    pub line: Option<usize>,
    pub what: String,
}

/// The mistakes in this text, while we read it.
pub struct Reading<'a> {
    text: &'a str,
    mistakes: RefCell<Vec<Mistake>>,
}

impl<'a> Reading<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, mistakes: RefCell::default() }
    }

    /// The line where this starts, counted from 1.
    pub fn line(&self, at: Option<Range<usize>>) -> Option<usize> {
        Some(self.text.as_bytes().get(..at?.start)?.iter().filter(|byte| **byte == b'\n').count() + 1)
    }

    pub fn mistake(&self, at: Option<Range<usize>>, what: String) {
        self.mistakes.borrow_mut().push(Mistake { line: self.line(at), what });
    }

    pub fn mistakes(self) -> Vec<Mistake> {
        self.mistakes.into_inner()
    }
}

/// So many are told at once, and each is no longer than this. It has to fit in one message to the shell.
const MOST: usize = 5;
const LONGEST: usize = 180;

/// What's wrong in the settings file now. You see it on the screen until it's right.
#[derive(Default)]
pub struct Mistakes(Vec<String>);

impl Mistakes {
    /// The file was read again. What's new goes in the log too.
    pub fn are(&mut self, mut mistakes: Vec<Mistake>) {
        mistakes.sort_by_key(|mistake| mistake.line);
        let before = std::mem::replace(&mut self.0, mistakes.iter().map(Mistake::text).collect());
        for new in self.0.iter().filter(|mistake| !before.contains(mistake)) {
            oblio_say::say!("settings: {new}");
        }
    }

    /// One on each line.
    pub fn text(&self) -> String {
        let mut lines: Vec<String> = self.0.iter().take(MOST).cloned().collect();
        if let Some(more) = self.0.len().checked_sub(MOST).filter(|more| *more > 0) {
            lines.push(format!("and {more} more"));
        }
        lines.join("\n")
    }
}

impl Mistake {
    /// On one line. What you wrote can be in it, and that can be anything.
    fn text(&self) -> String {
        let line = self.line.map(|line| format!("line {line}: ")).unwrap_or_default();
        let clean = |letter: char| if letter.is_control() { ' ' } else { letter };
        line.chars().chain(self.what.chars()).map(clean).take(LONGEST).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatever_you_wrote_it_fits_on_a_few_lines() {
        let mut mistakes = Mistakes::default();
        let long = Mistake { line: None, what: "é\0\n".repeat(900) };
        mistakes.are((0..9).map(|line| Mistake { line: Some(9 - line), ..long.clone() }).collect());
        let text = mistakes.text();
        let lines: Vec<&str> = text.lines().collect();
        assert!(text.len() < 4000 && !text.contains('\0'));
        assert!(lines[0].starts_with("line 1: ") && lines[4].starts_with("line 5: "));
        assert_eq!((lines.len(), lines[5]), (6, "and 4 more"));
        mistakes.are(Vec::new());
        assert_eq!(mistakes.text(), "");
    }
}
