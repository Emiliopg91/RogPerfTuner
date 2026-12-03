//! Every supported device and how to recognize the interface that controls its lights.

use crate::hid::HidInterface;
use Family::*;

pub const ASUS: u16 = 0x0B05;
/// Vendor id of some older devices
const ASUS_LEGACY: u16 = 0x195D;

/// Protocol of a device
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Family {
    Ally,
    AuraCore,
    AuraCoreLaptop,
    AuraMonitor,
    Cerberus,
    HeadsetStand,
    Motherboard,
    Mouse,
    Mousemat,
    RogMonitor,
    RyuoAio,
    Spatha,
    SpathaDock,
    StrixEvolve,
    StrixLc,
    TklKeyboard,
    TufKeyboard,
}

#[derive(Debug)]
pub struct Supported {
    pub name: &'static str,
    pub vid: u16,
    pub pid: u16,
    interface: Option<u8>,
    usage_page: Option<u16>,
    usage: Option<u16>,
    pub(crate) family: Family,
}

impl Supported {
    pub(crate) fn matches(&self, itf: &HidInterface) -> bool {
        (self.vid, self.pid) == (itf.vid, itf.pid)
            && (self.interface.is_none() || self.interface == itf.interface)
            && (self.usage_page.is_none()
                || itf.usages.iter().any(|(page, usage)| {
                    self.usage_page == Some(*page) && self.usage.is_none_or(|u| u == *usage)
                }))
    }
}

const fn entry(
    name: &'static str,
    vid: u16,
    pid: u16,
    interface: Option<u8>,
    usage_page: Option<u16>,
    usage: Option<u16>,
    family: Family,
) -> Supported {
    Supported { name, vid, pid, interface, usage_page, usage, family }
}

/// Name, USB vendor and product, interface number, usage page, usage and protocol
#[rustfmt::skip]
pub static CATALOG: &[Supported] = &[
    entry("ASUS Aura Motherboard", ASUS, 0x18F3, None, None, None, Motherboard),
    entry("ASUS Aura Motherboard", ASUS, 0x1939, None, None, None, Motherboard),
    entry("ASUS Aura Motherboard", ASUS, 0x19AF, None, None, None, Motherboard),
    entry("ASUS Aura Motherboard", ASUS, 0x1AA6, None, None, None, Motherboard),
    entry("ASUS ROG Strix Scope TKL", ASUS, 0x190C, Some(1), Some(0xFF00), None, TklKeyboard),
    entry("ASUS ROG Strix Scope RX TKL Wireless Deluxe", ASUS, 0x1A05, Some(1), Some(0xFF00), None, TklKeyboard),
    entry("ASUS ROG Strix Scope TKL PNK LTD", ASUS, 0x1954, Some(1), Some(0xFF00), None, TklKeyboard),
    entry("ASUS ROG Azoth USB", ASUS, 0x1A83, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Azoth 2.4GHz", ASUS, 0x1A85, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Claymore", ASUS, 0x184D, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Falchion (Wired)", ASUS, 0x193C, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Falchion (Wireless)", ASUS, 0x193E, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Flare", ASUS, 0x1875, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Flare PNK LTD", ASUS, 0x18CF, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Flare CoD Black Ops 4 Edition", ASUS, 0x18AF, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Flare II Animate", ASUS, 0x19FC, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Flare II", ASUS, 0x19FE, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Scope", ASUS, 0x18F8, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Scope RX", ASUS, 0x1951, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Scope RX EVA-02 Edition", ASUS, 0x1B12, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Scope NX Wireless Deluxe USB", ASUS, 0x19F6, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Scope NX Wireless Deluxe 2.4GHz", ASUS, 0x19F8, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Scope II", ASUS, 0x1AB3, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Scope II RX", ASUS, 0x1AB5, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Scope II 96 Wireless USB", ASUS, 0x1AAE, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Strix Scope II 96 RX Wireless USB", ASUS, 0x1B78, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS TUF Gaming K1", ASUS, 0x1945, Some(2), Some(0xFF00), None, TufKeyboard),
    entry("ASUS TUF Gaming K3", ASUS, 0x194B, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS TUF Gaming K5", ASUS, 0x1899, Some(2), Some(0xFF00), None, TufKeyboard),
    entry("ASUS TUF Gaming K7", ASUS, 0x18AA, Some(1), Some(0xFF00), None, TufKeyboard),
    entry("ASUS ROG Gladius II Core", ASUS, 0x18DD, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Gladius II", ASUS, 0x1845, Some(2), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Gladius II Origin", ASUS, 0x1877, Some(2), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Gladius II Origin PNK LTD", ASUS, 0x18CD, Some(2), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Gladius II Origin COD", ASUS, 0x18B1, Some(2), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Gladius II Wireless", ASUS, 0x189E, Some(1), Some(0xFF13), None, Mouse),
    entry("ASUS ROG Gladius II Wireless", ASUS, 0x18A0, Some(2), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Gladius III", ASUS, 0x197B, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Gladius III Wireless USB", ASUS, 0x197D, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Gladius III Wireless 2.4Ghz", ASUS, 0x197F, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Gladius III Wireless Bluetooth", ASUS, 0x1981, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Gladius III Wireless AimPoint USB", ASUS, 0x1A70, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Gladius III Wireless AimPoint 2.4Ghz", ASUS, 0x1A72, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Chakram (Wireless)", ASUS, 0x18E5, Some(0), Some(0xFF01), None, Mouse),
    entry("Asus ROG Chakram (Wired)", ASUS, 0x18E3, Some(0), Some(0xFF01), None, Mouse),
    entry("Asus ROG Chakram Core", ASUS, 0x1958, Some(0), Some(0xFF01), None, Mouse),
    entry("Asus ROG Chakram X USB", ASUS, 0x1A18, Some(0), Some(0xFF01), None, Mouse),
    entry("Asus ROG Chakram X 2.4GHz", ASUS, 0x1A1A, Some(0), Some(0xFF01), None, Mouse),
    entry("Asus ROG Spatha X USB", ASUS, 0x1977, Some(0), Some(0xFF01), None, Mouse),
    entry("Asus ROG Spatha X 2.4GHz", ASUS, 0x1979, Some(0), Some(0xFF01), None, Mouse),
    entry("Asus ROG Spatha X Dock", ASUS, 0x1979, Some(0), Some(0xFF01), None, SpathaDock),
    entry("ASUS ROG Pugio", ASUS, 0x1846, Some(2), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Pugio II (Wired)", ASUS, 0x1906, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Pugio II (Wireless)", ASUS, 0x1908, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Strix Impact", ASUS, 0x1847, Some(2), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Strix Impact II", ASUS, 0x18E1, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Strix Impact II Gundam", ASUS, 0x189E, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Strix Impact II Electro Punk", ASUS, 0x1956, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Strix Impact II Moonlight White", ASUS, 0x19D2, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Strix Impact II Wireless USB", ASUS, 0x1947, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Strix Impact II Wireless 2.4 Ghz", ASUS, 0x1949, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Strix Impact III", ASUS, 0x1A88, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Keris", ASUS, 0x195C, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Keris Wireless USB", ASUS, 0x195E, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Keris Wireless 2.4Ghz", ASUS, 0x1960, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Keris Wireless Bluetooth", ASUS, 0x1962, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Keris Wireless AimPoint USB", ASUS, 0x1A66, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Keris Wireless AimPoint 2.4Ghz", ASUS, 0x1A68, Some(0), Some(0xFF01), None, Mouse),
    entry("ASUS TUF Gaming M3", ASUS, 0x1910, Some(1), Some(0xFF01), None, Mouse),
    entry("ASUS TUF Gaming M3 Gen II", ASUS, 0x1A9B, Some(2), Some(0xFF01), None, Mouse),
    entry("ASUS TUF Gaming M5", ASUS, 0x1898, Some(2), Some(0xFF01), None, Mouse),
    entry("ASUS ROG Strix Evolve", ASUS, 0x185B, Some(1), Some(0x0008), None, StrixEvolve),
    entry("ASUS ROG Spatha Wired", ASUS, 0x181C, Some(1), Some(0x0008), None, Spatha),
    entry("ASUS ROG Spatha Wireless", ASUS, 0x1824, Some(1), Some(0x0008), None, Spatha),
    entry("ASUS ROG Balteus", ASUS, 0x1891, None, Some(0xFF06), Some(0x01), Mousemat),
    entry("ASUS ROG Balteus Qi", ASUS, 0x1890, None, Some(0xFF06), Some(0x01), Mousemat),
    entry("ASUS ROG Strix XG27AQ", ASUS, 0x198C, None, Some(0xFFA0), Some(0x01), AuraMonitor),
    entry("ASUS ROG Strix XG27AQM", ASUS, 0x19BB, None, Some(0xFFA0), Some(0x01), AuraMonitor),
    entry("ASUS ROG Strix XG279Q", ASUS, 0x1919, None, Some(0xFFA0), Some(0x01), AuraMonitor),
    entry("ASUS ROG Strix XG27W", ASUS, 0x1933, None, Some(0xFFA0), Some(0x01), AuraMonitor),
    entry("ASUS ROG Strix XG32VC", ASUS, 0x1968, None, Some(0xFFA0), Some(0x01), AuraMonitor),
    entry("ASUS ROG PG32UQ", ASUS, 0x19B9, None, Some(0xFFA0), Some(0x01), AuraMonitor),
    entry("ASUS ROG Strix LC", ASUS, 0x879E, None, Some(0x00FF), Some(0x01), StrixLc),
    entry("ASUS ROG Ryuo AIO", ASUS, 0x1887, None, Some(0xFF72), Some(0xA1), RyuoAio),
    entry("ASUS ROG Throne", ASUS, 0x18D9, Some(0), None, None, HeadsetStand),
    entry("ASUS ROG Throne QI", ASUS, 0x18C5, Some(0), None, None, HeadsetStand),
    entry("ASUS ROG Throne QI GUNDAM", ASUS, 0x1994, Some(0), None, None, HeadsetStand),
    entry("ASUS ROG Ally", ASUS, 0x1ABE, Some(2), Some(0xFF31), Some(0x76), Ally),
    entry("ASUS ROG Ally X", ASUS, 0x1B4C, Some(2), Some(0xFF31), Some(0x76), Ally),
    entry("Asus ROG STRIX XG27AQDMG", ASUS, 0x1BA3, Some(1), Some(0xFF72), Some(0xA1), RogMonitor),
    entry("Asus ROG STRIX XG27UCG", ASUS, 0x1BB4, Some(1), Some(0xFF72), Some(0xA1), RogMonitor),
    entry("Asus ROG STRIX PG32UCDM", ASUS, 0x1B2B, Some(1), Some(0xFF72), Some(0xA1), RogMonitor),
    entry("ASUS ROG laptop (per-key lighting)", ASUS, 0x19B6, None, Some(0xFF31), Some(0x79), AuraCoreLaptop),
    entry("ASUS ROG laptop (per-key lighting)", ASUS, 0x1866, None, Some(0xFF31), Some(0x79), AuraCoreLaptop),
    entry("ASUS Aura Core", ASUS, 0x1854, None, None, None, AuraCore),
    entry("ASUS Aura Core", ASUS, 0x1866, None, None, None, AuraCore),
    entry("ASUS Aura Core", ASUS, 0x1869, None, None, None, AuraCore),
    entry("ASUS Cerberus Mech", ASUS_LEGACY, 0x2047, Some(1), Some(0xFF01), Some(0x01), Cerberus),
];

/// Name of a supported USB device. `None` if it isn't supported.
pub fn device_name(vid: u16, pid: u16) -> Option<&'static str> {
    CATALOG.iter().find(|s| (s.vid, s.pid) == (vid, pid)).map(|s| s.name)
}

/// udev rules giving the user of the session access to every supported device.
pub fn udev_rules() -> String {
    let mut rules = String::from(
        "# Generated from rog-rgb/src/catalog.rs with `cargo run --example udev_rules`, don't edit it\n\n\
         # Keyboard backlight of the TUF laptops\n",
    );
    for attr in ["kbd_rgb_mode", "brightness"] {
        rules.push_str(&format!(
            "ACTION==\"add\", SUBSYSTEM==\"leds\", KERNEL==\"asus::kbd_backlight\", \
             RUN+=\"/usr/bin/env chmod a+w /sys%p/{attr}\"\n"
        ));
    }
    rules.push_str("\n# Devices\n");
    let mut seen = vec![];
    for s in CATALOG {
        if !seen.contains(&(s.vid, s.pid)) {
            seen.push((s.vid, s.pid));
            rules.push_str(&format!(
                "SUBSYSTEMS==\"usb|hidraw\", ATTRS{{idVendor}}==\"{:04x}\", ATTRS{{idProduct}}==\"{:04x}\", \
                 TAG+=\"uaccess\"\n",
                s.vid, s.pid
            ));
        }
    }
    rules
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interface(pid: u16, interface: u8, usages: &[(u16, u16)]) -> HidInterface {
        HidInterface {
            path: Default::default(),
            vid: ASUS,
            pid,
            release: 0,
            interface: Some(interface),
            usages: usages.to_vec(),
            parent: Default::default(),
        }
    }

    fn families(itf: &HidInterface) -> Vec<Family> {
        CATALOG.iter().filter(|s| s.matches(itf)).map(|s| s.family).collect()
    }

    #[test]
    fn matches_only_the_lighting_interface() {
        assert_eq!(families(&interface(0x1B78, 1, &[(0xFF00, 1)])), [TufKeyboard]);
        assert!(families(&interface(0x1B78, 0, &[(0x01, 6)])).is_empty());
        assert!(families(&interface(0x1B78, 0, &[(0xFF00, 1)])).is_empty());
        assert_eq!(families(&interface(0x19B6, 0, &[(0xFF89, 0x10), (0xFF31, 0x79)])), [AuraCoreLaptop]);
        assert!(families(&interface(0x19B6, 0, &[(0xFF31, 0x76), (0xFF89, 0x79)])).is_empty());
        assert_eq!(families(&interface(0x1979, 0, &[(0xFF01, 1)])), [Mouse, SpathaDock]);
    }

    #[test]
    fn names_supported_devices() {
        assert_eq!(device_name(ASUS, 0x1890), Some("ASUS ROG Balteus Qi"));
        assert_eq!(device_name(ASUS, 0x0001), None);
        assert_eq!(device_name(0x046D, 0x1890), None);
    }

    #[test]
    fn udev_rules_are_up_to_date() {
        let file = include_str!("../udev/60-rog-rgb.rules");
        assert!(file == udev_rules(), "run `cargo run --example udev_rules > udev/60-rog-rgb.rules`");
    }
}
