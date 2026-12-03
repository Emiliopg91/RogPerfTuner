//! ROG Ally, with two LEDs around each stick.

use std::io;

use super::{Driver, Opened, Target, put_rgb, report};
use crate::{
    color::Color,
    device::{DeviceKind, Layout},
    hid::Hid,
};

const MAX_BRIGHTNESS: u8 = 3;

struct Ally(Box<dyn Hid>);

pub fn open(target: Target) -> io::Result<Opened> {
    let hid = target.hid;
    hid.set_feature(&report::<64>(&[0x5D, 0xB9]))?;
    hid.set_feature(&report::<64>(b"\x5DASUS Tech.Inc."))?;
    hid.set_feature(&report::<64>(&[0x5A, 0xBA, 0xC5, 0xC4, MAX_BRIGHTNESS]))?;
    let stick = |name: &str| (0..2).map(|i| format!("{name} LED {i}")).collect::<Vec<_>>();
    Ok(Opened {
        name: target.name.into(),
        kind: DeviceKind::Gamepad,
        layout: Layout::default()
            .linear("Left Stick", stick("Left Stick"))
            .linear("Right Stick", stick("Right Stick")),
        driver: Box::new(Ally(hid)),
    })
}

impl Driver for Ally {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        let mut packet = report::<64>(&[0x5A, 0xD1, 0x08, 0x0C]);
        put_rgb(&mut packet[4..], colors);
        self.0.set_feature(&packet)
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
        let mut ally = open(target(&hid, 0x1ABE)).unwrap();
        assert_report(&hid.take()[1], 64, &[0x5D, 0x41, 0x53, 0x55, 0x53, 0x20, 0x54, 0x65, 0x63, 0x68, 0x2E, 0x49, 0x6E, 0x63, 0x2E]);
        ally.driver.set_colors(&colors(4)).unwrap();
        let expected = [0x5A, 0xD1, 8, 12, 1, 101, 201, 2, 102, 202, 3, 103, 203, 4, 104, 204];
        assert_report(&hid.take()[0], 64, &expected);
    }
}
