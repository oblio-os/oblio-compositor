// How an app copies and pastes: with Ctrl+C, or by selecting something. Apps say both in the same way, each with its own messages.

use std::{
    fs::File,
    io::{Read, Write},
    os::fd::AsFd,
};

use rustix::pipe::{PipeFlags, pipe_with};
use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop, event_created_child,
    protocol::{
        wl_data_device::{self, WlDataDevice},
        wl_data_device_manager::WlDataDeviceManager,
        wl_data_offer::{self, WlDataOffer},
        wl_data_source::{self, WlDataSource},
        wl_seat::WlSeat,
    },
};
use wayland_protocols::wp::primary_selection::zv1::client::{
    zwp_primary_selection_device_manager_v1::ZwpPrimarySelectionDeviceManagerV1,
    zwp_primary_selection_device_v1::{self, ZwpPrimarySelectionDeviceV1},
    zwp_primary_selection_offer_v1::{self, ZwpPrimarySelectionOfferV1},
    zwp_primary_selection_source_v1::{self, ZwpPrimarySelectionSourceV1},
};

use super::app::{App, Ears};

const TEXT: &str = "text/plain;charset=utf-8";

#[derive(Default)]
pub struct Copies {
    pub copied: Way<WlDataDeviceManager, WlDataDevice, WlDataOffer>,
    pub selected: Way<ZwpPrimarySelectionDeviceManagerV1, ZwpPrimarySelectionDeviceV1, ZwpPrimarySelectionOfferV1>,
}

pub struct Way<Manager, Device, Offer> {
    pub manager: Option<Manager>,
    device: Option<Device>,
    /// What it could paste.
    offer: Option<Offer>,
}

impl<Manager, Device, Offer> Default for Way<Manager, Device, Offer> {
    fn default() -> Self {
        Self { manager: None, device: None, offer: None }
    }
}

impl Copies {
    pub fn meet(&mut self, seat: &WlSeat, handle: &QueueHandle<Ears>) {
        self.copied.device = self.copied.manager.as_ref().map(|manager| manager.get_data_device(seat, handle, ()));
        self.selected.device = self.selected.manager.as_ref().map(|manager| manager.get_device(seat, handle, ()));
    }
}

/// The text on its way to this app. It's there when the other app had its turn.
pub struct Pasted(File);

impl Pasted {
    /// Nothing when nobody sent it.
    pub fn text(mut self) -> String {
        let mut text = Vec::new();
        // The pipe doesn't wait: when nobody ends it, that's a problem of ours.
        self.0.read_to_end(&mut text).expect("nobody sent it");
        String::from_utf8(text).unwrap()
    }
}

macro_rules! way {
    ($way:ident, $copy:ident, $paste:ident, $manager:ty, $create:ident, $device:ty, $device_event:ident, $offer:ty, $offer_event:ident,
     $source:ty, $source_event:ident) => {
        impl App {
            /// From now on others can paste this. With the last click or key, as an app does.
            pub fn $copy(&mut self, text: &str) {
                let way = &self.ears.copies.$way;
                let source = way.manager.as_ref().unwrap().$create(&self.queue.handle(), text.to_owned());
                source.offer(TEXT.into());
                way.device.as_ref().unwrap().set_selection(Some(&source), self.ears.last);
            }

            /// Ask for what's there. Nothing when nobody offers this app anything.
            pub fn $paste(&mut self) -> Option<Pasted> {
                let offer = self.ears.copies.$way.offer.as_ref()?;
                let (from, to) = pipe_with(PipeFlags::CLOEXEC | PipeFlags::NONBLOCK).unwrap();
                offer.receive(TEXT.into(), to.as_fd());
                Some(Pasted(from.into()))
            }
        }

        delegate_noop!(Ears: $manager);

        impl Dispatch<$device, ()> for Ears {
            fn event(
                ears: &mut Self,
                _: &$device,
                event: $device_event::Event,
                (): &(),
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                if let $device_event::Event::Selection { id } = event {
                    ears.copies.$way.offer = id;
                }
            }

            event_created_child!(Ears, $device, [0 => ($offer, ())]);
        }

        impl Dispatch<$offer, ()> for Ears {
            fn event(
                _: &mut Self,
                _: &$offer,
                _: $offer_event::Event,
                (): &(),
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
            }
        }

        impl Dispatch<$source, String> for Ears {
            fn event(
                _: &mut Self,
                source: &$source,
                event: $source_event::Event,
                text: &String,
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                match event {
                    $source_event::Event::Send { fd, .. } => File::from(fd).write_all(text.as_bytes()).unwrap(),
                    $source_event::Event::Cancelled => source.destroy(),
                    _ => {}
                }
            }
        }
    };
}

way!(
    copied,
    copy,
    paste,
    WlDataDeviceManager,
    create_data_source,
    WlDataDevice,
    wl_data_device,
    WlDataOffer,
    wl_data_offer,
    WlDataSource,
    wl_data_source
);
way!(
    selected,
    select,
    paste_selected,
    ZwpPrimarySelectionDeviceManagerV1,
    create_source,
    ZwpPrimarySelectionDeviceV1,
    zwp_primary_selection_device_v1,
    ZwpPrimarySelectionOfferV1,
    zwp_primary_selection_offer_v1,
    ZwpPrimarySelectionSourceV1,
    zwp_primary_selection_source_v1
);
