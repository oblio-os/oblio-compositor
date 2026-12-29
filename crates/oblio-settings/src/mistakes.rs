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

    /// In the order of the file.
    pub fn mistakes(self) -> Vec<Mistake> {
        let mut mistakes = self.mistakes.into_inner();
        mistakes.sort_by_key(|mistake| mistake.line);
        mistakes
    }
}
