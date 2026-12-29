use std::{error::Error, rc::Rc};

use oblio_say::Trouble;
use oblio_settings::{Mistake, Settings, SettingsFile};
use oblio_world::{Choices, World};
use smithay::{
    reexports::{calloop::LoopHandle, wayland_server::DisplayHandle},
    utils::{Physical, Size},
};

use super::{choices, log::Log, memory::Memory, mistakes::Mistakes, wayland::Wayland};
use crate::{
    host::{Card, Devices, Terminals},
    input::{DirectionGuide, OurKeys, Repeat, Shortcuts, Swipe},
    layer::Layers,
    mouse::Mouse,
    popup::Popups,
    shell::Shells,
    window::{Together, Windows},
};

/// All the parts together. Each keeps its own facts, and nobody else can write them. What's here only connects them, so there are no rules
/// here either: who does something, and never how.
///
/// Outside of this folder nobody can see it.
pub struct Oblio {
    /// Decides: which windows there are, on which desktop, and which one is in use.
    pub world: World,
    /// The world for after a restart.
    pub(super) memory: Memory,
    /// What happened, for after a crash.
    pub(super) log: Rc<Log>,
    /// Where the settings file is.
    pub settings_file: SettingsFile,
    /// What it says, besides what the world decides with: only the world has that.
    pub settings: Settings,
    /// What's wrong in it.
    pub mistakes: Mistakes,
    pub windows: Windows,
    pub(super) together: Together,
    /// What we need to talk to apps.
    pub(super) wayland: Wayland,
    pub(super) mouse: Mouse,
    pub(super) popups: Popups<Self>,
    /// Which keys do what, made from the settings.
    pub(super) shortcuts: Shortcuts,
    /// The keys that no app hears of.
    pub(super) our_keys: OurKeys,
    /// Where the arrows would take you.
    pub(super) direction_guide: DirectionGuide,
    /// The shortcut that you're holding.
    pub(super) repeat: Repeat,
    pub(super) layers: Layers,
    /// Our own shell, and what it knows.
    pub shells: Shells,
    pub(super) terminals: Terminals,
    pub devices: Devices,
    /// What three fingers on the touchpad are doing.
    pub(super) swipe: Swipe,
    /// What a comparison doesn't show: an app drew something, or the screen lost its picture.
    pub(super) new_pixels: bool,
    /// When the person last did something, in milliseconds. Apps get it with everything the mouse and the keyboard do.
    pub(super) time: u32,
    /// Our own window was closed.
    pub(super) closed: bool,
    /// The name apps use to find us, like "wayland-2".
    pub(super) socket: String,
}

/// What it reads and writes, and where that is.
pub struct Files {
    pub memory: Memory,
    pub log: Log,
    pub settings: SettingsFile,
}

impl Oblio {
    pub fn new(
        display: &DisplayHandle,
        events: LoopHandle<'static, Self>,
        socket: String,
        files: Files,
        terminals: Terminals,
        devices: Devices,
    ) -> Result<Self, Box<dyn Error>> {
        let Files { memory, log, settings: settings_file } = files;
        let (mut world, log) = (memory.world(), Rc::new(log));
        log.listen_to(&mut world);
        Ok(Self {
            world,
            memory,
            log,
            settings_file,
            settings: Settings::default(),
            mistakes: Mistakes::default(),
            windows: Windows::default(),
            together: Together::default(),
            wayland: Wayland::new(display, events)?,
            mouse: Mouse::new(),
            popups: Popups::new(),
            shortcuts: Shortcuts::new(&Settings::default().shortcuts).0,
            our_keys: OurKeys::default(),
            direction_guide: DirectionGuide::default(),
            repeat: Repeat::default(),
            layers: Layers::default(),
            shells: Shells::default(),
            terminals,
            devices,
            swipe: Swipe::default(),
            new_pixels: true,
            time: 0,
            closed: false,
            socket,
        })
    }

    /// The screen is drawn by this card. Apps can use it too, and without it everything still works.
    pub fn draws_with(&mut self, card: &Card) {
        let display = self.wayland.display.clone();
        let offered = self.wayland.card_pictures.offer(card, &display);
        Trouble::default().hear("apps can't use the graphics card", offered);
    }

    /// The settings file is new or changed.
    pub fn read_settings(&mut self) {
        let (new, mut mistakes) = self.settings_file.read(&self.settings, &choices::as_in_file(self.world.choices()));
        if let Some((settings, arrangement)) = new {
            mistakes.extend(self.use_settings(settings, choices::from_file(arrangement)));
        }
        self.mistakes.are(mistakes);
    }

    /// Returns what's wrong with the shortcuts in them.
    pub fn use_settings(&mut self, new: Settings, choices: Choices) -> Vec<Mistake> {
        self.world.choose(choices);
        self.devices.set_tap_to_click(new.touchpad.tap_to_click);
        if new.cursor != self.settings.cursor {
            self.mouse.use_theme(new.cursor.clone());
        }
        let (shortcuts, mistakes) = Shortcuts::new(&new.shortcuts);
        self.shortcuts = shortcuts;
        self.settings = new;
        mistakes
    }

    /// The screen has this size now. The world is the one that remembers it.
    pub(super) fn resize(&mut self, size: Size<i32, Physical>, refresh: i32) {
        let space = self.layers.arrange(size.into());
        self.world.resize_screen(size.into(), space);
        self.wayland.tell_screen(size, refresh);
    }
}
