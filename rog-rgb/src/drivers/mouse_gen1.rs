//! First generation of ROG mice: Spatha and Strix Evolve.

use std::io;

use super::{Driver, Opened, Target, put_rgb, report};
use crate::{
    color::Color,
    device::{DeviceKind, Layout},
    hid::Hid,
    utils::sleep_ms,
};

struct Spatha(Box<dyn Hid>);

pub fn open_spatha(target: Target) -> io::Result<Opened> {
    Ok(Opened {
        name: target.name.into(),
        kind: DeviceKind::Mouse,
        layout: ["Side", "Scroll Wheel", "Logo"]
            .into_iter()
            .fold(Layout::default(), |l, zone| l.linear(zone, [zone.into()])),
        driver: Box::new(Spatha(target.hid)),
    })
}

impl Driver for Spatha {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        let mut packet = report::<33>(&[0x10, 0x00, 0xF0, 0x00]);
        put_rgb(&mut packet[4..], colors);
        self.0.set_feature(&packet)
    }
}

struct StrixEvolve(Box<dyn Hid>);

impl StrixEvolve {
    fn set_register(&self, register: u8, value: u8) -> io::Result<()> {
        self.0.set_feature(&report::<9>(&[0x0C, 0xC4, 0x0F, 0x00, register, value]))?;
        // The answer has to be read, whatever it says
        let _ = self.0.get_feature(&mut report::<9>(&[0x0C]));
        sleep_ms(15);
        Ok(())
    }
}

pub fn open_evolve(target: Target) -> io::Result<Opened> {
    let driver = StrixEvolve(target.hid);
    // Static effect at maximum brightness
    driver.set_register(0x19, 1)?;
    driver.set_register(0x1A, 255)?;
    Ok(Opened {
        name: target.name.into(),
        kind: DeviceKind::Mouse,
        layout: Layout::default().linear("Underglow", ["Underglow".into()]),
        driver: Box::new(driver),
    })
}

impl Driver for StrixEvolve {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        for color in colors {
            self.set_register(0x1C, color.r)?;
            self.set_register(0x1D, color.g)?;
            self.set_register(0x1E, color.b)?;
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
    fn spatha_frame() {
        let hid = MockHid::silent();
        open_spatha(target(&hid, 0x181C)).unwrap().driver.set_colors(&colors(3)).unwrap();
        assert_report(&hid.take()[0], 33, &[0x10, 0, 0xF0, 0, 1, 101, 201, 2, 102, 202, 3, 103, 203]);
    }

    #[test]
    fn evolve_frame() {
        let hid = MockHid::silent();
        let mut mouse = open_evolve(target(&hid, 0x185B)).unwrap();
        hid.take();
        mouse.driver.set_colors(&colors(1)).unwrap();
        let sent = hid.take();
        assert_report(&sent[0], 9, &[0x0C, 0xC4, 0x0F, 0, 0x1C, 1]);
        assert_report(&sent[2], 9, &[0x0C, 0xC4, 0x0F, 0, 0x1E, 201]);
    }
}
