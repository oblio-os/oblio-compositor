//! Say that something is wrong. It ends up in the log.
//!
//! `eprintln!` stops the whole program when it can't write, like on a full disk. Then the desktop would end because it couldn't complain. So
//! that one isn't allowed here (`print_stderr` in Cargo.toml), and everyone uses `say!`.

use std::{
    fmt::{Arguments, Display},
    io::{self, Write},
};

/// Like `eprintln!`, but when nobody can hear it, we go on.
#[macro_export]
macro_rules! say {
    ($($what:tt)*) => { $crate::line(format_args!($($what)*)) };
}

/// In one go, so that lines of two programs don't end up in each other.
pub fn line(what: Arguments) {
    let _ = io::stderr().write_all(format!("{what}\n").as_bytes());
}

/// Something that we try again and again, many times a second. When it goes wrong, you hear it once, and not every time.
#[derive(Default)]
pub struct Trouble(Option<String>);

impl Trouble {
    /// How it went this time.
    pub fn hear<T>(&mut self, what: &str, result: Result<T, impl Display>) -> Option<T> {
        match result {
            Ok(fine) => {
                self.0 = None;
                Some(fine)
            }
            Err(error) => {
                if let Some(news) = self.news(error.to_string()) {
                    say!("{what}: {news}");
                }
                None
            }
        }
    }

    /// Only if it's something else than the last time.
    fn news(&mut self, error: String) -> Option<&str> {
        let new = self.0.as_ref() != Some(&error);
        self.0 = Some(error);
        self.0.as_deref().filter(|_| new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn you_hear_the_same_trouble_once_until_it_works_again() {
        let mut trouble = Trouble::default();
        let says = |trouble: &mut Trouble, error: &str| trouble.news(error.into()).is_some();
        assert_eq!(
            ["full", "full", "broken", "full"].map(|error| says(&mut trouble, error)),
            [true, false, true, true]
        );
        assert_eq!(trouble.hear("saving", Ok::<_, String>(3)), Some(3));
        assert!(says(&mut trouble, "full"));
    }
}
