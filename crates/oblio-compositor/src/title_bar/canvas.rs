use smithay::backend::renderer::Color32F;

/// A picture we draw ourselves, pixel by pixel.
pub struct Canvas {
    pub width: i32,
    pub height: i32,
    /// Red, green, blue and how solid it is, for each pixel.
    pub pixels: Vec<u8>,
}

impl Canvas {
    pub fn filled(width: i32, height: i32, color: Color32F) -> Self {
        let pixel = color.components().map(|part| (part * 255.0).round() as u8);
        Self { width, height, pixels: pixel.repeat((width * height) as usize) }
    }

    /// Put some colour on a pixel. `cover` is how much of the pixel it takes, from 0 to 1.
    pub fn mix(&mut self, x: i32, y: i32, color: Color32F, cover: f32) {
        if !(0..self.width).contains(&x) || !(0..self.height).contains(&y) {
            return;
        }
        let at = ((y * self.width + x) * 4) as usize;
        let cover = cover * color.a();
        for (old, new) in self.pixels[at..at + 3].iter_mut().zip(color.components()) {
            *old = (f32::from(*old) * (1.0 - cover) + new * 255.0 * cover).round() as u8;
        }
    }

    /// A line with round ends and smooth edges. From a point to itself, it's a circle.
    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), thick: f32, color: Color32F) {
        let reach = thick / 2.0 + 1.0;
        let (left, right) = (from.0.min(to.0) - reach, from.0.max(to.0) + reach);
        let (top, bottom) = (from.1.min(to.1) - reach, from.1.max(to.1) + reach);
        let along = (to.0 - from.0, to.1 - from.1);
        let length = along.0 * along.0 + along.1 * along.1;

        for y in top.floor() as i32..=bottom.ceil() as i32 {
            for x in left.floor() as i32..=right.ceil() as i32 {
                // How far the middle of this pixel is from the nearest point of the line.
                let point = (x as f32 + 0.5 - from.0, y as f32 + 0.5 - from.1);
                let part = if length == 0.0 { 0.0 } else { (point.0 * along.0 + point.1 * along.1) / length };
                let part = part.clamp(0.0, 1.0);
                let away = (point.0 - part * along.0).hypot(point.1 - part * along.1);
                let cover = (thick / 2.0 + 0.5 - away).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.mix(x, y, color, cover);
                }
            }
        }
    }
}
