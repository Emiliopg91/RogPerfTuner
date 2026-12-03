//! LED layouts of the devices.

#[rustfmt::skip]
pub mod keyboards;
#[rustfmt::skip]
pub mod laptops;
#[rustfmt::skip]
pub mod mice;

/// Matrix position without LED
pub const NA: u32 = u32::MAX;

/// A group of LEDs. `matrix` holds `rows * cols` indexes to `leds`, and is empty for linear zones.
#[derive(Debug)]
pub struct ZoneLayout {
    pub name: &'static str,
    pub rows: usize,
    pub cols: usize,
    pub matrix: &'static [u32],
    /// Name and id in the protocol
    pub leds: &'static [(&'static str, u8)],
}

pub struct LaptopLayout {
    /// DMI board name
    pub board: &'static str,
    pub ansi: &'static [ZoneLayout],
    pub iso: &'static [ZoneLayout],
}

/// Discriminants are the ids in the protocol
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseZone {
    Logo = 0,
    ScrollWheel = 1,
    Underglow = 2,
    Dock = 4,
}

impl MouseZone {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Logo => "Logo",
            Self::ScrollWheel => "Scroll Wheel",
            Self::Underglow => "Underglow",
            Self::Dock => "Dock",
        }
    }
}

pub struct MouseLayout {
    pub pid: u16,
    /// Maximum brightness
    pub brightness: u8,
    pub zones: &'static [MouseZone],
    /// Zone of every physical LED, for the mice with a native direct mode. Empty for the rest.
    pub direct: &'static [u8],
}

/// Keyboard layout for a region code (e.g. 215, ISO Spanish): the exact one if known, UK for ISO or US otherwise.
pub fn regional(layouts: &'static [(u8, ZoneLayout)], code: u32) -> &'static ZoneLayout {
    const UK: u32 = 4;
    const US: u32 = 17;
    let find = |id: u32| layouts.iter().find(|(i, _)| *i as u32 == id).map(|(_, l)| l);
    find(code % 100).or_else(|| find(if code / 100 == 2 { UK } else { US })).unwrap_or(&layouts[0].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_zones() -> Vec<&'static ZoneLayout> {
        use keyboards::*;
        let regional = [
            TUF_K7, AZOTH, SCOPE, SCOPE_II, SCOPE_II_96_RX, SCOPE_II_96, FLARE, FLARE_II, FLARE_II_ANIMATE, FALCHION,
            CLAYMORE, CLAYMORE_NUMPAD_RIGHT, CLAYMORE_NUMPAD_LEFT, TUF_K1,
        ];
        regional
            .into_iter()
            .flatten()
            .map(|(_, l)| l)
            .chain(SCOPE_TKL)
            .chain(CERBERUS)
            .chain(laptops::LAPTOPS.iter().flat_map(|l| l.ansi.iter().chain(l.iso)))
            .collect()
    }

    #[test]
    fn matrices_are_consistent() {
        for zone in all_zones() {
            assert_eq!(zone.matrix.len(), zone.rows * zone.cols, "{zone:?}");
            assert!(!zone.leds.is_empty());
            assert!(zone.matrix.iter().all(|v| *v == NA || (*v as usize) < zone.leds.len()), "{zone:?}");
        }
    }

    #[test]
    fn mice_map_leds_to_their_zones() {
        for mouse in mice::MICE {
            assert!(mouse.direct.iter().all(|z| (*z as usize) < mouse.zones.len()), "{:04x}", mouse.pid);
        }
    }

    #[test]
    fn regional_layout_fallbacks() {
        let id = |layouts: &'static [(u8, ZoneLayout)], code| {
            let l = regional(layouts, code);
            layouts.iter().find(|(_, x)| std::ptr::eq(x, l)).unwrap().0
        };
        assert_eq!(id(keyboards::SCOPE_II_96, 211), 11);
        assert_eq!(id(keyboards::SCOPE_II_96, 215), 4);
        assert_eq!(id(keyboards::SCOPE_II_96, 117), 17);
        assert_eq!(id(keyboards::TUF_K7, 0), 17);
        // Only has the UK layout
        assert_eq!(id(keyboards::SCOPE_II_96_RX, 117), 4);
    }
}
