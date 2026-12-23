use smithay::{
    input::pointer::{
        AxisFrame, ButtonEvent, GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent,
        GesturePinchEndEvent, GesturePinchUpdateEvent, GestureSwipeBeginEvent, GestureSwipeEndEvent,
        GestureSwipeUpdateEvent, GrabStartData, MotionEvent, PointerGrab, PointerInnerHandle, RelativeMotionEvent,
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
};

use crate::app::Oblio;

/// A click on something of ours: an edge, a title bar, or anywhere with Alt. Until you let go of every button, the mouse is ours
/// and no app hears of it. Smithay sends everything the mouse does here meanwhile.
///
/// The pointer is locked in here, so `self.wayland.pointer` can't be used: that would wait forever.
pub(super) struct OurClick(pub GrabStartData<Oblio>);

type Pointer<'a> = PointerInnerHandle<'a, Oblio>;
type Under = Option<(WlSurface, Point<f64, Logical>)>;

impl PointerGrab<Oblio> for OurClick {
    fn motion(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, _under: Under, event: &MotionEvent) {
        pointer.motion(oblio, None, event);
        oblio.drag_along();
    }

    fn button(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, event: &ButtonEvent) {
        pointer.button(oblio, event);
        if pointer.current_pressed().is_empty() {
            pointer.unset_grab(self, oblio, event.serial, event.time, false);
        }
    }

    fn unset(&mut self, oblio: &mut Oblio) {
        oblio.mouse.held = None;
        oblio.changed = true;
    }

    fn start_data(&self) -> &GrabStartData<Oblio> {
        &self.0
    }

    // The rest means nothing to us, and goes on to nobody.
    fn relative_motion(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, _: Under, event: &RelativeMotionEvent) {
        pointer.relative_motion(oblio, None, event);
    }
    fn axis(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, scroll: AxisFrame) {
        pointer.axis(oblio, scroll);
    }
    fn frame(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>) {
        pointer.frame(oblio);
    }
    fn gesture_swipe_begin(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, event: &GestureSwipeBeginEvent) {
        pointer.gesture_swipe_begin(oblio, event);
    }
    fn gesture_swipe_update(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, event: &GestureSwipeUpdateEvent) {
        pointer.gesture_swipe_update(oblio, event);
    }
    fn gesture_swipe_end(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, event: &GestureSwipeEndEvent) {
        pointer.gesture_swipe_end(oblio, event);
    }
    fn gesture_pinch_begin(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, event: &GesturePinchBeginEvent) {
        pointer.gesture_pinch_begin(oblio, event);
    }
    fn gesture_pinch_update(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, event: &GesturePinchUpdateEvent) {
        pointer.gesture_pinch_update(oblio, event);
    }
    fn gesture_pinch_end(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, event: &GesturePinchEndEvent) {
        pointer.gesture_pinch_end(oblio, event);
    }
    fn gesture_hold_begin(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, event: &GestureHoldBeginEvent) {
        pointer.gesture_hold_begin(oblio, event);
    }
    fn gesture_hold_end(&mut self, oblio: &mut Oblio, pointer: &mut Pointer<'_>, event: &GestureHoldEndEvent) {
        pointer.gesture_hold_end(oblio, event);
    }
}
