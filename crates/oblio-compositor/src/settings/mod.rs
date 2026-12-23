mod color;
mod file;
mod settings;
#[cfg(test)]
mod tests;
mod watch;

pub use file::{read, save_app_title_bar, save_title_bars};
pub use settings::{Settings, WindowSettings};
pub use watch::watch;
