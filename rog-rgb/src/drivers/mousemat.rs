//! ROG Balteus mousemats.

use std::io;

use super::{Driver, Opened, Target, put_id_rgb, report};
use crate::{
    color::Color,
    device::{DeviceKind, Layout},
    hid::Hid,
};

const LEDS: usize = 15;

struct Mousemat(Box<dyn Hid>);

pub fn open(target: Target) -> io::Result<Opened> {
    Ok(Opened {
        name: target.name.into(),
        kind: DeviceKind::Mousemat,
        layout: Layout::default().linear("Mousemat", (0..LEDS).map(|i| format!("Mousemat LED {i}"))),
        driver: Box::new(Mousemat(target.hid)),
    })
}

impl Driver for Mousemat {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        let mut packet = report::<65>(&[0xEE, 0xC0, 0x81]);
        put_id_rgb(&mut packet[5..], colors.iter().map(|c| (0, *c)));
        self.0.write(&packet)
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
        open(target(&hid, 0x1890)).unwrap().driver.set_colors(&colors(LEDS)).unwrap();
        let mut expected = vec![0xEE, 0xC0, 0x81, 0, 0];
        colors(LEDS).iter().for_each(|c| expected.extend([0, c.r, c.g, c.b]));
        assert_report(&hid.take()[0], 65, &expected);
    }
}
