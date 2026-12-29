// The computer itself: its screen, keyboard and mouse, without another desktop. One screen for now.

use std::{cell::RefCell, error::Error, fs, io, rc::Rc, time::Instant};

use oblio_say::Trouble;
use rustix::fs::OFlags;
use smithay::{
    backend::{
        SwapBuffersError,
        allocator::{
            Fourcc,
            format::FormatSet,
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
        },
        drm::{
            DrmDevice, DrmDeviceFd, DrmDeviceNotifier, DrmEvent,
            compositor::{DrmCompositor, FrameFlags, PrimaryPlaneElement, RenderFrameError},
            exporter::gbm::GbmFramebufferExporter,
        },
        egl::EGLDisplay,
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        renderer::{Color32F, element::RenderElement, gles::GlesRenderer},
        session::{
            Event as SessionEvent, Session,
            libseat::{LibSeatSession, LibSeatSessionNotifier},
        },
        udev::{self, UdevBackend},
    },
    output::{Mode as OutputMode, OutputModeSource},
    reexports::{
        calloop::{Dispatcher, EventLoop, LoopHandle},
        drm::control::{Device, Mode, ModeFlags, ModeTypeFlags, connector, crtc},
        input::Libinput,
    },
    utils::{DeviceFd, Physical, Size, Transform},
};

use super::{
    Devices, News, Terminals, card,
    last_picture::LastPicture,
    refused::{Next, Refused},
    waiting::Waiting,
};

pub struct Screen {
    renderer: GlesRenderer,
    card: Rc<RefCell<Card>>,
}

/// The part of the graphics card that puts pictures on the screen. The listener has it too: it hears when one is there.
struct Card {
    device: DrmDevice,
    memory: GbmDevice<DrmDeviceFd>,
    /// The kinds of pictures that we can draw on.
    kinds: FormatSet,
    /// Nothing while no screen is connected. That's normal: everything goes on, and nobody sees it until there's one again.
    shows: Option<Shows>,
    /// How the screen shows pictures. While there's none, that of the last one, so all windows stay where they are.
    mode: OutputMode,
    /// We gave it a picture that you can't see yet.
    waiting: Waiting,
    refused: Refused,
    last: LastPicture,
    trouble: Trouble,
}

/// A screen that's connected, and what's on it.
struct Shows {
    plug: Plug,
    pictures: DrmCompositor<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, (), DrmDeviceFd>,
}

/// Where a screen is connected, what drives it, and how it shows pictures.
#[derive(Clone, Copy, PartialEq)]
struct Plug {
    connector: connector::Handle,
    crtc: crtc::Handle,
    mode: Mode,
}

pub struct Listener {
    session: LibSeatSessionNotifier,
    input: LibinputInputBackend,
    devices: Devices,
    screen: DrmDeviceNotifier,
    plugged: UdevBackend,
    card: Rc<RefCell<Card>>,
}

/// It's our turn on this computer, and it has a screen.
pub struct Turn {
    session: LibSeatSession,
    news: LibSeatSessionNotifier,
    card: DrmDeviceFd,
    plugged: UdevBackend,
}

impl Turn {
    /// We can be started while you're in a text terminal, for a new version of us. Then it's our turn when you're back. There can also
    /// be no screen: some are gone for the computer when you turn them off.
    pub(super) fn wait() -> Result<Self, Box<dyn Error>> {
        let (mut session, news) = LibSeatSession::new()?;
        let news = Dispatcher::new(news, |_, (), ()| ());
        let mut events: EventLoop<()> = EventLoop::try_new()?;
        let listening = events.handle().register_dispatcher(news.clone())?;
        while !session.is_active() {
            events.dispatch(None, &mut ())?;
        }
        let path = udev::primary_gpu(session.seat())?.ok_or("there's no graphics card")?;
        let card = session.open(&path, OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK)?;
        let card = DrmDeviceFd::new(DeviceFd::from(card));
        // This listens before we look, or we could miss one.
        let plugged = Dispatcher::new(UdevBackend::new(session.seat())?, |_, (), ()| ());
        let watching = events.handle().register_dispatcher(plugged.clone())?;
        while !session.is_active() || find_screen(&card, None)?.is_none() {
            if session.is_active() && another_card_has_a_screen() {
                return Err("the screen is on another graphics card, and we can't use that one yet".into());
            }
            events.dispatch(None, &mut ())?;
        }
        events.handle().remove(watching);
        events.handle().remove(listening);
        Ok(Self { session, news: news.into_source_inner(), card, plugged: plugged.into_source_inner() })
    }
}

pub(super) fn open(turn: Turn) -> Result<(Screen, Listener, Terminals, Devices), Box<dyn Error>> {
    let Turn { session, news, card: file, plugged } = turn;
    let seat = session.seat();
    let (device, screen) = DrmDevice::new(file.clone(), true)?;
    let memory = GbmDevice::new(file)?;

    card::load_only_its_driver(&device);
    // SAFETY: nobody else uses this display.
    let display = unsafe { EGLDisplay::new(memory.clone())? };
    // SAFETY: we only use it here, on one thread.
    let renderer = unsafe { GlesRenderer::new(card::first_in_line(&display)?)? };

    let plug = find_screen(&device, None)?.ok_or("no screen is connected")?;
    let mut card = Card {
        device,
        memory,
        kinds: renderer.egl_context().dmabuf_render_formats().clone(),
        shows: None,
        mode: plug.mode.into(),
        waiting: Waiting::default(),
        refused: Refused::default(),
        last: LastPicture::default(),
        trouble: Trouble::default(),
    };
    card.show_on(plug)?;
    let card = Rc::new(RefCell::new(card));

    let mut input = Libinput::new_with_udev(LibinputSessionInterface::from(session.clone()));
    input.udev_assign_seat(&seat).map_err(|()| "can't use the keyboard and the mouse")?;

    let (input, devices) = (LibinputInputBackend::new(input), Devices::default());
    let listener = Listener { session: news, input, devices: devices.clone(), screen, plugged, card: card.clone() };
    Ok((Screen { renderer, card }, listener, Terminals::of(session), devices))
}

/// The screen to show things on: the one we have now, for as long as it's connected, or else the first one. It gets its own size, as fast as
/// it can go, but never with half pictures (interlaced): some TVs have those, and they flicker.
fn find_screen(device: &impl Device, now: Option<connector::Handle>) -> io::Result<Option<Plug>> {
    let parts = device.resource_handles()?;
    let mut first = None;
    for handle in parts.connectors() {
        let connector = device.get_connector(*handle, true)?;
        let modes = connector.modes();
        let own = modes.iter().find(|mode| mode.mode_type().contains(ModeTypeFlags::PREFERRED)).or(modes.first());
        let (connector::State::Connected, Some(own)) = (connector.state(), own) else { continue };
        let same_size = modes.iter().filter(|mode| mode.size() == own.size());
        let fastest = same_size
            .max_by_key(|mode| (!mode.flags().contains(ModeFlags::INTERLACE), OutputMode::from(**mode).refresh))
            .unwrap_or(own);

        let encoders = connector.encoders().iter().filter_map(|encoder| device.get_encoder(*encoder).ok());
        let mut crtcs = encoders.flat_map(|encoder| parts.filter_crtcs(encoder.possible_crtcs()));
        let Some(crtc) = crtcs.next() else { continue };
        let plug = Plug { connector: *handle, crtc, mode: *fastest };
        if now.is_none_or(|now| now == *handle) {
            return Ok(Some(plug));
        }
        first.get_or_insert(plug);
    }
    Ok(first)
}

/// Then waiting for one on ours is no use, and you'd have no keyboard while we do.
fn another_card_has_a_screen() -> bool {
    let connectors = fs::read_dir("/sys/class/drm").into_iter().flatten().flatten();
    connectors
        .filter_map(|connector| fs::read_to_string(connector.path().join("status")).ok())
        .any(|status| status.trim() == "connected")
}

impl Screen {
    pub(super) fn size(&self) -> Size<i32, Physical> {
        self.card.borrow().mode.size
    }

    pub(super) fn refresh(&self) -> i32 {
        self.card.borrow().mode.refresh
    }

    pub(super) fn is_ready(&self) -> bool {
        let card = self.card.borrow();
        card.shows.is_some() && card.waiting.until().is_none() && card.device.is_active()
    }

    /// When to look again if the graphics card forgot us. In a text terminal the screen isn't ours, and then there's nothing to look for.
    pub(super) fn too_long_at(&self) -> Option<Instant> {
        let card = self.card.borrow();
        card.waiting.until().filter(|_| card.device.is_active())
    }

    /// Start over if we've waited too long. Returns whether we did: then the last picture may be gone.
    pub(super) fn starts_over(&mut self, now: Instant) -> bool {
        let mut card = self.card.borrow_mut();
        let too_long = card.waiting.is_too_long(now) && card.device.is_active();
        if too_long {
            card.start_over();
        }
        too_long
    }

    pub(super) fn renderer(&mut self) -> &mut GlesRenderer {
        &mut self.renderer
    }

    /// The graphics card has a few pictures that it uses in turn. Each is brought up to date from where it was.
    pub(super) fn show<T: RenderElement<GlesRenderer>>(
        &mut self,
        things: &[T],
        background: Color32F,
    ) -> Result<bool, Box<dyn Error>> {
        let mut card = self.card.borrow_mut();
        let Card { shows: Some(Shows { pictures, .. }), waiting, refused, last, mode, .. } = &mut *card else {
            return Ok(false);
        };
        if !last.becomes(things, background, mode.size) {
            return Ok(false);
        }
        // A cursor that's too big for that is drawn like everything else.
        let itself =
            if refused.may_lay_the_cursor() { FrameFlags::ALLOW_CURSOR_PLANE_SCANOUT } else { FrameFlags::empty() };
        let drawn = pictures.render_frame(&mut self.renderer, things, background, itself);
        let shown = match drawn {
            Ok(drawn) if drawn.is_empty => return Ok(false),
            Ok(drawn) => {
                // Mostly the screen itself waits until the card is done with the picture. Not every card can do that.
                if drawn.needs_sync()
                    && let PrimaryPlaneElement::Swapchain(picture) = &drawn.primary_element
                {
                    // When that goes wrong, you see half a picture once.
                    let _ = picture.sync.wait();
                }
                drop(drawn);
                pictures.queue_frame(())
            }
            Err(RenderFrameError::PrepareFrame(error)) => Err(error),
            Err(RenderFrameError::RenderFrame(error)) => return Err(error.into()),
        };
        match shown.map_err(SwapBuffersError::from) {
            Ok(()) => {
                refused.took_one();
                waiting.for_the_screen(Instant::now());
            }
            // Not now, but later. It's also what we hear when you just went to a terminal: the screen is taken away first, and we're told
            // right after.
            Err(SwapBuffersError::TemporaryFailure(_)) => waiting.before_trying_again(Instant::now()),
            Err(error) => card.refuses(error)?,
        }
        Ok(true)
    }
}

impl Card {
    /// From now on, pictures go to this screen. The one before it has to be gone.
    fn show_on(&mut self, plug: Plug) -> Result<(), Box<dyn Error>> {
        let surface = self.device.create_surface(plug.crtc, plug.mode, &[plug.connector])?;
        let mode = OutputMode::from(plug.mode);
        let pictures = DrmCompositor::new(
            OutputModeSource::Static { size: mode.size, scale: 1.0.into(), transform: Transform::Normal },
            surface,
            None,
            GbmAllocator::new(self.memory.clone(), GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT),
            GbmFramebufferExporter::new(self.memory.clone(), None),
            [Fourcc::Xrgb8888, Fourcc::Argb8888],
            self.kinds.clone(),
            self.device.cursor_size(),
            Some(self.memory.clone()),
        )?;
        (self.shows, self.mode, self.refused) = (Some(Shows { plug, pictures }), mode, Refused::default());
        self.last.is_unknown();
        Ok(())
    }

    /// Someone plugged a screen in or out. Returns whether ours is gone, or another one. In a text terminal it isn't ours to look at, and we
    /// do it when you come back.
    fn look_for_screen(&mut self) -> bool {
        if !self.device.is_active() {
            return false;
        }
        let now = self.shows.as_ref().map(|shows| shows.plug);
        let found = find_screen(&self.device, now.map(|plug| plug.connector));
        let Some(found) = self.trouble.hear("can't look which screens there are", found) else { return false };
        if found == now {
            return false;
        }
        // The old one lets go of the card before the new one takes it.
        self.shows = None;
        self.waiting.is_over();
        let Some(plug) = found else {
            oblio_say::say!("no screen is connected any more");
            return true;
        };
        let shows = self.show_on(plug);
        if self.trouble.hear("can't use the screen", shows).is_some() {
            oblio_say::say!("there's another screen: {} x {}", self.mode.size.w, self.mode.size.h);
        } else {
            self.waiting.before_trying_again(Instant::now());
        }
        true
    }

    /// It didn't want our picture, and not because it's busy.
    fn refuses(&mut self, error: SwapBuffersError) -> Result<(), SwapBuffersError> {
        // Without its screen it has every reason, and we may not have heard of that yet.
        if !self.look_for_screen() {
            match self.refused.another() {
                // Smithay doesn't ask the card about every place where the cursor can be.
                Next::DrawTheCursor => {
                    oblio_say::say!("the graphics card refused a picture, so from now on we draw the cursor: {error}");
                }
                Next::StartOver => {
                    oblio_say::say!("the graphics card refused a picture, so we start over: {error}");
                    self.look_whats_there();
                }
                Next::GiveUp => return Err(error),
            }
        }
        // Then everything is drawn again.
        self.waiting.before_trying_again(Instant::now());
        Ok(())
    }

    /// The picture is on the screen.
    fn shown(&mut self) {
        // It can still be the last one of a screen that's gone.
        let Some(Shows { pictures, .. }) = &mut self.shows else { return };
        self.waiting.is_over();
        self.trouble.hear("the graphics card lost a picture", pictures.frame_submitted());
    }

    /// Whatever was on its way, we don't wait for it any more. It may never get on the screen.
    fn start_over(&mut self) {
        self.last.is_unknown();
        self.shown();
        self.waiting.is_over();
        match &mut self.shows {
            Some(Shows { pictures, .. }) => pictures.reset_buffers(),
            // There is one, but we couldn't use it.
            None => _ = self.look_for_screen(),
        }
    }

    /// What we think is on the screen may not be true.
    fn look_whats_there(&mut self) {
        if let Some(Err(error)) = self.shows.as_mut().map(|shows| shows.pictures.reset_state()) {
            oblio_say::say!("can't look what's on the screen: {error}");
        }
    }

    /// We're back, and the one before us left the screen as it liked.
    fn come_back(&mut self) {
        if let Err(error) = self.device.activate(true) {
            oblio_say::say!("can't get the screen back: {error}");
        }
        // While we were away, nobody told us about that.
        if !self.look_for_screen() {
            self.look_whats_there();
            self.start_over();
        }
    }
}

impl Listener {
    pub(super) fn listen<T: 'static>(
        self,
        on: &LoopHandle<'static, T>,
        tell: fn(&mut T, News),
    ) -> Result<(), Box<dyn Error>> {
        let Self { session, input, devices, screen, plugged, card } = self;
        let mut all_input = input.context().clone();

        on.insert_source(input, move |event, _, told| {
            devices.hear(&event);
            tell(told, News::OnComputer(event));
        })
        .map_err(|failed| failed.error)?;

        let shown = card.clone();
        on.insert_source(screen, move |event, _, _| match event {
            DrmEvent::VBlank(_) => shown.borrow_mut().shown(),
            DrmEvent::Error(error) => oblio_say::say!("the graphics card has a problem: {error}"),
        })
        .map_err(|failed| failed.error)?;

        let looks = card.clone();
        on.insert_source(plugged, move |_, (), told| {
            if looks.borrow_mut().look_for_screen() {
                tell(told, News::DrawAgain);
            }
        })
        .map_err(|failed| failed.error)?;

        // You went to a terminal with Ctrl+Alt+F2, or came back.
        on.insert_source(session, move |event, _, told| match event {
            SessionEvent::PauseSession => {
                all_input.suspend();
                card.borrow_mut().device.pause();
                tell(told, News::KeyboardGone);
            }
            SessionEvent::ActivateSession => {
                if all_input.resume().is_err() {
                    oblio_say::say!("can't get the keyboard and the mouse back");
                }
                card.borrow_mut().come_back();
                tell(told, News::DrawAgain);
            }
        })
        .map_err(|failed| failed.error)?;
        Ok(())
    }
}
