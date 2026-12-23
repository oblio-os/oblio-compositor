use super::{Button, canvas::Canvas};
use smithay::backend::renderer::Color32F;

/// Draw a button's icon in a square that starts here. `maximised`: the button makes the window small again.
pub fn draw(canvas: &mut Canvas, button: Button, maximised: bool, at: (i32, i32), size: i32, color: Color32F) {
    let thick = thickness(size) as f32;
    // Lines run through the middle of their pixels, so they start half a line further.
    let (left, top) = (at.0 as f32 + thick / 2.0, at.1 as f32 + thick / 2.0);
    let end = size as f32 - thick;
    // For two windows behind each other: how far the back one sticks out.
    let out = (size as f32 * 0.22).round();

    let lines: &[[f32; 4]] = match button {
        Button::Minimise => &[[0.0, end, end, end]],
        Button::Close => &[[0.0, 0.0, end, end], [end, 0.0, 0.0, end]],
        Button::Maximise if maximised => &[
            [0.0, out, end - out, out],
            [end - out, out, end - out, end],
            [end - out, end, 0.0, end],
            [0.0, end, 0.0, out],
            [out, out, out, 0.0],
            [out, 0.0, end, 0.0],
            [end, 0.0, end, end - out],
            [end, end - out, end - out, end - out],
        ],
        Button::Maximise => &[[0.0, 0.0, end, 0.0], [end, 0.0, end, end], [end, end, 0.0, end], [0.0, end, 0.0, 0.0]],
    };
    for [from_x, from_y, to_x, to_y] in lines {
        canvas.line((left + from_x, top + from_y), (left + to_x, top + to_y), thick, color);
    }
}

pub fn thickness(size: i32) -> i32 {
    (size / 10).max(1)
}
