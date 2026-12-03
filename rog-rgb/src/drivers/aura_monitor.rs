//! ROG monitors with Aura Sync, whose LEDs are set register by register.

use std::io;

use super::{Driver, Opened, Target, report};
use crate::{
    color::Color,
    device::{DeviceKind, Layout},
    hid::Hid,
};

const XG279Q: u16 = 0x1919;
const XG32VC: u16 = 0x1968;
const PG32UQ: u16 = 0x19B9;

struct AuraMonitor {
    hid: Box<dyn Hid>,
    pid: u16,
}

pub fn open(target: Target) -> io::Result<Opened> {
    Ok(Opened {
        name: target.name.into(),
        kind: DeviceKind::Monitor,
        layout: Layout::default().linear("Backlight", (1..=3).map(|i| format!("Backlight LED {i}"))),
        driver: Box::new(AuraMonitor { hid: target.hid, pid: target.pid }),
    })
}

impl AuraMonitor {
    fn set_register(&self, register: u8, value: u8) -> io::Result<()> {
        self.hid.set_feature(&report::<8>(&[0x03, 0x02, 0xA1, 0x80, register, value]))
    }
}

impl Driver for AuraMonitor {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        if matches!(self.pid, PG32UQ | XG32VC) {
            self.set_register(0x20, 0)?;
            self.set_register(0x30, 0)?;
        }
        let base = if self.pid == XG279Q { 0 } else { 16 };
        for (i, c) in colors.iter().enumerate() {
            // In this order: red, blue, green
            for (j, value) in [c.r, c.b, c.g].into_iter().enumerate() {
                self.set_register(base + (i * 3 + j) as u8, value)?;
            }
        }
        // Apply
        self.set_register(0xA0, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        drivers::testing::{assert_report, colors, target},
        hid::mock::MockHid,
    };

    #[test]
    fn frame() {
        let hid = MockHid::silent();
        open(target(&hid, 0x198C)).unwrap().driver.set_colors(&colors(3)).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 10);
        assert_report(&sent[4], 8, &[3, 2, 0xA1, 0x80, 20, 202]);
        assert_report(&sent[5], 8, &[3, 2, 0xA1, 0x80, 21, 102]);
        assert_report(&sent[9], 8, &[3, 2, 0xA1, 0x80, 0xA0, 1]);

        open(target(&hid, PG32UQ)).unwrap().driver.set_colors(&colors(3)).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 12);
        assert_report(&sent[1], 8, &[3, 2, 0xA1, 0x80, 0x30]);
    }
}
