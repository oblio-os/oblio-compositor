use smithay::{utils::Serial, wayland::shell::xdg::ToplevelSurface};

/// How much room we take around an app, in pixels: the border on every side, and the title bar above it.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Frame {
    pub border: i32,
    pub bar: i32,
}

/// An app's window. Its frame only changes together with the app's picture: we ask the app to make room, and until it has
/// drawn that, both stay as they were. Otherwise they wouldn't fit each other for a moment, and the window would jump.
pub struct AppWindow {
    pub id: u64,
    pub surface: ToplevelSurface,
    /// The frame that fits the picture on the screen now.
    pub frame: Frame,
    /// Frames we asked the app to make room for, and the message that said so.
    asked: Vec<(Serial, Frame)>,
    /// The app got the message. Its next picture fits this one.
    next: Option<Frame>,
}

impl AppWindow {
    pub fn new(id: u64, surface: ToplevelSurface) -> Self {
        Self { id, surface, frame: Frame::default(), asked: Vec::new(), next: None }
    }

    /// We want this frame. Without a message, the app has nothing to change for it.
    pub fn ask(&mut self, message: Option<Serial>, frame: Frame) {
        match message {
            Some(message) => self.asked.push((message, frame)),
            None if !self.asked.is_empty() => {}
            None if self.next.is_some() => self.next = Some(frame),
            None => self.frame = frame,
        }
    }

    pub fn answered(&mut self, message: Serial) {
        if let Some(at) = self.asked.iter().position(|(asked, _)| *asked == message) {
            self.next = self.asked.drain(..=at).next_back().map(|(_, frame)| frame);
        }
    }

    pub fn has_new_picture(&mut self) {
        self.frame = self.next.take().unwrap_or(self.frame);
    }
}
