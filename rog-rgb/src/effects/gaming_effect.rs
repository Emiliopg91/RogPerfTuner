//! Dark background with WASD, numbers, volume and ROG keys highlighted.

use crate::{color::Color, device::{Device, DeviceKind}, effects::EffectCtx};

/// Color of the highlighted keys
fn highlight(led: &str) -> Option<Color> {
    match led.strip_prefix("Key: ")? {
        "1" | "2" | "3" | "4" => Some(Color::new(0xFF, 0xFF, 0x00)),
        "W" | "A" | "S" | "D" => Some(Color::new(0xFF, 0x00, 0x00)),
        "Media Volume -" | "Media Volume +" | "Media Mute" => Some(Color::new(0x00, 0xFF, 0xFF)),
        "Fan" | "ROG" => Some(Color::new(0xFF, 0x40, 0x00)),
        _ => None,
    }
}

pub fn run(ctx: &EffectCtx, devices: &[Device]) {
    let main = Color::new(0x00, 0x00, 0x40);
    for dev in devices {
        let mut colors = vec![main; dev.leds.len()];
        if matches!(dev.kind, DeviceKind::Keyboard | DeviceKind::Laptop) {
            for (color, led) in colors.iter_mut().zip(&dev.leds) {
                *color = highlight(led).unwrap_or(main);
            }
        }
        ctx.set_colors(dev, &colors);
    }
    while ctx.running() {
        ctx.sleep(1.0);
    }
}
