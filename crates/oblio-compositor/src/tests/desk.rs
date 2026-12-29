use std::{
    env, fs,
    os::unix::net::UnixStream,
    path::PathBuf,
    process,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
        mpsc::{RecvTimeoutError, Sender, channel},
    },
    thread,
    time::Duration,
};

use oblio_settings::{Settings, SettingsFile};
use oblio_world::{Choices, Place, TitleBars};
use smithay::{
    backend::allocator::{Format, Fourcc, Modifier},
    reexports::{calloop::EventLoop, wayland_server::Display},
};

use super::{
    app::{App, Heard},
    hand::{self, Gesture, Step},
};
use crate::{
    app::inside::{ClientState, Files, Log, Memory, Oblio, display},
    host::{Card, Devices, Host, Nowhere, Terminals},
    screen::{Look, Screen},
};

pub const LEFT: u32 = 0x110;
pub const RIGHT: u32 = 0x111;
pub const MIDDLE: u32 = 0x112;

/// Keys, by the numbers they have in Linux.
pub const SUPER: u32 = 125;
pub const SHIFT: u32 = 42;
pub const A: u32 = 30;
pub const B: u32 = 48;
pub const C: u32 = 46;
pub const D: u32 = 32;
pub const F: u32 = 33;
pub const G: u32 = 34;
pub const P: u32 = 25;
pub const Q: u32 = 16;
pub const T: u32 = 20;
pub const V: u32 = 47;
pub const X: u32 = 45;
pub const ONE: u32 = 2;
pub const TWO: u32 = 3;
pub const CTRL: u32 = 29;
pub const CAPS: u32 = 58;
pub const NUM: u32 = 69;
/// Up, left, right and down.
pub const ARROWS: [u32; 4] = [103, 105, 106, 108];

pub const SCREEN: (i32, i32) = (1000, 600);

static DESKS: AtomicU32 = AtomicU32::new(0);

/// No test may take the computer down with it. One that fills the memory or never ends is stopped, with all the others.
fn guard() -> Sender<()> {
    use rustix::process::{Resource, Rlimit, setrlimit};
    let most = Some(3 << 30);
    setrlimit(Resource::Data, Rlimit { current: most, maximum: most }).unwrap();
    let test = thread::current().name().unwrap_or_default().to_owned();
    let (alive, hears) = channel();
    thread::spawn(move || {
        if hears.recv_timeout(Duration::from_secs(30)) == Err(RecvTimeoutError::Timeout) {
            oblio_say::say!("{test} never ends");
            process::abort();
        }
    });
    alive
}

/// A desktop with everything except a screen.
pub struct Desk {
    pub oblio: Oblio,
    display: Display<Oblio>,
    events: EventLoop<'static, Oblio>,
    /// The graphics card can read what apps draw on it. It's a pretend one: nothing here looks at pictures.
    pub card_reads: bool,
    apps: Vec<App>,
    time: u32,
    /// The last picture, and how many there were.
    look: Option<Look>,
    pub pictures: usize,
    /// It draws, and checks that nothing old stays on it. Most tests go without: they're faster.
    pub screen: Option<Screen>,
    /// Where it remembers its windows.
    memory: PathBuf,
    /// Its other end notices when this is gone, and then the test has ended.
    _guard: Sender<()>,
}

impl Desk {
    pub fn new() -> Self {
        let number = DESKS.fetch_add(1, Ordering::Relaxed);
        Self::with(env::temp_dir().join(format!("oblio-tests-{}-{number}.json", process::id())))
    }

    fn with(memory: PathBuf) -> Self {
        let display: Display<Oblio> = display().unwrap();
        let (terminals, devices) = (Terminals::none(), Devices::default());
        let files = Files {
            memory: Memory::in_file(memory.clone()),
            log: Log::in_file(memory.with_extension("log")),
            settings: SettingsFile::at(memory.with_extension("toml")),
        };
        let events = EventLoop::try_new().unwrap();
        let name = "a-test".into();
        let mut oblio = Oblio::new(&display.handle(), events.handle(), name, files, terminals, devices).unwrap();
        let reads = [Format { code: Fourcc::Xrgb8888, modifier: Modifier::Linear }];
        oblio.draws_with(&Card::pretend(1, reads.into_iter().collect()));
        // With title bars, so there's something to grab.
        let title_bars = TitleBars { all: true, ..TitleBars::default() };
        oblio.use_settings(Settings::default(), Choices { title_bars, desktops: 5, ..Choices::default() });
        let mut desk = Self {
            oblio,
            display,
            events,
            card_reads: true,
            apps: Vec::new(),
            time: 0,
            look: None,
            pictures: 0,
            screen: None,
            memory,
            _guard: guard(),
        };
        desk.settle();
        desk
    }

    /// The same, and every picture is really drawn. Nothing when this computer can't draw without a graphics card.
    pub fn with_screen() -> Option<Self> {
        let Some(nowhere) = Nowhere::new(SCREEN) else {
            oblio_say::say!("this computer can't draw without a graphics card, so this isn't tested");
            return None;
        };
        let mut desk = Self::new();
        desk.screen = Some(Screen::new(Host::Nowhere(nowhere)).unwrap());
        desk.look = None;
        desk.settle();
        Some(desk)
    }

    /// Not every graphics card can lay the cursor over the picture itself. Then we draw it.
    pub fn draws_the_cursor(&mut self) {
        self.nowhere().draws_the_cursor();
        self.look = None;
        self.settle();
    }

    /// What it draws on, in a test with a screen.
    pub fn nowhere(&mut self) -> &mut Nowhere {
        self.screen.as_mut().unwrap().nowhere().unwrap()
    }

    /// The compositor stops, and a new one goes on. Every app connects again, like the ones made with Qt do.
    pub fn restart(mut self) -> Self {
        self.settle();
        let apps = self.apps.len();
        let memory = std::mem::take(&mut self.memory);
        drop(self);
        let mut desk = Self::with(memory);
        (0..apps).for_each(|_| _ = desk.app());
        desk
    }

    /// Where it writes down what happens.
    pub fn log(&self) -> PathBuf {
        self.memory.with_extension("log")
    }

    /// Its own settings file.
    pub fn settings(&self) -> PathBuf {
        self.memory.with_extension("toml")
    }

    /// A new app connects.
    pub fn app(&mut self) -> usize {
        self.connect(ClientState::new(false))
    }

    /// One that `oblio-session` started.
    pub fn shell(&mut self) -> usize {
        self.connect(ClientState::new(true))
    }

    fn connect(&mut self, state: ClientState) -> usize {
        let (ours, theirs) = UnixStream::pair().unwrap();
        self.display.handle().insert_client(ours, Arc::new(state)).unwrap();
        self.apps.push(App::new(theirs));
        self.settle();
        let app = self.apps.len() - 1;
        assert!(self.apps[app].is_connected());
        app
    }

    /// It's gone without a word.
    pub fn crash(&mut self, app: usize) {
        self.apps.remove(app);
        self.settle();
    }

    pub fn of(&mut self, app: usize) -> &mut App {
        &mut self.apps[app]
    }

    /// One round of the main loop, with a picture at the end if there's something new to see. Returns whether there can be more.
    pub fn round(&mut self) -> bool {
        self.events.dispatch(Some(Duration::ZERO), &mut self.oblio).unwrap();
        self.oblio.round(&mut self.display, |_| self.card_reads).unwrap();
        let screen = &mut self.screen;
        let (look, more) = self.oblio.next_look(|surfaces| {
            // What a pretend card drew can't be read.
            let mut load = |screen: &mut Screen| surfaces.iter().for_each(|surface| _ = screen.load(surface));
            screen.iter_mut().for_each(&mut load);
            (SCREEN.into(), 60_000)
        });
        let new = self.oblio.is_new(&look, self.look.as_ref());
        self.pictures += usize::from(new);
        if let Some(screen) = &mut self.screen {
            screen.draw(&look).unwrap();
            assert!(new || !screen.nowhere().unwrap().is_new, "there's something new to see, and nobody noticed");
        }
        self.look = Some(look);
        self.oblio.tell_apps_drawn(Duration::from_millis(self.time.into()));
        self.oblio.remember();
        self.display.flush_clients().unwrap();
        new || more
    }

    /// Go on until everyone has said and heard everything.
    pub fn settle(&mut self) {
        for _ in 0..200 {
            let happened = self.apps.iter_mut().fold(false, |happened, app| app.turn() | happened);
            let more = self.round();
            let answers = self.apps.iter_mut().fold(false, |happened, app| app.turn() | happened);
            if !happened && !answers && !more {
                return;
            }
        }
        panic!("it never comes to rest");
    }

    /// An app opens a window, and draws it.
    pub fn open(&mut self, app: usize, title: &str) -> usize {
        let window = self.of(app).window(title);
        self.settle();
        window
    }

    // What a hand does.

    pub fn move_to(&mut self, x: i32, y: i32) {
        self.time += 10;
        self.oblio.input(hand::move_to(self.time, (x.into(), y.into())));
        self.settle();
    }
    pub fn press(&mut self, button: u32) {
        self.time += 10;
        self.oblio.input(hand::button(self.time, button, true));
        self.settle();
    }
    pub fn let_go(&mut self, button: u32) {
        self.time += 10;
        self.oblio.input(hand::button(self.time, button, false));
        self.settle();
    }
    /// A click here, long after the last one.
    pub fn click(&mut self, x: i32, y: i32) {
        self.time += 1000;
        self.move_to(x, y);
        self.press(LEFT);
        self.let_go(LEFT);
    }
    pub fn key(&mut self, key: u32, down: bool) {
        self.time += 10;
        self.oblio.input(hand::key(self.time, key, down));
        self.settle();
    }
    pub fn fingers(&mut self, gesture: Gesture, step: Step) {
        self.time += 10;
        self.oblio.input(hand::fingers(self.time, gesture, step));
        self.settle();
    }
    /// These keys together, like Super and Q.
    pub fn keys(&mut self, keys: &[u32]) {
        keys.iter().for_each(|key| self.key(*key, true));
        keys.iter().rev().for_each(|key| self.key(*key, false));
    }

    // What you see.

    /// The windows you see, the one in front first.
    pub fn seen(&self) -> Vec<(String, Place)> {
        let window = |id: u64| Some((self.oblio.windows.get(id)?.title(), self.oblio.world.shown(id)?));
        self.oblio.world.visible().into_iter().filter_map(window).collect()
    }

    /// The number that the world gave it.
    pub fn id(&self, title: &str) -> u64 {
        let world = &self.oblio.world;
        let known = |id: &u64| self.oblio.windows.get(*id).is_some_and(|window| window.title() == title);
        world.visible().into_iter().find(known).unwrap()
    }

    pub fn titles(&self) -> Vec<String> {
        self.seen().into_iter().map(|(title, _)| title).collect()
    }

    pub fn place(&self, title: &str) -> Place {
        let found = self.seen().into_iter().find(|(other, _)| other == title);
        found.unwrap_or_else(|| panic!("you don't see {title}, only {:?}", self.titles())).1
    }

    /// Where the popups of windows start on the screen, the one in front first.
    pub fn popups(&self) -> Vec<(i32, i32)> {
        let windows = &self.look.as_ref().unwrap().scene.windows;
        windows.iter().flat_map(|window| &window.popups).map(|popup| popup.fit.corner).collect()
    }

    /// Everything all apps heard from now on is new.
    pub fn forget(&mut self) {
        self.apps.iter_mut().for_each(|app| _ = app.heard());
    }

    pub fn heard(&mut self, app: usize) -> Vec<Heard> {
        self.apps[app].heard()
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        if !self.memory.as_os_str().is_empty() {
            let _ = fs::remove_file(&self.memory);
            let _ = fs::remove_file(self.settings());
            let log = self.log();
            for file in [log.clone(), log.with_added_extension("1"), log.with_added_extension("2")] {
                let _ = fs::remove_file(file);
            }
        }
    }
}
