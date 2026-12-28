// The computer itself: its screen, keyboard and mouse, without another desktop. One screen for now.

use std::{cell::RefCell, error::Error, fs, io, rc::Rc, time::Instant};

use oblio_say::Trouble;
use rustix::fs::OFlags;
use smithay::{
    backend::{
        SwapBuffersError,
        allocator::{
            Fourcc,
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
        },
        drm::{
            DrmDevice, DrmDeviceFd, DrmDeviceNotifier, DrmEvent,
            compositor::{DrmCompositor, FrameFlags, PrimaryPlaneElement, RenderFrameError},
            exporter::gbm::GbmFramebufferExporter,
        },
        egl::{EGLContext, EGLDisplay},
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

use super::{News, Terminals, Touchpads, waiting::Waiting};

pub struct Screen {
    renderer: GlesRenderer,
    mode: OutputMode,
    card: Rc<RefCell<Card>>,
}

/// The part of the graphics card that puts pictures on the screen. The listener has it too: it hears when one is there.
struct Card {
    device: DrmDevice,
    pictures: DrmCompositor<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, (), DrmDeviceFd>,
    /// We gave it a picture that you can't see yet.
    waiting: Waiting,
    trouble: Trouble,
    /// It can lay the cursor over the picture itself, so moving the mouse draws nothing. Until it refuses once.
    lays_cursor: bool,
}

pub struct Listener {
    session: LibSeatSessionNotifier,
    input: LibinputInputBackend,
    touchpads: Touchpads,
    screen: DrmDeviceNotifier,
    card: Rc<RefCell<Card>>,
}

/// The system lets one program at a time use the screen and the keyboard: the one you see. This is our turn.
pub struct Turn {
    session: LibSeatSession,
    news: LibSeatSessionNotifier,
    card: DrmDeviceFd,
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
        let plugged = UdevBackend::new(session.seat())?;
        let plugged = events.handle().insert_source(plugged, |_, (), ()| ()).map_err(|failed| failed.error)?;
        while !session.is_active() || first_screen(&card)?.is_none() {
            if session.is_active() && another_card_has_a_screen() {
                return Err("the screen is on another graphics card, and we can't use that one yet".into());
            }
            events.dispatch(None, &mut ())?;
        }
        events.handle().remove(plugged);
        events.handle().remove(listening);
        Ok(Self { session, news: news.into_source_inner(), card })
    }
}

pub(super) fn open(turn: Turn) -> Result<(Screen, Listener, Terminals, Touchpads), Box<dyn Error>> {
    let Turn { session, news, card: file } = turn;
    let seat = session.seat();
    let (mut device, screen) = DrmDevice::new(file.clone(), true)?;
    let memory = GbmDevice::new(file)?;

    // SAFETY: nobody else uses this display.
    let display = unsafe { EGLDisplay::new(memory.clone())? };
    // SAFETY: we only use it here, on one thread.
    let renderer = unsafe { GlesRenderer::new(EGLContext::new(&display)?)? };

    let (connector, crtc, mode) = first_screen(&device)?.ok_or("no screen is connected")?;
    let surface = device.create_surface(crtc, mode, &[connector])?;
    let exporter = GbmFramebufferExporter::new(memory.clone(), None);
    let allocator = GbmAllocator::new(memory.clone(), GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT);
    let formats = renderer.egl_context().dmabuf_render_formats().clone();
    let size = OutputMode::from(mode).size;
    let pictures = DrmCompositor::new(
        OutputModeSource::Static { size, scale: 1.0.into(), transform: Transform::Normal },
        surface,
        None,
        allocator,
        exporter,
        [Fourcc::Xrgb8888, Fourcc::Argb8888],
        formats,
        device.cursor_size(),
        Some(memory),
    )?;
    let card = Rc::new(RefCell::new(Card {
        device,
        pictures,
        waiting: Waiting::default(),
        trouble: Trouble::default(),
        lays_cursor: true,
    }));

    let mut input = Libinput::new_with_udev(LibinputSessionInterface::from(session.clone()));
    input.udev_assign_seat(&seat).map_err(|()| "can't use the keyboard and the mouse")?;

    let (input, touchpads) = (LibinputInputBackend::new(input), Touchpads::default());
    let listener = Listener { session: news, input, touchpads: touchpads.clone(), screen, card: card.clone() };
    Ok((Screen { renderer, mode: mode.into(), card }, listener, Terminals::of(session), touchpads))
}

/// The first screen that's connected, and what drives it. It gets its own size, as fast as it can go, but never with half
/// pictures (interlaced): some TVs have those, and they flicker.
fn first_screen(device: &impl Device) -> io::Result<Option<(connector::Handle, crtc::Handle, Mode)>> {
    let parts = device.resource_handles()?;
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
        if let Some(crtc) = crtcs.next() {
            return Ok(Some((*handle, crtc, *fastest)));
        }
    }
    Ok(None)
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
        self.mode.size
    }

    pub(super) fn refresh(&self) -> i32 {
        self.mode.refresh
    }

    pub(super) fn is_ready(&self) -> bool {
        let card = self.card.borrow();
        card.waiting.until().is_none() && card.device.is_active()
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
        // A cursor that's too big for that is drawn like everything else.
        let itself = if card.lays_cursor { FrameFlags::ALLOW_CURSOR_PLANE_SCANOUT } else { FrameFlags::empty() };
        let drawn = card.pictures.render_frame(&mut self.renderer, things, background, itself);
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
                card.pictures.queue_frame(())
            }
            Err(RenderFrameError::PrepareFrame(error)) => Err(error),
            Err(RenderFrameError::RenderFrame(error)) => return Err(error.into()),
        };
        match shown.map_err(SwapBuffersError::from) {
            Ok(()) => card.waiting.for_the_screen(Instant::now()),
            // Not now, but later. It's also what we hear when you just went to a terminal: the screen is taken away first, and we're told
            // right after.
            Err(SwapBuffersError::TemporaryFailure(_)) => card.waiting.before_trying_again(Instant::now()),
            // Smithay doesn't ask the card about every place where the cursor can be. So this can be the reason, and then we draw it.
            Err(error) if card.lays_cursor => {
                oblio_say::say!("the graphics card refused a picture, so from now on we draw the cursor: {error}");
                card.lays_cursor = false;
                card.waiting.before_trying_again(Instant::now());
            }
            Err(error) => return Err(error.into()),
        }
        Ok(true)
    }
}

impl Card {
    /// The picture is on the screen.
    fn shown(&mut self) {
        self.waiting.is_over();
        let shown = self.pictures.frame_submitted();
        self.trouble.hear("the graphics card lost a picture", shown);
    }

    /// Whatever was on its way, we don't wait for it any more.
    fn start_over(&mut self) {
        self.shown();
        self.pictures.reset_buffers();
    }

    /// We're back, and the one before us left the screen as it liked.
    fn come_back(&mut self) {
        if let Err(error) = self.device.activate(true) {
            oblio_say::say!("can't get the screen back: {error}");
        }
        if let Err(error) = self.pictures.reset_state() {
            oblio_say::say!("can't look what's on the screen: {error}");
        }
        self.start_over();
    }
}

impl Listener {
    pub(super) fn listen<T: 'static>(
        self,
        on: &LoopHandle<'static, T>,
        tell: fn(&mut T, News),
    ) -> Result<(), Box<dyn Error>> {
        let Self { session, input, touchpads, screen, card } = self;
        let mut devices = input.context().clone();

        on.insert_source(input, move |event, _, told| {
            touchpads.hear(&event);
            tell(told, News::OnComputer(event));
        })
        .map_err(|failed| failed.error)?;

        let shown = card.clone();
        on.insert_source(screen, move |event, _, _| match event {
            DrmEvent::VBlank(_) => shown.borrow_mut().shown(),
            DrmEvent::Error(error) => oblio_say::say!("the graphics card has a problem: {error}"),
        })
        .map_err(|failed| failed.error)?;

        // You went to a terminal with Ctrl+Alt+F2, or came back.
        on.insert_source(session, move |event, _, told| match event {
            SessionEvent::PauseSession => {
                devices.suspend();
                card.borrow_mut().device.pause();
                tell(told, News::KeyboardGone);
            }
            SessionEvent::ActivateSession => {
                if devices.resume().is_err() {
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
