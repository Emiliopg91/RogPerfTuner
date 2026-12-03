//! Keyboard backlight of the TUF laptops, through the `asus-nb-wmi` kernel driver.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::{Driver, Opened};
use crate::{
    color::Color,
    device::{DeviceKind, Layout},
};

const LED_DIR: &str = "/sys/devices/platform/asus-nb-wmi/leds/asus::kbd_backlight";
const MAX_BRIGHTNESS: &str = "3";

struct TufLaptop {
    mode: PathBuf,
}

/// `None` if the laptop doesn't have this kind of keyboard.
pub fn open() -> io::Result<Option<Opened>> {
    open_in(Path::new(LED_DIR))
}

fn open_in(dir: &Path) -> io::Result<Option<Opened>> {
    let mode = dir.join("kbd_rgb_mode");
    if !mode.exists() {
        return Ok(None);
    }
    fs::write(dir.join("brightness"), MAX_BRIGHTNESS)?;
    Ok(Some(Opened {
        name: "ASUS TUF Laptop Keyboard".into(),
        kind: DeviceKind::Laptop,
        layout: Layout::default().linear("Keyboard Backlight zone", ["Keyboard Backlight LED".into()]),
        driver: Box::new(TufLaptop { mode }),
    }))
}

impl Driver for TufLaptop {
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
        let c = colors[0];
        // Don't save, static mode, color and speed
        fs::write(&self.mode, format!("0 0 {} {} {} 0", c.r, c.g, c.b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_color() {
        let dir = std::env::temp_dir().join(format!("rog-rgb-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert!(open_in(&dir).unwrap().is_none());
        fs::write(dir.join("kbd_rgb_mode"), "").unwrap();
        open_in(&dir).unwrap().unwrap().driver.set_colors(&[Color::new(1, 2, 3)]).unwrap();
        assert_eq!(fs::read_to_string(dir.join("kbd_rgb_mode")).unwrap(), "0 0 1 2 3 0");
        assert_eq!(fs::read_to_string(dir.join("brightness")).unwrap(), "3");
        fs::remove_dir_all(&dir).unwrap();
    }
}
