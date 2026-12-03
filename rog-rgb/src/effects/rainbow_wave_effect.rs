//! Rainbow moving across the zones.

use crate::{color::Color, device::Device, effects::EffectCtx};

pub fn run(ctx: &EffectCtx, devices: &[Device]) {
    let longest = devices
        .iter()
        .flat_map(|d| d.zones.iter())
        .map(|z| if z.is_matrix() { z.cols } else { z.leds_count })
        .max()
        .unwrap_or(1)
        .max(1);
    let size = 3 * longest;
    let inc = (360.0 / size as f64) as i32;
    let mut rainbow: Vec<i32> = (0..size).map(|idx| (size - idx) as i32 * inc).collect();

    while ctx.running() {
        for dev in devices.iter().filter(|d| d.enabled()) {
            let mut colors = vec![Color::BLACK; dev.leds.len()];
            let mut offset = 0usize;
            for zone in &dev.zones {
                if zone.is_matrix() {
                    for r in 0..zone.rows {
                        for c in 0..zone.cols {
                            if let Some(v) = zone.led_at(r, c) {
                                let idx = ((size as f64 * (c as f64 / zone.cols as f64)).round() as usize).min(size - 1);
                                colors[offset + v] = Color::from_hsv(rainbow[idx] as f64, 1.0, 1.0);
                            }
                        }
                    }
                } else {
                    for l in 0..zone.leds_count {
                        let idx = ((size as f64 * (l as f64 / zone.leds_count as f64)).floor() as usize).min(size - 1);
                        colors[offset + l] = Color::from_hsv(rainbow[idx] as f64, 1.0, 1.0);
                    }
                }
                offset += zone.leds_count;
            }
            ctx.set_colors(dev, &colors);
        }
        ctx.sleep(4.0 / size as f64);
        rainbow.insert(0, (rainbow[0] + inc) % 360);
        rainbow.pop();
    }
}
