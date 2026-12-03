//! Aura mice. The newest ones have a direct mode; the static effect is used on the rest.

use std::{io, time::Duration};

use super::{Driver, Opened, Target, put_rgb, report};
use crate::{
    color::Color,
    data::{MouseLayout, mice::MICE},
    device::{DeviceKind, Layout},
    hid::Hid,
};

const GLADIUS_II_ORIGIN_PNK_LTD: u16 = 0x18CD;
/// The dock of the Spatha X shares its product id with the mouse
const SPATHA_X_DOCK: u16 = 0xFFFF;

const LEDS_PER_PACKET: usize = 5;

struct Mouse {
    hid: Box<dyn Hid>,
    layout: &'static MouseLayout,
}

pub fn open(target: Target) -> io::Result<Option<Opened>> {
    let pid = target.pid;
    Ok(open_as(target, pid))
}

pub fn open_dock(target: Target) -> io::Result<Option<Opened>> {
    Ok(open_as(target, SPATHA_X_DOCK))
}

fn open_as(target: Target, pid: u16) -> Option<Opened> {
    let mouse = MICE.iter().find(|m| m.pid == pid)?;
    let layout = mouse
        .zones
        .iter()
        .fold(Layout::default(), |l, zone| l.linear(zone.name(), [format!("{} LED", zone.name())]));
    Some(Opened {
        name: target.name.into(),
        kind: DeviceKind::Mouse,
        layout,
        driver: Box::new(Mouse { hid: target.hid, layout: mouse }),
    })
}

impl Mouse {
    fn set_direct(&self, zones: &[Color]) -> io::Result<()> {
        let leds: Vec<Color> = self.layout.direct.iter().map(|zone| zones[*zone as usize]).collect();
        for (i, leds) in leds.chunks(LEDS_PER_PACKET).enumerate() {
            let offset = (i * LEDS_PER_PACKET) as u8;
            let mut packet = report::<65>(&[0x00, 0x51, 0x29, leds.len() as u8, 0x00, offset]);
            put_rgb(&mut packet[6..], leds);
            self.hid.write(&packet)?;
        }
        Ok(())
    }

    fn set_static(&self, zones: &[Color]) -> io::Result<()> {
        // Colors go after the mode (0, static) and the brightness
        let rgb_offset = if self.layout.pid == GLADIUS_II_ORIGIN_PNK_LTD { 8 } else { 7 };
        for (zone, color) in self.layout.zones.iter().zip(zones) {
            let mut packet = report::<65>(&[0x00, 0x51, 0x28, *zone as u8, 0x00, 0x00, self.layout.brightness]);
            put_rgb(&mut packet[rgb_offset..], &[*color]);
            self.hid.drain();
            self.hid.write(&packet)?;
            self.hid.read(&mut [0; 65], Duration::from_millis(10))?;
        }
        Ok(())
    }
}

impl Driver for Mouse {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        if self.layout.direct.is_empty() { self.set_static(colors) } else { self.set_direct(colors) }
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
    fn direct_mode_expands_the_zones() {
        let hid = MockHid::silent();
        let mut mouse = open(target(&hid, 0x1A18)).unwrap().unwrap();
        assert_eq!(mouse.layout.leds, ["Logo LED", "Scroll Wheel LED", "Underglow LED"]);
        mouse.driver.set_colors(&colors(3)).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 2);
        let under = [3, 103, 203];
        assert_report(&sent[0], 65, &[&[0x00, 0x51, 0x29, 5, 0x00, 0][..], &under.repeat(5)].concat());
        let tail = [&[0x00, 0x51, 0x29, 4, 0x00, 5][..], &under.repeat(2), &[1, 101, 201, 2, 102, 202]].concat();
        assert_report(&sent[1], 65, &tail);
    }

    #[test]
    fn static_mode_sends_a_packet_per_zone() {
        let hid = MockHid::silent();
        let mut mouse = open(target(&hid, 0x18E1)).unwrap().unwrap();
        mouse.driver.set_colors(&colors(3)).unwrap();
        let sent = hid.take();
        assert_eq!(sent.len(), 3);
        assert_report(&sent[2], 65, &[0x00, 0x51, 0x28, 2, 0x00, 0, 4, 3, 103, 203]);

        // Without logo, and with the colors a byte later
        let mut mouse = open(target(&hid, GLADIUS_II_ORIGIN_PNK_LTD)).unwrap().unwrap();
        mouse.driver.set_colors(&colors(2)).unwrap();
        assert_report(&hid.take()[0], 65, &[0x00, 0x51, 0x28, 1, 0x00, 0, 4, 0, 1, 101, 201]);

        let mut dock = open_dock(target(&hid, 0x1979)).unwrap().unwrap();
        dock.driver.set_colors(&colors(1)).unwrap();
        assert_report(&hid.take()[0], 65, &[0x00, 0x51, 0x28, 4, 0x00, 0, 100, 1, 101, 201]);
    }

    #[test]
    fn every_mouse_of_the_catalog_has_a_layout() {
        use crate::catalog::{CATALOG, Family};
        for s in CATALOG.iter().filter(|s| s.family == Family::Mouse) {
            assert!(MICE.iter().any(|m| m.pid == s.pid), "{}", s.name);
        }
    }
}
