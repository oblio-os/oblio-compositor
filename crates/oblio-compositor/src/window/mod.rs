//! The apps' windows. The world decides about them; here is the real window behind each number, what its app hears, and what it drew.

mod agreement;
mod app_window;
mod state;
mod together;
mod windows;

pub use app_window::AppWindow;
pub use state::Now;
pub use together::{Held, Shows, Together};
pub use windows::Windows;
