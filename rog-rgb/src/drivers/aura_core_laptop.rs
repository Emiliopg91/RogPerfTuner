//! ROG laptops with per-key lighting.

use std::io;

use log::warn;

use super::{Driver, Opened, Target, led_ids, put_rgb, report};
use crate::{
    color::Color,
    data::{LaptopLayout, laptops::LAPTOPS},
    device::{DeviceKind, Layout},
    hid::Hid,
};

const REPORT_ID: u8 = 0x5D;
const ISO: u8 = 2;
const MAX_BRIGHTNESS: u8 = 3;

/// LEDs of the keyboard. The ones of the lid and the light bar go after them, in a packet of their own.
const KEYS: usize = 167;
const LEDS_PER_PACKET: usize = 16;
const DATA: usize = 9;
const EXTRA_LEDS: usize = (64 - DATA) / 3;

struct Laptop {
    hid: Box<dyn Hid>,
    /// Position in the frame of every LED
    ids: Vec<u8>,
}

pub fn is_known(board: &str) -> bool {
    LAPTOPS.iter().any(|l| l.board == board)
}

/// Layout of the board or, if it isn't known, the one of a laptop of the same size (the digit after the G).
fn layout_for(board: &str) -> &'static LaptopLayout {
    let similar = match board.get(..2) {
        Some("G6") => "G614JZ",
        Some("G7") => "G713RW",
        Some("G8") => "G814JV",
        _ => "G533ZM",
    };
    let find = |name: &str| LAPTOPS.iter().find(|l| l.board == name);
    find(board).or_else(|| find(similar)).unwrap_or(&LAPTOPS[0])
}

fn is_iso(hid: &dyn Hid) -> bool {
    hid.drain();
    let mut reply = report::<64>(&[REPORT_ID]);
    hid.set_feature(&report::<64>(&[REPORT_ID, 0x05, 0x20, 0x31, 0x00, 0x10])).is_ok()
        && hid.get_feature(&mut reply).is_ok()
        && reply[12] == ISO
}

pub fn open(target: Target) -> io::Result<Option<Opened>> {
    let hid = target.hid;
    if is_known(&target.board) {
        // Lights on in every power state of every zone
        hid.set_feature(&report::<64>(&[REPORT_ID, 0xBD, 0x01, 0x0F, 0x06, 0x03]))?;
    } else if target.pid == 0x19B6 {
        warn!("Unknown laptop {}, its lighting layout may not be right", target.board);
    } else {
        // Product id shared with laptops without per-key lighting
        return Ok(None);
    }
    let laptop = layout_for(&target.board);
    let zones = if is_iso(hid.as_ref()) { laptop.iso } else { laptop.ansi };
    hid.set_feature(&report::<64>(&[REPORT_ID, 0xBA, 0xC5, 0xC4, MAX_BRIGHTNESS]))?;
    // Direct mode
    hid.set_feature(&report::<64>(&[REPORT_ID, 0xBC]))?;
    Ok(Some(Opened {
        name: target.board,
        kind: DeviceKind::Laptop,
        layout: Layout::from_zones(zones),
        driver: Box::new(Laptop { hid, ids: led_ids(zones) }),
    }))
}

impl Driver for Laptop {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        let mut frame = [Color::BLACK; KEYS + EXTRA_LEDS];
        for (id, color) in self.ids.iter().zip(colors) {
            if let Some(led) = frame.get_mut(*id as usize) {
                *led = *color;
            }
        }
        let (keys, extra) = frame.split_at(KEYS);
        for (i, leds) in keys.chunks(LEDS_PER_PACKET).enumerate() {
            let offset = (i * LEDS_PER_PACKET) as u8;
            let mut packet = report::<64>(&[REPORT_ID, 0xBC, 0x00, 0x01, 0x01, 0x01, offset, leds.len() as u8]);
            put_rgb(&mut packet[DATA..], leds);
            self.hid.set_feature(&packet)?;
        }
        let mut packet = report::<64>(&[REPORT_ID, 0xBC, 0x00, 0x01, 0x04]);
        put_rgb(&mut packet[DATA..], extra);
        self.hid.set_feature(&packet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        drivers::testing::{assert_report, target},
        hid::mock::MockHid,
    };

    fn laptop(hid: &MockHid, board: &str, pid: u16) -> Option<Opened> {
        open(Target { board: board.into(), ..target(hid, pid) }).unwrap()
    }

    #[test]
    fn layout_depends_on_the_keyboard() {
        let iso = MockHid::new(|r| {
            let mut reply = report::<64>(&[REPORT_ID]);
            reply[12] = ISO;
            (r == [REPORT_ID]).then(|| reply.to_vec())
        });
        assert_eq!(laptop(&iso, "G614JZ", 0x19B6).unwrap().layout.leds.len(), 94);
        assert_eq!(laptop(&MockHid::silent(), "G614JZ", 0x19B6).unwrap().layout.leds.len(), 92);
    }

    #[test]
    fn unknown_boards() {
        assert_eq!(layout_for("G634JY").board, "G614JZ");
        assert_eq!(layout_for("ñ").board, "G533ZM");
        assert_eq!(laptop(&MockHid::silent(), "G634JY", 0x19B6).unwrap().name, "G634JY");
        assert!(laptop(&MockHid::silent(), "G533QM", 0x1866).is_none());
    }

    #[test]
    fn frame() {
        let hid = MockHid::silent();
        let mut dev = laptop(&hid, "G614JZ", 0x19B6).unwrap();
        hid.take();
        let mut colors = vec![Color::BLACK; dev.layout.leds.len()];
        let mut set = |name: &str, c| colors[dev.layout.leds.iter().position(|l| l == name).unwrap()] = c;
        set("Key: Media Volume -", Color::RED); // id 2
        set("Lightbar L1", Color::GREEN); // id 173
        dev.driver.set_colors(&colors).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 12);
        assert_report(&sent[0], 64, &[0x5D, 0xBC, 0, 1, 1, 1, 0, 16, 0, 0, 0, 0, 0, 0, 0, 255]);
        assert_report(&sent[10], 64, &[0x5D, 0xBC, 0, 1, 1, 1, 160, 7]);
        let mut extra = vec![0x5D, 0xBC, 0, 1, 4, 0, 0, 0, 0];
        extra.resize(9 + 6 * 3, 0);
        extra.extend([0, 255]);
        assert_report(&sent[11], 64, &extra);
    }
}
