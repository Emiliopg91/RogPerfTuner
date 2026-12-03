//! Protocols of the devices, one per file. Each `open` function leaves the device ready to receive frames.

mod ally;
mod aura_core;
mod aura_core_laptop;
mod aura_monitor;
mod aura_usb;
mod cerberus;
mod headset_stand;
mod mouse;
mod mouse_gen1;
mod mousemat;
mod rog_monitor;
mod tkl_keyboard;
mod tuf_keyboard;
pub mod tuf_laptop;

use std::io;

use crate::{
    catalog::{Family, Supported},
    color::Color,
    data::ZoneLayout,
    device::{DeviceKind, Layout},
    hid::Hid,
};

pub trait Driver: Send {
    /// Writes a frame, with a color per LED of the layout.
    fn set_colors(&mut self, colors: &[Color]) -> io::Result<()>;
}

/// A device ready to be used
pub struct Opened {
    pub name: String,
    pub kind: DeviceKind,
    pub layout: Layout,
    pub driver: Box<dyn Driver>,
}

/// What the drivers get to open a device
pub struct Target {
    pub hid: Box<dyn Hid>,
    pub name: &'static str,
    pub pid: u16,
    /// Device release number
    pub release: u16,
    /// DMI name of the motherboard
    pub board: String,
}

/// Opens a device. `None` if the interface doesn't belong to a device that can be controlled.
pub fn open(supported: &Supported, target: Target) -> io::Result<Option<Opened>> {
    match supported.family {
        Family::Ally => ally::open(target).map(Some),
        Family::AuraCore => aura_core::open(target),
        Family::AuraCoreLaptop => aura_core_laptop::open(target),
        Family::AuraMonitor => aura_monitor::open(target).map(Some),
        Family::Cerberus => cerberus::open(target).map(Some),
        Family::HeadsetStand => headset_stand::open(target).map(Some),
        Family::Motherboard => aura_usb::open_motherboard(target),
        Family::Mouse => mouse::open(target),
        Family::Mousemat => mousemat::open(target).map(Some),
        Family::RogMonitor => rog_monitor::open(target),
        Family::RyuoAio => aura_usb::open_ryuo(target).map(Some),
        Family::Spatha => mouse_gen1::open_spatha(target).map(Some),
        Family::SpathaDock => mouse::open_dock(target),
        Family::StrixEvolve => mouse_gen1::open_evolve(target).map(Some),
        Family::StrixLc => aura_usb::open_strix_lc(target).map(Some),
        Family::TklKeyboard => tkl_keyboard::open(target).map(Some),
        Family::TufKeyboard => tuf_keyboard::open(target).map(Some),
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------------------------------------

/// Report of `N` bytes starting with `head`, filled with zeros.
fn report<const N: usize>(head: &[u8]) -> [u8; N] {
    let mut buf = [0; N];
    buf[..head.len()].copy_from_slice(head);
    buf
}

/// Writes consecutive `r g b` triplets at the beginning of `buf`.
fn put_rgb(buf: &mut [u8], colors: &[Color]) {
    for (dst, c) in buf.as_chunks_mut::<3>().0.iter_mut().zip(colors) {
        dst.copy_from_slice(&[c.r, c.g, c.b]);
    }
}

/// Writes consecutive `id r g b` groups at the beginning of `buf`.
fn put_id_rgb(buf: &mut [u8], leds: impl Iterator<Item = (u8, Color)>) {
    for (dst, (id, c)) in buf.as_chunks_mut::<4>().0.iter_mut().zip(leds) {
        dst.copy_from_slice(&[id, c.r, c.g, c.b]);
    }
}

/// Protocol ids of the LEDs of some zones
fn led_ids<'a>(zones: impl IntoIterator<Item = &'a ZoneLayout>) -> Vec<u8> {
    zones.into_iter().flat_map(|z| z.leds.iter().map(|(_, id)| *id)).collect()
}

#[cfg(test)]
mod golden;

#[cfg(test)]
mod testing {
    use super::*;
    use crate::hid::mock::{MockHid, Sent};

    pub fn target(hid: &MockHid, pid: u16) -> Target {
        Target { hid: Box::new(hid.clone()), name: "Test", pid, release: 0, board: String::new() }
    }

    /// `n` different colors: (1, 101, 201), (2, 102, 202)...
    pub fn colors(n: usize) -> Vec<Color> {
        (0..n).map(|i| Color::new(i as u8 + 1, (i as u8).wrapping_add(101), (i as u8).wrapping_add(201))).collect()
    }

    /// Checks the beginning of a report, and that the rest is zeros.
    pub fn assert_report(sent: &Sent, len: usize, head: &[u8]) {
        let (Sent::Output(data) | Sent::Feature(data)) = sent;
        assert_eq!(data.len(), len);
        assert_eq!(&data[..head.len()], head);
        assert!(data[head.len()..].iter().all(|b| *b == 0), "{:02x?}", &data[head.len()..]);
    }
}
