//! Compares the drivers with OpenRGB. `golden.txt` was recorded by building its controllers against a fake hidapi, and
//! holds the zones, the LEDs and the reports (without trailing zeros) sent when taking control of every device (`i`)
//! and when writing a frame with a different color per LED (`f`). The US version of the Scope II 96 RX isn't included, as
//! OpenRGB doesn't light it: it only has the UK layout, which is the one used here.
//! The controller of the laptops was fixed too, as it sent garbage read out of its buffer.

use super::{testing::colors, *};
use crate::{
    catalog::CATALOG,
    hid::mock::{MockHid, Sent},
};

#[derive(Default)]
struct Case<'a> {
    family: &'a str,
    pid: u16,
    /// Release number of the device or, for the families that don't use it, what it answers (region code, number of
    /// LEDs, report id...)
    variant: u16,
    board: &'a str,
    name: &'a str,
    zones: Vec<(usize, &'a str)>,
    leds: Vec<&'a str>,
    init: Vec<&'a str>,
    frame: Vec<&'a str>,
}

fn cases() -> Vec<Case<'static>> {
    let hex = |s: &str| u16::from_str_radix(s, 16).unwrap();
    let mut cases: Vec<Case> = vec![];
    for line in include_str!("golden.txt").lines() {
        let (tag, rest) = line.split_once(' ').unwrap();
        if tag == "device" {
            let f: Vec<&str> = rest.splitn(5, ' ').collect();
            let (pid, variant) = (hex(f[1]), hex(f[2]));
            cases.push(Case { family: f[0], pid, variant, board: f[3], name: f[4], ..Default::default() });
            continue;
        }
        let case = cases.last_mut().unwrap();
        match tag {
            "zone" => {
                let (count, name) = rest.split_once(' ').unwrap();
                case.zones.push((count.parse().unwrap(), name));
            }
            "led" => case.leds.push(rest),
            _ if tag.starts_with('i') => case.init.push(&line[1..]),
            _ => case.frame.push(&line[1..]),
        }
    }
    cases
}

/// The same answers OpenRGB got
fn device(case: &Case) -> MockHid {
    let (family, variant) = (case.family.to_string(), case.variant);
    MockHid::new(move |request| {
        let mut r = vec![0; 64];
        match family.as_str() {
            "TufKeyboard" => {
                r[..2].copy_from_slice(&request[1..3]);
                match (request[1], variant & 0xF) {
                    (0x40, 0) => {}
                    (0x40, numpad) => r[4..6].copy_from_slice(&[numpad as u8 - 1, 1]),
                    (_, _) => r[4..6].copy_from_slice(&[(variant / 100) as u8, (variant % 100) as u8]),
                }
            }
            "AuraCoreLaptop" => r[12] = variant as u8,
            "AuraCore" => return (request == [variant as u8]).then(|| vec![variant as u8]),
            "RogMonitor" => {
                r[..2].copy_from_slice(&[0xEC, 0x30]);
                r[32] = 5;
            }
            "Motherboard" => {
                r[..2].copy_from_slice(&[0xEC, 0x30]);
                r[4 + 0x1B] = variant as u8;
                r[4 + 0x1D] = 2;
            }
            _ => return None,
        }
        Some(r)
    })
}

fn format(sent: Vec<Sent>) -> Vec<String> {
    sent.into_iter()
        .map(|s| {
            let (tag, data) = match s {
                Sent::Output(d) => ('O', d),
                Sent::Feature(d) => ('F', d),
            };
            let len = data.iter().rposition(|b| *b != 0).map_or(1, |p| p + 1);
            let hex: String = data[..len].iter().map(|b| format!("{b:02x}")).collect();
            format!("{tag} {} {hex}", data.len())
        })
        .collect()
}

#[test]
fn drivers_match_openrgb() {
    let cases = cases();
    assert_eq!(cases.len(), 119);
    for case in &cases {
        let id = format!("{} {:04x} {:04x} {}", case.family, case.pid, case.variant, case.board);

        let hid = device(case);
        let supported = CATALOG
            .iter()
            .find(|s| format!("{:?}", s.family) == case.family && (s.pid == case.pid || case.pid == 0xFFFF))
            .unwrap_or_else(|| panic!("{id} isn't in the catalog"));
        let target = Target {
            hid: Box::new(hid.clone()),
            name: "Test",
            pid: supported.pid,
            release: case.variant,
            board: case.board.into(),
        };
        let mut dev = open(supported, target).unwrap().unwrap();
        // OpenRGB asks for more things, like the firmware version, but there can't be anything it doesn't send
        for report in format(hid.take()) {
            assert!(case.init.contains(&report.as_str()), "{id}: unexpected {report}");
        }

        assert_eq!(dev.name, case.name, "{id}");
        let zones: Vec<_> = dev.layout.zones.iter().map(|z| (z.leds_count, z.name.as_str())).collect();
        assert_eq!(zones, case.zones, "{id}");
        assert_eq!(dev.layout.leds, case.leds, "{id}");

        dev.driver.set_colors(&colors(case.leds.len())).unwrap();
        let sent = format(hid.take());
        assert_eq!(sent.len(), case.frame.len(), "{id}");
        for (i, (ours, theirs)) in sent.iter().zip(&case.frame).enumerate() {
            assert_eq!(ours, theirs, "{id}: report {i}");
        }
    }
}
