// The computer itself: its screen, keyboard and mouse, without another desktop. One screen for now.

use std::{cell::RefCell, error::Error, io::ErrorKind, rc::Rc};

use rustix::fs::OFlags;
use smithay::{
    backend::{
        allocator::{
            Fourcc,
            dmabuf::Dmabuf,
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
        },
        drm::{
            DrmDevice, DrmDeviceFd, DrmDeviceNotifier, DrmError, DrmEvent, GbmBufferedSurface,
            GbmBufferedSurfaceError as GbmError,
        },
        egl::{EGLContext, EGLDisplay},
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        renderer::{
            Bind,
            gles::{GlesRenderer, GlesTarget},
            sync::SyncPoint,
        },
        session::{
            Event as SessionEvent, Session,
            libseat::{LibSeatSession, LibSeatSessionNotifier},
        },
        udev,
    },
    output::Mode as OutputMode,
    reexports::{
        calloop::{Dispatcher, EventLoop, LoopHandle},
        drm::control::{Device, Mode, ModeTypeFlags, connector, crtc},
        input::Libinput,
    },
    utils::{DeviceFd, Physical, Size},
};

use super::{News, Terminals};

pub struct Screen {
    renderer: GlesRenderer,
    mode: OutputMode,
    /// What we're drawing on now.
    canvas: Option<Dmabuf>,
    card: Rc<RefCell<Card>>,
}

/// The part of the graphics card that puts pictures on the screen. The listener has it too: it hears when one is there.
struct Card {
    device: DrmDevice,
    pictures: GbmBufferedSurface<GbmAllocator<DrmDeviceFd>, ()>,
    /// We gave it a picture that you can't see yet. It takes one at a time.
    busy: bool,
}

pub struct Listener {
    session: LibSeatSessionNotifier,
    input: LibinputInputBackend,
    screen: DrmDeviceNotifier,
    card: Rc<RefCell<Card>>,
}

/// The system lets one program at a time use the screen and the keyboard: the one you see. This is our turn.
pub struct Turn {
    session: LibSeatSession,
    news: LibSeatSessionNotifier,
}

impl Turn {
    /// We can be started while you're in a text terminal, for a new version of us. Then it's our turn when you're back.
    pub(super) fn wait() -> Result<Self, Box<dyn Error>> {
        let (session, news) = LibSeatSession::new()?;
        let news = Dispatcher::new(news, |_, (), ()| ());
        let mut events: EventLoop<()> = EventLoop::try_new()?;
        let listening = events.handle().register_dispatcher(news.clone())?;
        while !session.is_active() {
            events.dispatch(None, &mut ())?;
        }
        events.handle().remove(listening);
        Ok(Self { session, news: news.into_source_inner() })
    }
}

pub(super) fn open(turn: Turn) -> Result<(Screen, Listener, Terminals), Box<dyn Error>> {
    let Turn { mut session, news } = turn;
    let seat = session.seat();

    let path = udev::primary_gpu(&seat)?.ok_or("there's no graphics card")?;
    let file = session.open(&path, OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK)?;
    let file = DrmDeviceFd::new(DeviceFd::from(file));
    let (mut device, screen) = DrmDevice::new(file.clone(), true)?;
    let memory = GbmDevice::new(file)?;

    // SAFETY: nobody else uses this display.
    let display = unsafe { EGLDisplay::new(memory.clone())? };
    // SAFETY: we only use it here, on one thread.
    let renderer = unsafe { GlesRenderer::new(EGLContext::new(&display)?)? };

    let (connector, crtc, mode) = first_screen(&device)?;
    let surface = device.create_surface(crtc, mode, &[connector])?;
    let allocator = GbmAllocator::new(memory, GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT);
    let formats = renderer.egl_context().dmabuf_render_formats().clone();
    let pictures = GbmBufferedSurface::new(surface, allocator, &[Fourcc::Xrgb8888, Fourcc::Argb8888], formats)?;
    let card = Rc::new(RefCell::new(Card { device, pictures, busy: false }));

    let mut input = Libinput::new_with_udev(LibinputSessionInterface::from(session.clone()));
    input.udev_assign_seat(&seat).map_err(|()| "can't use the keyboard and the mouse")?;

    let listener = Listener { session: news, input: LibinputInputBackend::new(input), screen, card: card.clone() };
    Ok((Screen { renderer, mode: mode.into(), canvas: None, card }, listener, Terminals::of(session)))
}

/// The first screen that's connected, and what drives it. It gets its own size, as fast as it can go.
fn first_screen(device: &DrmDevice) -> Result<(connector::Handle, crtc::Handle, Mode), Box<dyn Error>> {
    let parts = device.resource_handles()?;
    for handle in parts.connectors() {
        let connector = device.get_connector(*handle, true)?;
        let modes = connector.modes();
        let own = modes.iter().find(|mode| mode.mode_type().contains(ModeTypeFlags::PREFERRED)).or(modes.first());
        let (connector::State::Connected, Some(own)) = (connector.state(), own) else { continue };
        let same_size = modes.iter().filter(|mode| mode.size() == own.size());
        let fastest = same_size.max_by_key(|mode| OutputMode::from(**mode).refresh).unwrap_or(own);

        let encoders = connector.encoders().iter().filter_map(|encoder| device.get_encoder(*encoder).ok());
        let mut crtcs = encoders.flat_map(|encoder| parts.filter_crtcs(encoder.possible_crtcs()));
        if let Some(crtc) = crtcs.next() {
            return Ok((*handle, crtc, *fastest));
        }
    }
    Err("no screen is connected".into())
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
        !card.busy && card.device.is_active()
    }

    pub(super) fn renderer(&mut self) -> &mut GlesRenderer {
        &mut self.renderer
    }

    pub(super) fn canvas(&mut self) -> Result<(&mut GlesRenderer, GlesTarget<'_>), Box<dyn Error>> {
        let (next, _) = self.card.borrow_mut().pictures.next_buffer()?;
        let target = self.renderer.bind(self.canvas.insert(next))?;
        Ok((&mut self.renderer, target))
    }

    pub(super) fn show(&mut self, done: SyncPoint) -> Result<(), Box<dyn Error>> {
        let mut card = self.card.borrow_mut();
        let shown = card.pictures.queue_buffer(Some(done), None, ());
        card.busy = true;
        match shown {
            // You just went to a terminal. The screen is taken away first, and we hear of it right after. Then we wait until
            // you're back.
            Err(GbmError::DrmError(DrmError::Access(error))) if error.source.kind() == ErrorKind::PermissionDenied => {
                Ok(())
            }
            shown => Ok(shown?),
        }
    }
}

impl Card {
    /// The picture is on the screen.
    fn shown(&mut self) {
        self.busy = false;
        if let Err(error) = self.pictures.frame_submitted() {
            eprintln!("the graphics card lost a picture: {error}");
        }
    }

    /// We're back, and the one before us left the screen as it liked: start over.
    fn come_back(&mut self) {
        if let Err(error) = self.device.activate(true) {
            eprintln!("can't get the screen back: {error}");
        }
        self.shown();
        self.pictures.reset_buffers();
    }
}

impl Listener {
    pub(super) fn listen<T: 'static>(
        self,
        on: &LoopHandle<'static, T>,
        tell: fn(&mut T, News),
    ) -> Result<(), Box<dyn Error>> {
        let Self { session, input, screen, card } = self;
        let mut devices = input.context().clone();

        on.insert_source(input, move |event, _, told| tell(told, News::OnComputer(event)))
            .map_err(|failed| failed.error)?;

        let shown = card.clone();
        on.insert_source(screen, move |event, _, _| match event {
            DrmEvent::VBlank(_) => shown.borrow_mut().shown(),
            DrmEvent::Error(error) => eprintln!("the graphics card has a problem: {error}"),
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
                    eprintln!("can't get the keyboard and the mouse back");
                }
                card.borrow_mut().come_back();
                tell(told, News::DrawAgain);
            }
        })
        .map_err(|failed| failed.error)?;
        Ok(())
    }
}
