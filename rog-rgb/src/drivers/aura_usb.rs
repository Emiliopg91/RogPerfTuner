//! Motherboards and AIO coolers.

use std::io;

use super::{Driver, Opened, Target, put_rgb, report};
use crate::{
    color::Color,
    device::{DeviceKind, Layout},
    hid::Hid,
};

const LEDS_PER_PACKET: usize = 20;

/// LEDs on the board itself and its RGB headers. The addressable headers aren't driven, as there is no way to know how
/// many LEDs are connected to them.
struct Motherboard(Box<dyn Hid>);

pub fn open_motherboard(target: Target) -> io::Result<Option<Opened>> {
    let reply = target.hid.query(&report::<65>(&[0xEC, 0xB0]), &|r| r.starts_with(&[0xEC, 0x30]))?;
    let config = &reply[4..64];
    let total = config[0x1B] as usize;
    let headers = if config[0x1D] as usize > total { 0 } else { config[0x1D] as usize };
    if total == 0 {
        return Ok(None);
    }
    target.hid.write(&report::<65>(&[0xEC, 0x52, 0x53, 0x00, 0x01]))?;
    // Direct mode
    target.hid.write(&report::<65>(&[0xEC, 0x35, 0x00, 0x00, 0x00, 0xFF]))?;
    let leds = (1..=total - headers)
        .map(|i| format!("Aura Mainboard, LED {i}"))
        .chain((1..=headers).map(|i| format!("Aura Mainboard, RGB Header {i}")));
    Ok(Some(Opened {
        name: format!("ASUS {}", target.board),
        kind: DeviceKind::Motherboard,
        layout: Layout::default().linear("Aura Mainboard", leds),
        driver: Box::new(Motherboard(target.hid)),
    }))
}

impl Driver for Motherboard {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        const CHANNEL: u8 = 0x04;
        const APPLY: u8 = 0x80;
        let packets = colors.len().div_ceil(LEDS_PER_PACKET);
        for (i, leds) in colors.chunks(LEDS_PER_PACKET).enumerate() {
            let channel = if i + 1 == packets { CHANNEL | APPLY } else { CHANNEL };
            let offset = (i * LEDS_PER_PACKET) as u8;
            let mut packet = report::<65>(&[0xEC, 0x40, channel, offset, leds.len() as u8]);
            put_rgb(&mut packet[5..], leds);
            self.0.write(&packet)?;
        }
        Ok(())
    }
}

struct Cooler {
    hid: Box<dyn Hid>,
    /// Beginning of the packets with the colors
    head: [u8; 4],
    /// What goes after the colors
    tail: &'static [u8],
}

fn open_cooler(target: Target, leds: usize, head: [u8; 4], tail: &'static [u8], init: &[u8]) -> io::Result<Opened> {
    target.hid.write(&report::<65>(init))?;
    let zone = format!("{} Zone 0", target.name);
    Ok(Opened {
        name: target.name.into(),
        kind: DeviceKind::Cooler,
        layout: Layout::default().linear(&zone, (0..leds).map(|i| format!("{zone} LED {i}"))),
        driver: Box::new(Cooler { hid: target.hid, head, tail }),
    })
}

pub fn open_strix_lc(target: Target) -> io::Result<Opened> {
    let init = [0xEC, 0x3B, 0x00, 0xFF];
    open_cooler(target, 4, [0xEC, 0x40, 0x00, 0xFF], &[0x77, 0x10, 0xF3], &init)
}

pub fn open_ryuo(target: Target) -> io::Result<Opened> {
    let init = [0xEC, 0x3B, 0x00, 0x22, 0xFF];
    open_cooler(target, 12, [0xEC, 0x40, 0x80, 0x00], &[], &init)
}

impl Driver for Cooler {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        let mut packet = report::<65>(&self.head);
        packet[4] = colors.len() as u8;
        put_rgb(&mut packet[5..], colors);
        let end = 5 + colors.len() * 3;
        packet[end..end + self.tail.len()].copy_from_slice(self.tail);
        self.hid.write(&packet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        drivers::testing::{assert_report, colors, target},
        hid::mock::MockHid,
    };

    fn motherboard(total: u8, headers: u8) -> (MockHid, Option<Opened>) {
        let hid = MockHid::new(move |r| {
            let mut reply = report::<65>(&[0xEC, 0x30]);
            reply[4 + 0x1B] = total;
            reply[4 + 0x1D] = headers;
            (r[1] == 0xB0).then(|| reply.to_vec())
        });
        let opened = open_motherboard(Target { board: "Z790".into(), ..target(&hid, 0x19AF) }).unwrap();
        hid.take();
        (hid, opened)
    }

    #[test]
    fn motherboard_frame() {
        let (hid, opened) = motherboard(22, 2);
        let mut board = opened.unwrap();
        assert_eq!(board.name, "ASUS Z790");
        assert_eq!(board.layout.leds[20], "Aura Mainboard, RGB Header 1");
        board.driver.set_colors(&colors(22)).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 2);
        assert_report(&sent[1], 65, &[0xEC, 0x40, 0x84, 20, 2, 21, 121, 221, 22, 122, 222]);
        assert!(motherboard(0, 0).1.is_none());
    }

    #[test]
    fn cooler_frames() {
        let hid = MockHid::silent();
        let mut lc = open_strix_lc(target(&hid, 0x879E)).unwrap();
        hid.take();
        lc.driver.set_colors(&[Color::RED; 4]).unwrap();
        let expected =
            [&[0xEC, 0x40, 0, 0xFF, 4][..], &[255, 0, 0].repeat(4), &[0x77, 0x10, 0xF3]].concat();
        assert_report(&hid.take()[0], 65, &expected);

        let mut ryuo = open_ryuo(target(&hid, 0x1887)).unwrap();
        hid.take();
        ryuo.driver.set_colors(&[Color::RED; 12]).unwrap();
        assert_report(&hid.take()[0], 65, &[&[0xEC, 0x40, 0x80, 0, 12][..], &[255, 0, 0].repeat(12)].concat());
    }
}
