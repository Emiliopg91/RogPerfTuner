//! ROG Throne headset stands.

use std::io;

use super::{Driver, Opened, Target, put_id_rgb, report};
use crate::{
    color::Color,
    device::{DeviceKind, Layout},
    hid::Hid,
};

const LEDS_PER_PACKET: usize = 15;

struct HeadsetStand(Box<dyn Hid>);

pub fn open(target: Target) -> io::Result<Opened> {
    Ok(Opened {
        name: target.name.into(),
        kind: DeviceKind::HeadsetStand,
        layout: Layout::default()
            .linear("Underglow", (0..17).map(|i| format!("Underglow LED {i}")))
            .linear("Logo", ["Logo LED".into()]),
        driver: Box::new(HeadsetStand(target.hid)),
    })
}

impl Driver for HeadsetStand {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        for (i, colors) in colors.chunks(LEDS_PER_PACKET).enumerate() {
            let mut packet = report::<65>(&[0x00, 0xC0, 0x81, i as u8]);
            put_id_rgb(&mut packet[5..], colors.iter().map(|c| (0, *c)));
            self.0.write(&packet)?;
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
        open(target(&hid, 0x18D9)).unwrap().driver.set_colors(&colors(18)).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 2);
        assert_report(&sent[1], 65, &[0, 0xC0, 0x81, 1, 0, 0, 16, 116, 216, 0, 17, 117, 217, 0, 18, 118, 218]);
    }
}
