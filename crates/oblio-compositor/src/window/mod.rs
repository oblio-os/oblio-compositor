//! The apps' windows. The world decides about them; here is the real window behind each number, and what we tell its app.

mod agreement;
mod app_window;
mod states;
mod title_bars;
mod together;
mod windows;

pub use app_window::AppWindow;
pub use together::Together;
pub use windows::Windows;
