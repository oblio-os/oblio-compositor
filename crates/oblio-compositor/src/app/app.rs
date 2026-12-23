use std::{error::Error, process::Command, thread, time::Duration, time::Instant};

use oblio_world::World;
use smithay::{
    reexports::{
        calloop::EventLoop,
        wayland_server::{Display, DisplayHandle},
    },
    utils::{Logical, Physical, Point, SERIAL_COUNTER, Size},
    wayland::{shell::xdg::ToplevelSurface, socket::ListeningSocketSource},
};

use super::wake;
use crate::{input::Drag, screen::Screen, wayland::Wayland};

/// At most 250 pictures a second.
const BETWEEN_PICTURES: Duration = Duration::from_millis(4);

/// Everything the compositor knows.
pub struct Oblio {
    /// Decides: which windows there are, on which desktop, and which one is in front.
    pub world: World,
    /// The real window behind each number in the world.
    pub windows: Vec<(u64, ToplevelSurface)>,
    /// What we need to talk to apps.
    pub wayland: Wayland,
    /// Where the pointer is.
    pub mouse: Point<f64, Logical>,
    /// The window you're dragging, if you are.
    pub drag: Option<Drag>,
    /// Something looks different, so a new picture is needed.
    pub changed: bool,
    /// Our own window was closed.
    pub closed: bool,
    /// The app that Alt+Enter opens.
    app: String,
    /// The name apps use to find us, like "wayland-2".
    socket: String,
}

impl Oblio {
    fn new(display: &DisplayHandle, app: String, socket: String) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            world: World::new(),
            windows: Vec::new(),
            wayland: Wayland::new(display)?,
            mouse: Point::default(),
            drag: None,
            changed: true,
            closed: false,
            app,
            socket,
        })
    }

    pub fn run(app: String) -> Result<(), Box<dyn Error>> {
        let (mut screen, person) = Screen::open()?;
        let mut display: Display<Self> = Display::new()?;
        let door = ListeningSocketSource::new_auto()?;
        let socket = door.socket_name().to_str().ok_or("the socket has no name")?.to_owned();

        let mut oblio = Self::new(&display.handle(), app, socket)?;
        oblio.resize(screen.size());
        oblio.open_app();

        let mut events: EventLoop<Self> = EventLoop::try_new()?;
        wake::up_for(&events.handle(), person, door, &display)?;

        let start = Instant::now();
        let mut drawn = Instant::now();
        while !oblio.closed {
            // Nothing to draw: sleep until something happens. Something to draw: until it's time for the next picture.
            let wait = oblio.changed.then(|| BETWEEN_PICTURES.saturating_sub(drawn.elapsed()));
            events.dispatch(wait, &mut oblio)?;
            display.dispatch_clients(&mut oblio)?;

            if oblio.changed && drawn.elapsed() >= BETWEEN_PICTURES {
                oblio.changed = false;
                drawn = Instant::now();
                screen.draw(&oblio.pictures())?;
                oblio.tell_apps_drawn(start.elapsed());
            }
            display.flush_clients()?;
        }
        Ok(())
    }

    /// Start the app, connected to us and not to the desktop we run in.
    pub fn open_app(&self) {
        let started = Command::new(&self.app).env("WAYLAND_DISPLAY", &self.socket).env_remove("DISPLAY").spawn();
        match started {
            // Something has to wait for it, or it stays in the process list after it ends.
            Ok(mut app) => drop(thread::spawn(move || app.wait())),
            Err(error) => eprintln!("can't open {}: {error}", self.app),
        }
    }

    /// The screen has this size now.
    pub fn resize(&mut self, size: Size<i32, Physical>) {
        self.wayland.set_screen_size(size);
        self.world.screen = (size.w, size.h);
        self.changed = true;
    }

    /// The world changed: give the keyboard and the pointer to the windows that should have them now.
    pub fn world_changed(&mut self) {
        self.changed = true;
        self.tell_apps_which_is_in_use();

        let front = self.front().map(|window| window.wl_surface().clone());
        let keyboard = self.wayland.keyboard.clone();
        keyboard.set_focus(self, front, SERIAL_COUNTER.next_serial());
        self.tell_pointer(0);
    }
}
