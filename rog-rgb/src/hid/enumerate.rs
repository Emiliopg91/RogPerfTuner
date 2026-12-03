//! Discovery of `hidraw` nodes through sysfs, without libudev.

use std::{
    ffi::CString,
    fs,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

use super::descriptor::top_level_usages;

/// One `hidraw` node. USB devices usually have several, one per interface.
#[derive(Debug, Clone)]
pub struct HidInterface {
    pub path: PathBuf,
    pub vid: u16,
    pub pid: u16,
    /// Device release number (`bcdDevice`)
    pub release: u16,
    /// USB interface number, `None` if it isn't a USB device
    pub interface: Option<u8>,
    pub usages: Vec<(u16, u16)>,
    /// Physical device, common to all its interfaces
    pub parent: PathBuf,
}

impl HidInterface {
    /// Whether the current user can read from and write to the node.
    pub fn accessible(&self) -> bool {
        CString::new(self.path.as_os_str().as_bytes())
            .is_ok_and(|p| unsafe { libc::access(p.as_ptr(), libc::R_OK | libc::W_OK) } == 0)
    }
}

/// Vendor and product out of `HID_ID=0003:00000B05:000019B6`.
fn parse_ids(uevent: &str) -> Option<(u16, u16)> {
    let mut ids = uevent.lines().find_map(|l| l.strip_prefix("HID_ID="))?.split(':').skip(1);
    let mut next = || u32::from_str_radix(ids.next()?.trim(), 16).ok().map(|v| v as u16);
    Some((next()?, next()?))
}

fn read_hex(path: PathBuf) -> Option<u16> {
    u16::from_str_radix(fs::read_to_string(path).ok()?.trim(), 16).ok()
}

fn read_interface(sys_dir: &Path) -> Option<HidInterface> {
    let device = fs::canonicalize(sys_dir.join("device")).ok()?;
    let (vid, pid) = parse_ids(&fs::read_to_string(device.join("uevent")).ok()?)?;
    let usb_interface = device.ancestors().find(|d| d.join("bInterfaceNumber").exists());
    let parent = usb_interface.and_then(Path::parent).unwrap_or(&device);
    Some(HidInterface {
        path: Path::new("/dev").join(sys_dir.file_name()?),
        vid,
        pid,
        release: read_hex(parent.join("bcdDevice")).unwrap_or(0),
        interface: usb_interface.and_then(|d| read_hex(d.join("bInterfaceNumber"))).map(|v| v as u8),
        usages: top_level_usages(&fs::read(device.join("report_descriptor")).unwrap_or_default()),
        parent: parent.to_path_buf(),
    })
}

/// Every connected HID interface, in the order of their physical devices.
pub fn interfaces() -> Vec<HidInterface> {
    let mut found: Vec<HidInterface> = fs::read_dir("/sys/class/hidraw")
        .map(|dir| dir.flatten().filter_map(|e| read_interface(&e.path())).collect())
        .unwrap_or_default();
    found.sort_by(|a, b| (&a.parent, a.interface).cmp(&(&b.parent, b.interface)));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hid_ids() {
        let uevent = "DRIVER=asus\nHID_ID=0003:00000B05:000019B6\nHID_NAME=ASUSTeK Computer Inc. N-KEY Device\n";
        assert_eq!(parse_ids(uevent), Some((0x0B05, 0x19B6)));
        assert_eq!(parse_ids("DRIVER=asus"), None);
    }
}
