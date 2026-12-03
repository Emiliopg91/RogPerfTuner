//! Laptops with a keyboard of 4 zones, and the LED strip of the ROG Strix GA15DH.

use std::io;

use super::{Driver, Opened, Target, aura_core_laptop, put_rgb, report};
use crate::{
    color::Color,
    device::{DeviceKind, Layout},
    hid::Hid,
};

const KEYBOARD: u8 = 0x5D;
const STRIP: u8 = 0x5E;

const STRIP_LEDS: usize = 20;
const LEDS_PER_PACKET: usize = 16;

pub fn open(target: Target) -> io::Result<Option<Opened>> {
    // Some product ids are shared with the laptops with per-key lighting
    if aura_core_laptop::is_known(&target.board) {
        return Ok(None);
    }
    let supports = |id: u8| matches!(target.hid.get_feature(&mut report::<64>(&[id])), Ok(n) if n > 0);
    if supports(KEYBOARD) {
        Ok(Some(Opened {
            name: "ASUS Aura Keyboard".into(),
            kind: DeviceKind::Keyboard,
            layout: Layout::default().linear("Keyboard", (1..=4).map(|i| format!("Keyboard {i}"))),
            driver: Box::new(ZonesKeyboard(target.hid)),
        }))
    } else if supports(STRIP) {
        open_strip(target).map(Some)
    } else {
        Ok(None)
    }
}

/// It doesn't have a direct mode, so the static effect is used.
struct ZonesKeyboard(Box<dyn Hid>);

impl Driver for ZonesKeyboard {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        for (i, c) in colors.iter().enumerate() {
            self.0.set_feature(&report::<17>(&[KEYBOARD, 0xB3, i as u8 + 1, 0x00, c.r, c.g, c.b, 0xFF]))?;
            // Set and apply
            self.0.set_feature(&report::<17>(&[KEYBOARD, 0xB5]))?;
            self.0.set_feature(&report::<17>(&[KEYBOARD, 0xB4]))?;
        }
        Ok(())
    }
}

struct Strip(Box<dyn Hid>);

fn open_strip(target: Target) -> io::Result<Opened> {
    let hid = target.hid;
    // Handshake, whose answers have to be read
    hid.set_feature(&report::<64>(b"\x5EASUS Tech.Inc."))?;
    let _ = hid.get_feature(&mut report::<64>(&[STRIP]));
    hid.set_feature(&report::<64>(&[STRIP, 0x05, 0x20, 0x31, 0x00, 0x10]))?;
    let _ = hid.get_feature(&mut report::<64>(&[STRIP]));
    // Direct mode
    hid.set_feature(&report::<64>(&[STRIP, 0xBC, 0xD0]))?;
    let mut driver = Strip(hid);
    driver.set_colors(&[Color::BLACK; STRIP_LEDS])?;
    Ok(Opened {
        name: "ASUS Aura GA15DH".into(),
        kind: DeviceKind::LedStrip,
        layout: Layout::default().linear("GA15DH", (1..=STRIP_LEDS).map(|i| format!("GA15DH {i}"))),
        driver: Box::new(driver),
    })
}

impl Driver for Strip {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        for (i, leds) in colors.chunks(LEDS_PER_PACKET).enumerate() {
            let mut packet = report::<64>(&[STRIP, 0xBC, 0xD0, 0x01, 0x02, 0x00, i as u8, leds.len() as u8]);
            put_rgb(&mut packet[9..], leds);
            self.0.set_feature(&packet)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        drivers::testing::{assert_report, colors, target},
        hid::mock::MockHid,
    };

    fn supporting(id: u8) -> MockHid {
        MockHid::new(move |r| (r[0] == id).then(|| vec![id]))
    }

    #[test]
    fn zones_keyboard_frame() {
        let hid = supporting(KEYBOARD);
        let mut kb = open(target(&hid, 0x1854)).unwrap().unwrap();
        kb.driver.set_colors(&colors(4)).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 12);
        assert_report(&sent[9], 17, &[0x5D, 0xB3, 4, 0, 4, 104, 204, 0xFF]);
        assert_report(&sent[10], 17, &[0x5D, 0xB5]);
        assert_report(&sent[11], 17, &[0x5D, 0xB4]);
    }

    #[test]
    fn strip_frame() {
        let hid = supporting(STRIP);
        let mut strip = open(target(&hid, 0x1869)).unwrap().unwrap();
        hid.take();
        strip.driver.set_colors(&colors(20)).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 2);
        let expected =
            [0x5E, 0xBC, 0xD0, 1, 2, 0, 1, 4, 0, 17, 117, 217, 18, 118, 218, 19, 119, 219, 20, 120, 220];
        assert_report(&sent[1], 64, &expected);
    }

    #[test]
    fn other_interfaces_are_ignored() {
        assert!(open(target(&MockHid::silent(), 0x1854)).unwrap().is_none());
        let per_key = Target { board: "G713RW".into(), ..target(&supporting(KEYBOARD), 0x1866) };
        assert!(open(per_key).unwrap().is_none());
    }
}
