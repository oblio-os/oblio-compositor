use std::{error::Error, process::Command, thread, time::Duration, time::Instant};

use oblio_world::World;
use smithay::{
    reexports::{
        calloop::EventLoop,
        wayland_server::{Display, DisplayHandle},
    },
    utils::{Physical, SERIAL_COUNTER, Size},
    wayland::socket::ListeningSocketSource,
};

use super::wake;
use crate::{
    layer::{Layer, Layers},
    mouse::{Cursors, Mouse},
    popup::Popups,
    screen::Screen,
    settings::{self, CursorSettings, Settings, TitleBarSettings, WindowSettings},
    theme::Theme,
    wayland::Wayland,
    window::AppWindow,
};

/// At most 250 pictures a second.
const BETWEEN_PICTURES: Duration = Duration::from_millis(4);

/// Everything the compositor knows.
pub struct Oblio {
    /// Decides: which windows there are, on which desktop, and which one is in front.
    pub world: World,
    pub theme: Theme,
    pub window_settings: WindowSettings,
    pub title_bar_settings: TitleBarSettings,
    /// The real window behind each number in the world.
    pub windows: Vec<AppWindow>,
    /// What we need to talk to apps.
    pub wayland: Wayland,
    pub mouse: Mouse,
    pub popups: Popups,
    pub layers: Layers,
    /// Something looks different, so a new picture is needed.
    pub changed: bool,
    /// When the person last did something, in milliseconds. Apps get it with everything the mouse and the keyboard do.
    pub time: u32,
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
            theme: Theme::default(),
            window_settings: WindowSettings::default(),
            title_bar_settings: TitleBarSettings::default(),
            windows: Vec::new(),
            wayland: Wayland::new(display)?,
            mouse: Mouse::new(Cursors::new(CursorSettings::default())),
            popups: Popups::default(),
            layers: Layers::default(),
            changed: true,
            time: 0,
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
        if let Err(error) = settings::bring_up_to_date() {
            eprintln!("settings: {error}");
        }
        oblio.read_settings();
        oblio.open_app();

        let mut events: EventLoop<Self> = EventLoop::try_new()?;
        wake::up_for(&events.handle(), person, door, &display)?;

        let start = Instant::now();
        let mut drawn = Instant::now();
        while !oblio.closed {
            // Something to draw: sleep until it's time for the next picture. Nothing to draw: until something happens, or until
            // a cursor that moves looks different.
            let next_look = oblio.mouse.next_look.map(|at| at.saturating_duration_since(Instant::now()));
            let wait = if oblio.changed { Some(BETWEEN_PICTURES.saturating_sub(drawn.elapsed())) } else { next_look };
            events.dispatch(wait, &mut oblio)?;
            oblio.changed |= oblio.mouse.next_look.is_some_and(|at| at <= Instant::now());
            display.dispatch_clients(&mut oblio)?;

            if oblio.changed && drawn.elapsed() >= BETWEEN_PICTURES {
                drawn = Instant::now();
                let cursor = oblio.cursor();
                screen.hide_other_cursor(&cursor);
                for surface in oblio.surfaces() {
                    // Only this app has a problem. Everything else carries on.
                    if let Err(error) = screen.load(&surface) {
                        eprintln!("an app has a picture that can't be read: {error}");
                    }
                }
                // The size can change any moment, so the slow work is done before we ask. Everything from here on uses this one:
                // what we tell the apps, where things go, and what we draw on.
                let size = screen.size();
                oblio.resize(size);
                oblio.changed = false;
                oblio.tell_apps_their_state();
                oblio.tell_layers_their_size();
                screen.draw(size, &oblio.theme, &oblio.scene(), &cursor)?;
                oblio.tell_apps_drawn(start.elapsed());
            }
            display.flush_clients()?;
        }
        Ok(())
    }

    /// The settings file is new or changed. With a mistake in it, everything stays as it was.
    pub fn read_settings(&mut self) {
        let now = Settings {
            theme: self.theme.clone(),
            sizes: self.world.sizes,
            window_settings: self.window_settings.clone(),
            title_bars: self.world.title_bars.clone(),
            title_bar_settings: self.title_bar_settings,
            cursor: self.mouse.cursors.settings().clone(),
        };
        match settings::read(&now) {
            Ok(new) if new == now => {}
            Ok(new) => {
                self.theme = new.theme;
                self.world.sizes = new.sizes;
                self.window_settings = new.window_settings;
                self.world.title_bars = new.title_bars;
                self.title_bar_settings = new.title_bar_settings;
                if new.cursor != now.cursor {
                    self.mouse.cursors = Cursors::new(new.cursor);
                }
                self.world_changed();
            }
            Err(error) => eprintln!("settings: {error}"),
        }
    }

    /// Start the app, connected to us and not to the desktop we run in.
    pub fn open_app(&self) {
        let mut app = Command::new(&self.app);
        app.env("WAYLAND_DISPLAY", &self.socket).env_remove("DISPLAY").envs(self.mouse.cursors.for_apps());
        match app.spawn() {
            // Something has to wait for it, or it stays in the process list after it ends.
            Ok(mut app) => drop(thread::spawn(move || app.wait())),
            Err(error) => eprintln!("can't open {}: {error}", self.app),
        }
    }

    /// The screen has this size now. The world is the one that remembers it.
    fn resize(&mut self, size: Size<i32, Physical>) {
        self.arrange(size.into());
        self.wayland.tell_screen_size(size);
    }

    /// The world changed: give the keyboard and the pointer to the windows that should have them now. Everything that changes the
    /// world ends up here.
    pub fn world_changed(&mut self) {
        self.changed = true;
        if self.menu_is_old() {
            return self.close_menu();
        }
        let typing = self.keyboard_layer().map(Layer::surface);
        let typing = typing.or_else(|| self.in_use().and_then(|id| self.window(id)).map(AppWindow::surface)).cloned();
        let keyboard = self.wayland.keyboard.clone();
        keyboard.set_focus(self, typing, SERIAL_COUNTER.next_serial());
        self.tell_pointer();
    }
}
