//! Newest ROG monitors, with a protocol similar to the one of the motherboards.

use std::io;

use super::{Driver, Opened, Target, put_rgb, report};
use crate::{
    color::Color,
    device::{DeviceKind, Layout},
    hid::Hid,
};

/// The ones that fit in a packet
const MAX_LEDS: usize = 20;

struct RogMonitor(Box<dyn Hid>);

pub fn open(target: Target) -> io::Result<Option<Opened>> {
    let config = target.hid.query(&report::<65>(&[0xEC, 0xB0]), &|r| r[0] == 0xEC)?;
    let leds = (config[32] as usize).min(MAX_LEDS);
    if leds == 0 {
        return Ok(None);
    }
    // Direct mode
    target.hid.write(&report::<65>(&[0xEC, 0x35, 0, 0, 0, 0xFF, 0, 0, 1]))?;
    Ok(Some(Opened {
        name: target.name.into(),
        kind: DeviceKind::Monitor,
        layout: Layout::default().linear("Monitor", (0..leds).map(|i| format!("LED {i}"))),
        driver: Box::new(RogMonitor(target.hid)),
    }))
}

impl Driver for RogMonitor {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        let mut packet = report::<65>(&[0xEC, 0x40, 0x84, 0x00, colors.len() as u8]);
        put_rgb(&mut packet[5..], colors);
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
    fn asks_for_the_number_of_leds() {
        let with_leds = |n: u8| {
            MockHid::new(move |r| {
                let mut reply = report::<65>(&[0xEC, 0x30]);
                reply[32] = n;
                (r[1] == 0xB0).then(|| reply.to_vec())
            })
        };
        let hid = with_leds(2);
        let mut monitor = open(target(&hid, 0x1BA3)).unwrap().unwrap();
        monitor.driver.set_colors(&colors(2)).unwrap();
        let sent = hid.take();
        assert_report(&sent[1], 65, &[0xEC, 0x35, 0, 0, 0, 0xFF, 0, 0, 1]);
        assert_report(&sent[2], 65, &[0xEC, 0x40, 0x84, 0, 2, 1, 101, 201, 2, 102, 202]);

        assert!(open(target(&with_leds(0), 0x1BA3)).unwrap().is_none());
    }
}
