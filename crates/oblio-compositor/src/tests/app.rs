use std::{
    fs::File,
    io::Write,
    os::{
        fd::{AsFd, BorrowedFd, OwnedFd},
        unix::net::UnixStream,
    },
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

use rustix::{
    fs::{MemfdFlags, ftruncate, memfd_create},
    pipe::pipe,
};
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, delegate_noop,
    protocol::{
        wl_buffer::{self, WlBuffer},
        wl_callback::{self, WlCallback},
        wl_compositor::WlCompositor,
        wl_keyboard::{self, WlKeyboard},
        wl_output::WlOutput,
        wl_pointer::{self, WlPointer},
        wl_region::WlRegion,
        wl_registry::{self, WlRegistry},
        wl_seat::WlSeat,
        wl_shm::{Format, WlShm},
        wl_shm_pool::WlShmPool,
        wl_surface::{self, WlSurface},
    },
};
use wayland_protocols::wp::linux_dmabuf::zv1::client::{
    zwp_linux_buffer_params_v1::{self, Flags, ZwpLinuxBufferParamsV1},
    zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
};
use wayland_protocols::wp::pointer_gestures::zv1::client::{
    zwp_pointer_gesture_hold_v1::{self, ZwpPointerGestureHoldV1},
    zwp_pointer_gesture_pinch_v1::{self, ZwpPointerGesturePinchV1},
    zwp_pointer_gesture_swipe_v1::{self, ZwpPointerGestureSwipeV1},
    zwp_pointer_gestures_v1::ZwpPointerGesturesV1,
};
use wayland_protocols::wp::viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter};
use wayland_protocols::xdg::decoration::zv1::client::{
    zxdg_decoration_manager_v1::ZxdgDecorationManagerV1,
    zxdg_toplevel_decoration_v1::{Mode, ZxdgToplevelDecorationV1},
};
use wayland_protocols::xdg::shell::client::{
    xdg_popup::{self, XdgPopup},
    xdg_positioner::{Anchor, ConstraintAdjustment, Gravity, XdgPositioner},
    xdg_surface::{self, XdgSurface},
    xdg_toplevel::{self, State, XdgToplevel},
    xdg_wm_base::{self, XdgWmBase},
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{Layer, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{self, Anchor as Side, KeyboardInteractivity, ZwlrLayerSurfaceV1},
};

use super::copies::Copies;
use oblio_shell_v1::{Event as News, OblioShellV1};

/// What the shell thinks: how many desktops there are, which one you see, and whether new windows are tiled there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Knows {
    pub desktops: Option<u32>,
    pub on_screen: Option<u32>,
    pub tiles_new_windows: Option<bool>,
}

/// The shell's end of the line, from the same file as ours.
#[allow(clippy::all, non_upper_case_globals, non_camel_case_types, unused)]
mod protocol {
    use wayland_client;

    pub mod __interfaces {
        use wayland_client::{backend as wayland_backend, protocol::__interfaces::*};
        wayland_scanner::generate_interfaces!("src/shell/oblio-shell.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_client_code!("src/shell/oblio-shell.xml");
}
pub use protocol::oblio_shell_v1;

/// A kind of picture: four bytes for each pixel, and one of them says nothing.
const XRGB: u32 = u32::from_le_bytes(*b"XR24");

/// What an app hears. The numbers are its own surfaces, in the order it made them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    KeyboardOn(usize),
    KeyboardOff(usize),
    /// Which key, and whether it went down.
    Key(u32, bool),
    MouseOn(usize),
    MouseOff(usize),
    Click(u32, bool),
    /// You want this window gone.
    Close(usize),
    /// Its menu was closed.
    MenuGone(usize),
    /// This many fingers do something on the touchpad.
    Fingers(&'static str, u32),
    /// They're further from each other, in percent of how they began.
    Apart(i32),
    /// They went this far, to the right and down.
    Went(i32, i32),
    /// They're gone, and it counts or it doesn't.
    FingersGone(&'static str, bool),
    /// The graphics card can or can't read its picture.
    CanRead(bool),
}

/// This many pixels next to each other. Every picture has others, so an old one on the screen is noticed. You only see through them when
/// the app says so.
fn colours(number: u8, pixels: i32, solid: u8) -> Vec<u8> {
    let pixel = |at: u8| [number.wrapping_mul(37) % 128, at * 7, number.wrapping_mul(91) % 128, solid];
    let some: Vec<u8> = (0..17).flat_map(pixel).collect();
    let bytes = pixels.max(0) as usize * 4;
    let mut all = some.repeat(bytes / some.len() + 1);
    all.truncate(bytes);
    all
}

/// The last thing an app heard about the size and the state of something it drew.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asked {
    pub size: (i32, i32),
    pub states: Vec<State>,
}

enum Role {
    Window(XdgToplevel),
    Menu(XdgPopup),
    Bar(ZwlrLayerSurfaceV1),
}

struct Thing {
    surface: WlSurface,
    xdg: Option<XdgSurface>,
    role: Option<Role>,
    frame: Option<ZxdgToplevelDecorationV1>,
    asked: Asked,
    on_screen: bool,
    /// Messages that it hasn't answered.
    unanswered: Vec<u32>,
    /// What it draws when it may choose itself.
    own_size: (i32, i32),
    /// Its last picture, and how big that was.
    picture: (Vec<u8>, (i32, i32)),
}

/// An app that really talks to the compositor. It draws what it's asked, at once, unless a test tells it not to.
pub struct App {
    connection: Connection,
    pub(super) queue: EventQueue<Ears>,
    pub(super) ears: Ears,
    /// Without this it's stuck: it doesn't listen and says nothing.
    pub awake: bool,
    /// It listens, but doesn't answer.
    pub answers: bool,
    /// The connection is gone.
    pub cut_off: bool,
    /// Its popups come out of this point, counted from what they belong to.
    pub popups_at: (i32, i32),
    /// How many pictures it drew. Each has other colours.
    drew: u8,
    /// You can see through the lower half of what it draws.
    pub see_through: bool,
}

#[derive(Default)]
pub(super) struct Ears {
    compositor: Option<WlCompositor>,
    shm: Option<WlShm>,
    card: Option<ZwpLinuxDmabufV1>,
    stretches: Option<WpViewporter>,
    shell: Option<XdgWmBase>,
    layers: Option<ZwlrLayerShellV1>,
    /// The numbers of what it's offered, by their names.
    offers: Vec<(String, u32)>,
    registry: Option<WlRegistry>,
    frames: Option<ZxdgDecorationManagerV1>,
    seat: Option<WlSeat>,
    gestures: Option<ZwpPointerGesturesV1>,
    pub(super) copies: Copies,
    pointer: Option<WlPointer>,
    /// The number of the last time that the mouse came to one of its windows.
    came: u32,
    things: Vec<Thing>,
    heard: Vec<Heard>,
    /// The number of the last click or key that went down: an app needs it to open a menu, and to copy.
    pub(super) last: u32,
    synced: usize,
    keyboard: Option<usize>,
    mouse: Option<usize>,
    /// Where the mouse was each time it heard that.
    moves: Vec<(f64, f64)>,
    /// How many times it was its turn to draw.
    turns: usize,
    /// Only the shell gets this.
    line: Option<OblioShellV1>,
    /// What it heard on it, one by one: `desktops 5`, `on_screen 1`, `done`.
    news: Vec<String>,
    /// What it knows since the last `done`, and what came after that.
    knows: Knows,
    coming: Knows,
}

impl App {
    pub fn new(socket: UnixStream) -> Self {
        let connection = Connection::from_socket(socket).unwrap();
        let queue = connection.new_event_queue();
        connection.display().get_registry(&queue.handle(), ());
        Self {
            connection,
            queue,
            ears: Ears::default(),
            awake: true,
            answers: true,
            cut_off: false,
            popups_at: (10, 10),
            drew: 0,
            see_through: false,
        }
    }

    /// Say what there is to say, hear what there is to hear, and answer. Returns whether anything happened.
    pub fn turn(&mut self) -> bool {
        if !self.awake || self.cut_off {
            return false;
        }
        let _ = self.connection.flush();
        // Nothing to read now isn't a problem; a connection that's closed is.
        let read = self.queue.prepare_read().map(|guard| guard.read());
        if let Some(Err(error)) = read
            && !matches!(&error, wayland_client::backend::WaylandError::Io(error) if error.kind() == std::io::ErrorKind::WouldBlock)
        {
            self.cut_off = true;
        }
        let heard = self.queue.dispatch_pending(&mut self.ears);
        self.cut_off |= heard.is_err();
        let answered = self.answers && self.answer();
        let _ = self.connection.flush();
        heard.unwrap_or_default() > 0 || answered
    }

    /// It talks without a pause, faster than anyone can listen, until this says that it's enough.
    pub fn never_stops(&self, id: usize, enough: &Arc<AtomicBool>) -> JoinHandle<()> {
        let (connection, surface, enough) =
            (self.connection.clone(), self.ears.things[id].surface.clone(), enough.clone());
        thread::spawn(move || {
            while !enough.load(Ordering::Relaxed) {
                (0..100).for_each(|_| surface.damage(0, 0, 1, 1));
                // It fails while there's no more room, and then there's enough to read anyway.
                let _ = connection.flush();
            }
        })
    }

    fn answer(&mut self) -> bool {
        let asked: Vec<usize> =
            (0..self.ears.things.len()).filter(|id| !self.ears.things[*id].unanswered.is_empty()).collect();
        asked.iter().for_each(|id| self.answer_now(*id));
        !asked.is_empty()
    }

    /// Answer the newest message about this one, and draw what it asks.
    pub fn answer_now(&mut self, id: usize) {
        let size = self.say_yes(id);
        self.draw(id, size);
    }

    /// The same, with a picture that the graphics card is still drawing.
    pub fn answer_on_card(&mut self, id: usize) -> OwnedFd {
        let size = self.say_yes(id);
        self.draw_on_card(id, size)
    }

    /// The size that it was asked for.
    fn say_yes(&mut self, id: usize) -> (i32, i32) {
        let thing = &mut self.ears.things[id];
        if let Some(message) = thing.unanswered.drain(..).next_back() {
            match (&thing.role, &thing.xdg) {
                (Some(Role::Bar(bar)), _) => bar.ack_configure(message),
                (_, Some(xdg)) => xdg.ack_configure(message),
                _ => {}
            }
        }
        let (asked, own) = (thing.asked.size, thing.own_size);
        (if asked.0 == 0 { own.0 } else { asked.0 }, if asked.1 == 0 { own.1 } else { asked.1 })
    }

    pub fn draw(&mut self, id: usize, size: (i32, i32)) {
        self.drew = self.drew.wrapping_add(1);
        let half = size.0 * (size.1 / 2);
        let mut picture = colours(self.drew, half, 255);
        picture.extend(colours(self.drew, size.0 * size.1 - half, 128));
        self.ears.things[id].picture = (picture, size);
        self.hand_over_drawn(id, (0, 0), size);
    }

    /// Draw only this much of it again, and say so. The rest stays as it was.
    pub fn draw_some(&mut self, id: usize, (x, y): (i32, i32), (width, height): (i32, i32)) {
        self.drew = self.drew.wrapping_add(1);
        let (picture, (whole, tall)) = &mut self.ears.things[id].picture;
        for row in y..y + height {
            let start = ((row * *whole + x) * 4) as usize;
            picture[start..start + width as usize * 4].copy_from_slice(&colours(
                self.drew,
                width,
                if row < *tall / 2 { 255 } else { 128 },
            ));
        }
        self.hand_over_drawn(id, (x, y), (width, height));
    }

    /// From its next picture on, it's shown in this size, whatever it draws. Only once for each.
    pub fn stretches(&self, id: usize) -> WpViewport {
        self.ears.stretches.as_ref().unwrap().get_viewport(&self.ears.things[id].surface, &self.queue.handle(), ())
    }

    /// Does it think that you see it?
    pub fn is_on_a_screen(&self, id: usize) -> bool {
        self.ears.things[id].on_screen
    }

    /// How big its last picture was.
    pub fn drawn(&self, id: usize) -> (i32, i32) {
        self.ears.things[id].picture.1
    }

    fn hand_over_drawn(&mut self, id: usize, new_at: (i32, i32), new: (i32, i32)) {
        let (pixels, (width, height)) = &self.ears.things[id].picture;
        let (width, height) = (*width, *height);
        let handle = self.queue.handle();
        let bytes = width * height * 4;
        let memory = memfd_create("picture", MemfdFlags::CLOEXEC).unwrap();
        ftruncate(&memory, bytes as u64).unwrap();
        File::from(memory.try_clone().unwrap()).write_all(pixels).unwrap();
        let pool = self.ears.shm.as_ref().unwrap().create_pool(memory.as_fd(), bytes, &handle, ());
        let kind = if self.see_through { Format::Argb8888 } else { Format::Xrgb8888 };
        let picture = pool.create_buffer(0, width, height, width * 4, kind, &handle, ());
        pool.destroy();
        let solid = self.ears.compositor.as_ref().unwrap().create_region(&handle, ());
        solid.add(0, 0, width, height / 2);
        self.ears.things[id].surface.set_opaque_region(Some(&solid));
        self.hand_over(id, &picture, new_at, new);
    }

    fn hand_over(&mut self, id: usize, picture: &WlBuffer, (x, y): (i32, i32), (width, height): (i32, i32)) {
        let surface = &self.ears.things[id].surface;
        surface.attach(Some(picture), 0, 0);
        surface.damage(x, y, width, height);
        surface.commit();
    }

    /// Draw it on the graphics card, and hand it over before the card is done. It's done when you write something into what you get.
    pub fn draw_on_card(&mut self, id: usize, size: (i32, i32)) -> OwnedFd {
        // Nobody looks at the picture. All that counts is that there's nothing to read yet, just like with a real one.
        let (picture, card) = pipe().unwrap();
        let picture = self.on_card(picture.as_fd(), size).create_immed(
            size.0,
            size.1,
            XRGB,
            Flags::empty(),
            &self.queue.handle(),
            (),
        );
        self.hand_over(id, &picture, (0, 0), size);
        card
    }

    /// Ask first whether the card can read a picture. The answer is `CanRead`.
    pub fn ask_card(&mut self, size: (i32, i32)) {
        let (picture, _) = pipe().unwrap();
        self.on_card(picture.as_fd(), size).create(size.0, size.1, XRGB, Flags::empty());
    }

    fn on_card(&self, picture: BorrowedFd, (width, _): (i32, i32)) -> ZwpLinuxBufferParamsV1 {
        let about = self.ears.card.as_ref().unwrap().create_params(&self.queue.handle(), ());
        about.add(picture, 0, 0, (width as u32).wrapping_mul(4), 0, 0);
        about
    }

    /// Show its own cursor while the mouse is on one of its windows. Its tip is in the corner.
    pub fn cursor(&mut self, size: (i32, i32)) -> usize {
        let id = self.surface();
        let surface = &self.ears.things[id].surface;
        self.ears.pointer.as_ref().unwrap().set_cursor(self.ears.came, Some(surface), 0, 0);
        self.draw(id, size);
        id
    }

    fn surface(&mut self) -> usize {
        let id = self.ears.things.len();
        let surface = self.ears.compositor.as_ref().unwrap().create_surface(&self.queue.handle(), id);
        let (asked, unanswered) = (Asked::default(), Vec::new());
        self.ears.things.push(Thing {
            surface,
            xdg: None,
            role: None,
            frame: None,
            asked,
            on_screen: false,
            unanswered,
            own_size: (300, 200),
            picture: (Vec::new(), (0, 0)),
        });
        id
    }

    /// Ask for a window. It's there once the compositor has answered, and the app has drawn it.
    pub fn window(&mut self, title: &str) -> usize {
        let id = self.surface();
        self.window_on(id, title);
        id
    }

    /// The same on a surface that had one before.
    pub fn window_on(&mut self, id: usize, title: &str) {
        let window = self.toplevel(id, title);
        self.finish(id, window);
    }

    /// One that says something about itself before it opens.
    pub fn window_that(&mut self, title: &str, says: impl FnOnce(&Self, &XdgToplevel)) -> usize {
        let id = self.surface();
        let window = self.toplevel(id, title);
        says(self, &window);
        self.finish(id, window);
        id
    }

    fn toplevel(&mut self, id: usize, title: &str) -> XdgToplevel {
        let handle = self.queue.handle();
        let xdg = self.ears.shell.as_ref().unwrap().get_xdg_surface(&self.ears.things[id].surface, &handle, id);
        let window = xdg.get_toplevel(&handle, id);
        window.set_app_id("test".into());
        window.set_title(title.into());
        // Like most apps: the title bar is for the desktop to draw.
        let frame = self.ears.frames.as_ref().unwrap().get_toplevel_decoration(&window, &handle, ());
        frame.set_mode(Mode::ServerSide);
        self.ears.things[id].frame = Some(frame);
        self.ears.things[id].xdg = Some(xdg);
        window
    }

    fn finish(&mut self, id: usize, window: XdgToplevel) {
        self.ears.things[id].role = Some(Role::Window(window));
        self.ears.things[id].surface.commit();
    }

    /// A menu over this window or menu, opened by the last click.
    pub fn menu(&mut self, over: usize) -> usize {
        self.popup(|_| over, true)
    }

    /// A popup that belongs to whatever `over` says, which can be nonsense.
    pub fn popup(&mut self, over: impl Fn(usize) -> usize, is_menu: bool) -> usize {
        let id = self.surface();
        let (handle, shell) = (self.queue.handle(), self.ears.shell.clone().unwrap());
        let xdg = shell.get_xdg_surface(&self.ears.things[id].surface, &handle, id);
        self.ears.things[id].xdg = Some(xdg.clone());
        let wish = shell.create_positioner(&handle, ());
        wish.set_size(100, 80);
        wish.set_anchor_rect(self.popups_at.0, self.popups_at.1, 1, 1);
        wish.set_anchor(Anchor::BottomRight);
        wish.set_gravity(Gravity::BottomRight);
        // It may move over when it doesn't fit.
        wish.set_constraint_adjustment(ConstraintAdjustment::SlideX | ConstraintAdjustment::SlideY);
        let popup = xdg.get_popup(self.ears.things[over(id)].xdg.as_ref(), &wish, &handle, id);
        if let Some(Role::Bar(bar)) = &self.ears.things[over(id)].role {
            bar.get_popup(&popup);
        }
        if is_menu {
            popup.grab(self.ears.seat.as_ref().unwrap(), self.ears.last);
        }
        self.ears.things[id].own_size = (100, 80);
        self.ears.things[id].role = Some(Role::Menu(popup));
        self.ears.things[id].surface.commit();
        id
    }

    /// Two popups, and each belongs to the other.
    pub fn popups_in_a_circle(&mut self) {
        let (one, other) = (self.surface(), self.surface());
        let (handle, shell) = (self.queue.handle(), self.ears.shell.clone().unwrap());
        for id in [one, other] {
            self.ears.things[id].xdg = Some(shell.get_xdg_surface(&self.ears.things[id].surface, &handle, id));
        }
        let wish = shell.create_positioner(&handle, ());
        wish.set_size(100, 80);
        wish.set_anchor_rect(0, 0, 1, 1);
        for (id, over) in [(one, other), (other, one)] {
            let over = self.ears.things[over].xdg.clone();
            let popup = self.ears.things[id].xdg.as_ref().unwrap().get_popup(over.as_ref(), &wish, &handle, id);
            self.ears.things[id].role = Some(Role::Menu(popup));
            self.ears.things[id].surface.commit();
        }
    }

    /// A bar over the whole width at the top, that keeps its room.
    pub fn bar(&mut self, height: i32) -> usize {
        self.on_layer(Layer::Top, height, KeyboardInteractivity::None)
    }

    pub fn on_layer(&mut self, layer: Layer, height: i32, keyboard: KeyboardInteractivity) -> usize {
        let id = self.surface();
        self.use_for_layer(id, layer, height, keyboard);
        id
    }

    /// The same, with a surface that was something else before.
    pub fn use_for_layer(&mut self, id: usize, layer: Layer, height: i32, keyboard: KeyboardInteractivity) {
        let handle = self.queue.handle();
        let (shell, surface) = (self.ears.layers.as_ref().unwrap(), &self.ears.things[id].surface);
        let bar = shell.get_layer_surface(surface, None, layer, "test".into(), &handle, id);
        bar.set_anchor(Side::Top | Side::Left | Side::Right);
        bar.set_size(0, height as u32);
        bar.set_exclusive_zone(height);
        bar.set_keyboard_interactivity(keyboard);
        surface.commit();
        self.ears.things[id].role = Some(Role::Bar(bar));
    }

    /// Take its picture away. It can ask for its size again after that.
    pub fn hide(&mut self, id: usize) {
        self.ears.things[id].surface.attach(None, 0, 0);
        self.ask(id);
    }

    /// Say that something is new, without a picture. When there's none yet, that asks how big it may be.
    pub fn ask(&mut self, id: usize) {
        self.ears.things[id].surface.commit();
    }

    /// How many messages about it this app hasn't answered.
    pub fn unanswered(&self, id: usize) -> usize {
        self.ears.things[id].unanswered.len()
    }

    /// Close it.
    pub fn close(&mut self, id: usize) {
        let thing = &mut self.ears.things[id];
        thing.frame.take().into_iter().for_each(|frame| frame.destroy());
        match thing.role.take() {
            Some(Role::Window(window)) => window.destroy(),
            Some(Role::Menu(menu)) => menu.destroy(),
            Some(Role::Bar(bar)) => bar.destroy(),
            None => {}
        }
        thing.xdg.take().into_iter().for_each(|xdg| xdg.destroy());
        thing.unanswered.clear();
        thing.surface.attach(None, 0, 0);
        thing.surface.commit();
    }

    pub fn toplevel_of(&self, id: usize) -> &XdgToplevel {
        match &self.ears.things[id].role {
            Some(Role::Window(window)) => window,
            _ => panic!("{id} isn't a window"),
        }
    }

    pub fn asked(&self, id: usize) -> &Asked {
        &self.ears.things[id].asked
    }

    /// Everything it heard since the last time you asked.
    pub fn heard(&mut self) -> Vec<Heard> {
        std::mem::take(&mut self.ears.heard)
    }

    /// Which one of its surfaces has the keyboard and which one the mouse is on, going by all that the app ever heard.
    pub fn has(&self) -> (Option<usize>, Option<usize>) {
        (self.ears.keyboard, self.ears.mouse)
    }

    /// Everywhere the mouse was since the last time you asked, counted from the corner of what it was on.
    pub fn moves(&mut self) -> Vec<(f64, f64)> {
        std::mem::take(&mut self.ears.moves)
    }

    /// It wants to draw again, and asks to hear when it's time.
    pub fn ask_for_a_turn(&mut self, id: usize) {
        let surface = &self.ears.things[id].surface;
        surface.frame(&self.queue.handle(), Turn);
        surface.commit();
    }

    /// What it heard about the desktop since the last time you asked. Only the shell hears something.
    pub fn news(&mut self) -> Vec<String> {
        std::mem::take(&mut self.ears.news)
    }

    pub fn knows(&self) -> Knows {
        self.ears.knows
    }

    /// The number of this, if it's offered.
    pub fn offered(&self, what: &str) -> Option<u32> {
        self.ears.offers.iter().find(|(name, _)| name == what).map(|(_, number)| *number)
    }

    /// Use the layers, with a number that nobody told it.
    pub fn guess_layers(&mut self, number: u32) {
        let registry = self.ears.registry.as_ref().unwrap();
        self.ears.layers = Some(registry.bind(number, 4, &self.queue.handle(), ()));
    }

    /// The line that only the shell has.
    pub fn line(&self) -> Option<&OblioShellV1> {
        self.ears.line.as_ref()
    }

    pub fn turns(&self) -> usize {
        self.ears.turns
    }

    pub fn is_connected(&self) -> bool {
        self.ears.synced > 0
    }
}

impl Dispatch<WlRegistry, ()> for Ears {
    fn event(
        ears: &mut Self,
        registry: &WlRegistry,
        event: wl_registry::Event,
        (): &(),
        connection: &Connection,
        handle: &QueueHandle<Self>,
    ) {
        let wl_registry::Event::Global { name, interface, version } = event else { return };
        ears.registry = Some(registry.clone());
        ears.offers.push((interface.clone(), name));
        match interface.as_str() {
            "wl_compositor" => ears.compositor = Some(registry.bind(name, version.min(4), handle, ())),
            "zwp_linux_dmabuf_v1" => ears.card = Some(registry.bind(name, 3, handle, ())),
            "wp_viewporter" => ears.stretches = Some(registry.bind(name, 1, handle, ())),
            "wl_shm" => ears.shm = Some(registry.bind(name, 1, handle, ())),
            "xdg_wm_base" => ears.shell = Some(registry.bind(name, version.min(6), handle, ())),
            "zwlr_layer_shell_v1" => ears.layers = Some(registry.bind(name, version.min(4), handle, ())),
            "zxdg_decoration_manager_v1" => ears.frames = Some(registry.bind(name, 1, handle, ())),
            "oblio_shell_v1" => ears.line = Some(registry.bind(name, version, handle, ())),
            "wl_data_device_manager" => ears.copies.copied.manager = Some(registry.bind(name, 3, handle, ())),
            "zwp_primary_selection_device_manager_v1" => {
                ears.copies.selected.manager = Some(registry.bind(name, 1, handle, ()));
            }
            "zwp_pointer_gestures_v1" => ears.gestures = Some(registry.bind(name, 3, handle, ())),
            "wl_output" => {
                registry.bind::<WlOutput, _, _>(name, 1, handle, ());
            }
            "wl_seat" => {
                let seat: WlSeat = registry.bind(name, version.min(5), handle, ());
                ears.pointer = Some(seat.get_pointer(handle, ()));
                seat.get_keyboard(handle, ());
                ears.seat = Some(seat);
                connection.display().sync(handle, ());
            }
            _ => {}
        }
    }
}

impl Dispatch<WlCallback, ()> for Ears {
    fn event(
        ears: &mut Self,
        _: &WlCallback,
        _: wl_callback::Event,
        (): &(),
        _: &Connection,
        handle: &QueueHandle<Self>,
    ) {
        ears.synced += 1;
        ears.starts(handle);
    }
}

impl Dispatch<OblioShellV1, ()> for Ears {
    fn event(ears: &mut Self, _: &OblioShellV1, event: News, (): &(), _: &Connection, _: &QueueHandle<Self>) {
        ears.news.push(match event {
            News::Desktops { count } => {
                ears.coming.desktops = Some(count);
                format!("desktops {count}")
            }
            News::OnScreen { desktop } => {
                ears.coming.on_screen = Some(desktop);
                format!("on_screen {desktop}")
            }
            News::TilesNewWindows { yes } => {
                ears.coming.tiles_new_windows = Some(yes == 1);
                format!("tiles_new_windows {yes}")
            }
            News::Mistakes { text } => format!("mistakes {text}"),
            News::Done => {
                ears.knows = ears.coming;
                "done".into()
            }
        });
    }
}

/// Which one of its own surfaces this is.
fn number(surface: &WlSurface) -> usize {
    *surface.data::<usize>().unwrap()
}

impl Dispatch<WlPointer, ()> for Ears {
    fn event(ears: &mut Self, _: &WlPointer, event: wl_pointer::Event, (): &(), _: &Connection, _: &QueueHandle<Self>) {
        ears.heard.push(match event {
            wl_pointer::Event::Enter { surface, serial, .. } => {
                ears.came = serial;
                ears.mouse = Some(number(&surface));
                Heard::MouseOn(number(&surface))
            }
            wl_pointer::Event::Leave { surface, .. } => {
                ears.mouse = None;
                Heard::MouseOff(number(&surface))
            }
            wl_pointer::Event::Button { serial, button, state, .. } => {
                let down = state == WEnum::Value(wl_pointer::ButtonState::Pressed);
                if down {
                    ears.last = serial;
                }
                Heard::Click(button, down)
            }
            wl_pointer::Event::Motion { surface_x, surface_y, .. } => {
                ears.moves.push((surface_x, surface_y));
                return;
            }
            _ => return,
        });
    }
}

impl Ears {
    /// It heard of everything that we offer.
    fn starts(&mut self, handle: &QueueHandle<Self>) {
        self.seat.iter().for_each(|seat| self.copies.meet(seat, handle));
        let (Some(gestures), Some(pointer)) = (&self.gestures, &self.pointer) else { return };
        gestures.get_swipe_gesture(pointer, handle, ());
        gestures.get_pinch_gesture(pointer, handle, ());
        gestures.get_hold_gesture(pointer, handle, ());
    }
}

impl Dispatch<ZwpPointerGestureSwipeV1, ()> for Ears {
    fn event(
        ears: &mut Self,
        _: &ZwpPointerGestureSwipeV1,
        event: zwp_pointer_gesture_swipe_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_pointer_gesture_swipe_v1::Event;
        ears.heard.push(match event {
            Event::Begin { fingers, .. } => Heard::Fingers("swipe", fingers),
            Event::Update { dx, dy, .. } => Heard::Went(dx as i32, dy as i32),
            Event::End { cancelled, .. } => Heard::FingersGone("swipe", cancelled == 0),
            _ => return,
        });
    }
}

impl Dispatch<ZwpPointerGesturePinchV1, ()> for Ears {
    fn event(
        ears: &mut Self,
        _: &ZwpPointerGesturePinchV1,
        event: zwp_pointer_gesture_pinch_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_pointer_gesture_pinch_v1::Event;
        ears.heard.push(match event {
            Event::Begin { fingers, .. } => Heard::Fingers("pinch", fingers),
            Event::Update { scale, .. } => Heard::Apart((scale * 100.0).round() as i32),
            Event::End { cancelled, .. } => Heard::FingersGone("pinch", cancelled == 0),
            _ => return,
        });
    }
}

impl Dispatch<ZwpPointerGestureHoldV1, ()> for Ears {
    fn event(
        ears: &mut Self,
        _: &ZwpPointerGestureHoldV1,
        event: zwp_pointer_gesture_hold_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_pointer_gesture_hold_v1::Event;
        ears.heard.push(match event {
            Event::Begin { fingers, .. } => Heard::Fingers("hold", fingers),
            Event::End { cancelled, .. } => Heard::FingersGone("hold", cancelled == 0),
            _ => return,
        });
    }
}

/// Nobody looks at this picture any more.
impl Dispatch<WlBuffer, ()> for Ears {
    fn event(_: &mut Self, picture: &WlBuffer, _: wl_buffer::Event, (): &(), _: &Connection, _: &QueueHandle<Self>) {
        picture.destroy();
    }
}

/// It's this one's turn to draw.
struct Turn;

impl Dispatch<WlCallback, Turn> for Ears {
    fn event(ears: &mut Self, _: &WlCallback, _: wl_callback::Event, _: &Turn, _: &Connection, _: &QueueHandle<Self>) {
        ears.turns += 1;
    }
}

impl Dispatch<WlKeyboard, ()> for Ears {
    fn event(
        ears: &mut Self,
        _: &WlKeyboard,
        event: wl_keyboard::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        ears.heard.push(match event {
            wl_keyboard::Event::Enter { surface, .. } => {
                ears.keyboard = Some(number(&surface));
                Heard::KeyboardOn(number(&surface))
            }
            wl_keyboard::Event::Leave { surface, .. } => {
                ears.keyboard = None;
                Heard::KeyboardOff(number(&surface))
            }
            wl_keyboard::Event::Key { serial, key, state, .. } => {
                let down = state == WEnum::Value(wl_keyboard::KeyState::Pressed);
                if down {
                    ears.last = serial;
                }
                Heard::Key(key, down)
            }
            _ => return,
        });
    }
}

impl Dispatch<XdgWmBase, ()> for Ears {
    fn event(
        _: &mut Self,
        shell: &XdgWmBase,
        event: xdg_wm_base::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            shell.pong(serial);
        }
    }
}

impl Dispatch<XdgSurface, usize> for Ears {
    fn event(
        ears: &mut Self,
        _: &XdgSurface,
        event: xdg_surface::Event,
        id: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            ears.things[*id].unanswered.push(serial);
        }
    }
}

impl Dispatch<XdgToplevel, usize> for Ears {
    fn event(
        ears: &mut Self,
        _: &XdgToplevel,
        event: xdg_toplevel::Event,
        id: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            xdg_toplevel::Event::Configure { width, height, states } => {
                let (numbers, _) = states.as_chunks::<4>();
                let states = numbers.iter().filter_map(|number| u32::from_ne_bytes(*number).try_into().ok()).collect();
                ears.things[*id].asked = Asked { size: (width, height), states };
            }
            xdg_toplevel::Event::Close => ears.heard.push(Heard::Close(*id)),
            _ => {}
        }
    }
}

impl Dispatch<XdgPopup, usize> for Ears {
    fn event(
        ears: &mut Self,
        _: &XdgPopup,
        event: xdg_popup::Event,
        id: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            xdg_popup::Event::Configure { width, height, .. } => ears.things[*id].asked.size = (width, height),
            xdg_popup::Event::PopupDone => ears.heard.push(Heard::MenuGone(*id)),
            _ => {}
        }
    }
}

impl Dispatch<ZwlrLayerSurfaceV1, usize> for Ears {
    fn event(
        ears: &mut Self,
        _: &ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        id: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zwlr_layer_surface_v1::Event::Configure { serial, width, height } = event {
            ears.things[*id].asked.size = (width as i32, height as i32);
            ears.things[*id].unanswered.push(serial);
        }
    }
}

impl Dispatch<ZwpLinuxBufferParamsV1, ()> for Ears {
    fn event(
        ears: &mut Self,
        _: &ZwpLinuxBufferParamsV1,
        event: zwp_linux_buffer_params_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        ears.heard.push(Heard::CanRead(matches!(event, zwp_linux_buffer_params_v1::Event::Created { .. })));
    }

    wayland_client::event_created_child!(Self, ZwpLinuxBufferParamsV1, [
        zwp_linux_buffer_params_v1::EVT_CREATED_OPCODE => (WlBuffer, ()),
    ]);
}

// These say nothing that a test wants to know.
delegate_noop!(Ears: ignore ZwpLinuxDmabufV1);
delegate_noop!(Ears: WlCompositor);
delegate_noop!(Ears: WpViewport);
delegate_noop!(Ears: WpViewporter);
delegate_noop!(Ears: WlRegion);
delegate_noop!(Ears: WlShmPool);
delegate_noop!(Ears: XdgPositioner);
delegate_noop!(Ears: ZwlrLayerShellV1);
delegate_noop!(Ears: ZxdgDecorationManagerV1);
delegate_noop!(Ears: ignore ZxdgToplevelDecorationV1);
delegate_noop!(Ears: ignore WlShm);
delegate_noop!(Ears: ZwpPointerGesturesV1);
delegate_noop!(Ears: ignore WlOutput);
delegate_noop!(Ears: ignore WlSeat);

impl Dispatch<WlSurface, usize> for Ears {
    fn event(
        ears: &mut Self,
        _: &WlSurface,
        event: wl_surface::Event,
        id: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_surface::Event::Enter { .. } => ears.things[*id].on_screen = true,
            wl_surface::Event::Leave { .. } => ears.things[*id].on_screen = false,
            _ => {}
        }
    }
}
