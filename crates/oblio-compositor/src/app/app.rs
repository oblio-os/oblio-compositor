use std::{error::Error, process::Command, thread, time::Duration, time::Instant};

use oblio_world::{Edges, World};
use smithay::{
    input::pointer::CursorImageStatus,
    reexports::{
        calloop::EventLoop,
        wayland_server::{Display, DisplayHandle},
    },
    utils::{Logical, Physical, Point, SERIAL_COUNTER, Size},
    wayland::socket::ListeningSocketSource,
};

use super::{AppWindow, wake};
use crate::{
    input::Drag,
    screen::Screen,
    settings::{self, Settings, WindowSettings},
    theme::{MAIN_DARK, Theme},
    title_bar::Button,
    wayland::Wayland,
};

/// At most 250 pictures a second.
const BETWEEN_PICTURES: Duration = Duration::from_millis(4);

/// Everything the compositor knows.
pub struct Oblio {
    /// Decides: which windows there are, on which desktop, and which one is in front.
    pub world: World,
    pub theme: Theme,
    pub window_settings: WindowSettings,
    /// The real window behind each number in the world.
    pub windows: Vec<AppWindow>,
    /// What we need to talk to apps.
    pub wayland: Wayland,
    /// Where the pointer is.
    pub mouse: Point<f64, Logical>,
    /// The edge under the pointer, if you'd pull one by clicking now.
    pub edge: Option<(u64, Edges)>,
    /// The title bar under the pointer, and the button there.
    pub bar: Option<(u64, Option<Button>)>,
    /// The title bar button you're holding down.
    pub pressed: Option<(u64, Button)>,
    /// The pointer that the app under it asked for.
    pub app_cursor: CursorImageStatus,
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
            theme: MAIN_DARK,
            window_settings: WindowSettings::default(),
            windows: Vec::new(),
            wayland: Wayland::new(display)?,
            mouse: Point::default(),
            edge: None,
            bar: None,
            pressed: None,
            app_cursor: CursorImageStatus::default_named(),
            drag: None,
            changed: true,
            closed: false,
            app,
            socket,
        })
    }

    pub fn run(app: String) -> Result<(), Box<dyn Error>> {
        let (mut screen, person) = Screen::open(&MAIN_DARK)?;
        let mut display: Display<Self> = Display::new()?;
        let door = ListeningSocketSource::new_auto()?;
        let socket = door.socket_name().to_str().ok_or("the socket has no name")?.to_owned();

        let mut oblio = Self::new(&display.handle(), app, socket)?;
        oblio.resize(screen.size());
        oblio.read_settings();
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
                oblio.tell_apps_their_state();
                screen.set_cursor(&oblio.cursor());
                screen.draw(&oblio.theme, &oblio.pictures())?;
                oblio.tell_apps_drawn(start.elapsed());
            }
            display.flush_clients()?;
        }
        Ok(())
    }

    /// The settings file is new or changed. With a mistake in it, everything stays as it was.
    pub fn read_settings(&mut self) {
        let now = Settings { windows: self.window_settings.clone(), title_bars: self.world.title_bars.clone() };
        match settings::read(&now) {
            Ok(new) if new == now => {}
            Ok(new) => {
                self.window_settings = new.windows;
                self.world.title_bars = new.title_bars;
                self.world_changed();
            }
            Err(error) => eprintln!("settings: {error}"),
        }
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
        let front = self.front().map(|window| window.surface.wl_surface().clone());
        let keyboard = self.wayland.keyboard.clone();
        keyboard.set_focus(self, front, SERIAL_COUNTER.next_serial());
        self.tell_pointer(0);
    }
}
