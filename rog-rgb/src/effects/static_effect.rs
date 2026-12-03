//! Solid color on every LED.

use crate::{device::Device, effects::EffectCtx};

pub fn run(ctx: &EffectCtx, devices: &[Device]) {
    for dev in devices {
        ctx.set_colors(dev, &vec![ctx.color(); dev.leds.len()]);
    }
    while ctx.running() {
        ctx.sleep(1.0);
    }
}
