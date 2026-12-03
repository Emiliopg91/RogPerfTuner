//! Cerberus Mech keyboard.

use std::io;

use super::{Driver, Opened, Target, led_ids, report};
use crate::{
    color::Color,
    data::keyboards::CERBERUS,
    device::{DeviceKind, Layout},
    hid::Hid,
};

const PROFILE: u8 = 1;
const CUSTOM_MODE: u8 = 7;
const MAX_BRIGHTNESS: u8 = 4;
/// Marks the end of a frame
const END: u8 = 255;

struct Cerberus {
    hid: Box<dyn Hid>,
    ids: Vec<u8>,
}

pub fn open(target: Target) -> io::Result<Opened> {
    let hid = target.hid;
    let send = |data: &[u8]| hid.set_feature(&report::<8>(data));
    send(&[0x07, 0x03, PROFILE])?;
    // Every key static instead of breathing
    for group in 0..4 {
        send(&[0x07, 0x0E, PROFILE, group])?;
    }
    send(&[0x07, 0x0A, PROFILE, CUSTOM_MODE, 1])?;
    send(&[0x07, 0x0B, PROFILE, CUSTOM_MODE])?;
    send(&[0x07, 0x0C, PROFILE, MAX_BRIGHTNESS])?;
    Ok(Opened {
        name: target.name.into(),
        kind: DeviceKind::Keyboard,
        layout: Layout::from_zones(CERBERUS),
        driver: Box::new(Cerberus { hid, ids: led_ids(CERBERUS) }),
    })
}

impl Driver for Cerberus {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        for (id, c) in self.ids.iter().zip(colors).chain([(&END, &Color::BLACK)]) {
            self.hid.set_feature(&report::<8>(&[0x07, 0x0D, PROFILE, *id, c.r, c.g, c.b]))?;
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

    #[test]
    fn frame() {
        let hid = MockHid::silent();
        let mut kb = open(target(&hid, 0x2047)).unwrap();
        hid.take();
        kb.driver.set_colors(&colors(105)).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 106);
        assert_report(&sent[0], 8, &[7, 0x0D, 1, 0x0B, 1, 101, 201]);
        assert_report(&sent[105], 8, &[7, 0x0D, 1, 255]);
    }
}
