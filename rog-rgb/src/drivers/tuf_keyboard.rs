//! Most of the ROG and TUF keyboards. They answer to every packet, which sets the pace of the writes.

use std::{io, time::Duration};

use log::debug;

use super::{Driver, Opened, Target, led_ids, put_id_rgb, report};
use crate::{
    color::Color,
    data::{ZoneLayout, keyboards as kb, regional},
    device::{DeviceKind, Layout},
    hid::Hid,
};

const CLAYMORE: u16 = 0x184D;
const TUF_K1: u16 = 0x1945;
const TUF_K5: u16 = 0x1899;

const LEDS_PER_PACKET: usize = 15;

struct TufKeyboard {
    hid: Box<dyn Hid>,
    ids: Vec<u8>,
}

/// Sends a packet and waits for its answer, which may not come.
fn send(hid: &dyn Hid, packet: &[u8; 65]) -> io::Result<()> {
    hid.drain();
    hid.write(packet)?;
    hid.read(&mut [0; 65], Duration::from_millis(20)).map(|_| ())
}

/// Region code of the keyboard, 0 if unknown.
fn region(target: &Target) -> u32 {
    if target.pid == CLAYMORE {
        return match target.release >> 12 {
            2 => 204,
            3 => 221,
            _ => 117,
        };
    }
    match target.hid.query(&report::<65>(&[0x00, 0x12, 0x12]), &|r| r.starts_with(&[0x12, 0x12])) {
        Ok(reply) => reply[4] as u32 * 100 + reply[5] as u32,
        Err(e) => {
            debug!("Couldn't read the layout of {}: {e}", target.name);
            0
        }
    }
}

fn claymore_layouts(hid: &dyn Hid) -> &'static [(u8, ZoneLayout)] {
    match hid.query(&report::<65>(&[0x00, 0x40, 0x60]), &|r| r.starts_with(&[0x40, 0x60])) {
        Ok(reply) if reply[5] == 1 && reply[4] == 0 => kb::CLAYMORE_NUMPAD_RIGHT,
        Ok(reply) if reply[5] == 1 && reply[4] == 1 => kb::CLAYMORE_NUMPAD_LEFT,
        _ => kb::CLAYMORE,
    }
}

fn layouts(target: &Target) -> &'static [(u8, ZoneLayout)] {
    match target.pid {
        0x1875 | 0x18CF | 0x18AF => kb::FLARE,
        0x18F8 | 0x1951 | 0x1B12 | 0x19F6 | 0x19F8 => kb::SCOPE,
        0x1AB3 | 0x1AB5 => kb::SCOPE_II,
        0x1B78 => kb::SCOPE_II_96_RX,
        0x1AAE => kb::SCOPE_II_96,
        0x19FE => kb::FLARE_II,
        0x19FC => kb::FLARE_II_ANIMATE,
        0x1A83 | 0x1A85 => kb::AZOTH,
        0x193C | 0x193E => kb::FALCHION,
        TUF_K1 | TUF_K5 => kb::TUF_K1,
        CLAYMORE => claymore_layouts(target.hid.as_ref()),
        _ => kb::TUF_K7,
    }
}

pub fn open(target: Target) -> io::Result<Opened> {
    let layout = regional(layouts(&target), region(&target));
    let mut ids = led_ids([layout]);
    if matches!(target.pid, TUF_K1 | TUF_K5) {
        // These ones are lit by zones, without ids
        ids.fill(0);
    }
    if target.pid == CLAYMORE {
        // Allow the remote control, and then the direct mode
        send(target.hid.as_ref(), &report(&[0x00, 0x41, 0x01]))?;
        send(target.hid.as_ref(), &report(&[0x00, 0x41, 0x03]))?;
    }
    Ok(Opened {
        name: target.name.into(),
        kind: DeviceKind::Keyboard,
        layout: Layout::from_zones([layout]),
        driver: Box::new(TufKeyboard { hid: target.hid, ids }),
    })
}

impl Driver for TufKeyboard {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        for (ids, colors) in self.ids.chunks(LEDS_PER_PACKET).zip(colors.chunks(LEDS_PER_PACKET)) {
            let mut packet = report(&[0x00, 0xC0, 0x81, ids.len() as u8, 0x00]);
            put_id_rgb(&mut packet[5..], ids.iter().copied().zip(colors.iter().copied()));
            send(self.hid.as_ref(), &packet)?;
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
    fn uses_the_layout_of_the_region() {
        let open_with = |hi: u8, lo: u8| {
            let hid = MockHid::new(move |_| Some(report::<64>(&[0x12, 0x12, 0, 0, hi, lo]).to_vec()));
            open(target(&hid, 0x194B)).unwrap().layout.leds
        };
        let iso = "Key: Enter (ISO)".to_string();
        assert!(open_with(2, 15).contains(&iso));
        assert!(!open_with(1, 17).contains(&iso));
    }

    #[test]
    fn splits_the_frame_in_packets() {
        let hid = MockHid::silent();
        let mut kb = open(target(&hid, 0x1B78)).unwrap();
        assert_eq!(kb.layout.leds.len(), 104);
        hid.take();
        kb.driver.set_colors(&colors(104)).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 7);
        let ids = led_ids([&kb::SCOPE_II_96_RX[0].1]);
        let mut last = vec![0x00, 0xC0, 0x81, 14, 0x00];
        colors(104).iter().zip(&ids).skip(90).for_each(|(c, id)| last.extend([*id, c.r, c.g, c.b]));
        assert_report(&sent[6], 65, &last);
    }

    #[test]
    fn claymore_follows_its_numpad() {
        let hid = MockHid::new(|r| {
            (r[..3] == [0x00, 0x40, 0x60]).then(|| report::<64>(&[0x40, 0x60, 0, 0, 0, 1]).to_vec())
        });
        let kb = open(target(&hid, CLAYMORE)).unwrap();
        assert_eq!(kb.layout.leds.len(), kb::CLAYMORE_NUMPAD_RIGHT[1].1.leds.len());
        let sent = hid.take();
        assert_report(&sent[1], 65, &[0x00, 0x41, 0x01]);
        assert_report(&sent[2], 65, &[0x00, 0x41, 0x03]);
    }
}
