//! ROG Strix Scope TKL keyboards.

use std::{io, time::Duration};

use super::{Driver, Opened, Target, led_ids, put_id_rgb};
use crate::{
    color::Color,
    data::keyboards::SCOPE_TKL,
    device::{DeviceKind, Layout},
    hid::Hid,
};

const LEDS_PER_PACKET: usize = 15;

struct TklKeyboard {
    hid: Box<dyn Hid>,
    ids: Vec<u8>,
}

pub fn open(target: Target) -> io::Result<Opened> {
    Ok(Opened {
        name: target.name.into(),
        kind: DeviceKind::Keyboard,
        layout: Layout::from_zones(SCOPE_TKL),
        driver: Box::new(TklKeyboard { hid: target.hid, ids: led_ids(SCOPE_TKL) }),
    })
}

impl Driver for TklKeyboard {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        self.hid.drain();
        let packets = self.ids.len().div_ceil(LEDS_PER_PACKET);
        for (i, (ids, colors)) in self.ids.chunks(LEDS_PER_PACKET).zip(colors.chunks(LEDS_PER_PACKET)).enumerate() {
            // The slots without LED of the last packet are filled with 0xFF
            let mut packet = [0xFF; 65];
            packet[..5].copy_from_slice(&[0x00, 0xC0, 0x81, ((packets - i) * LEDS_PER_PACKET) as u8, 0x00]);
            put_id_rgb(&mut packet[5..], ids.iter().copied().zip(colors.iter().copied()));
            self.hid.write(&packet)?;
        }
        // The keyboard applies the frame when its answer is read
        self.hid.read(&mut [0; 65], Duration::from_millis(20)).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        drivers::testing::{colors, target},
        hid::mock::{MockHid, Sent},
    };

    #[test]
    fn numbers_and_fills_the_packets() {
        let hid = MockHid::silent();
        let mut kb = open(target(&hid, 0x190C)).unwrap();
        kb.driver.set_colors(&colors(114)).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 8);
        let (Sent::Output(first), Sent::Output(last)) = (&sent[0], &sent[7]) else { panic!() };
        assert_eq!(first[..9], [0x00, 0xC0, 0x81, 120, 0x00, 0x00, 1, 101, 201]);
        assert_eq!(last[3], 15);
        // 114 = 7 * 15 + 9
        assert!(last[5 + 9 * 4..].iter().all(|b| *b == 0xFF));
        assert_ne!(last[5 + 8 * 4 + 1], 0xFF);
    }
}
