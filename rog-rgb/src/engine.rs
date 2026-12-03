//! Finds the devices and runs the effects on them.

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use log::{debug, info, warn};

use crate::{
    catalog::{CATALOG, Supported},
    color::Color,
    device::Device,
    drivers::{self, Opened, Target},
    effects::{Devices, Effect},
    hid::{self, HidInterface, HidRaw},
    utils::sleep_ms,
};

const LOG: &str = "RgbEngine";

struct State {
    devices: Devices,
    current_effect: usize,
}

pub struct Engine {
    effects: Vec<Effect>,
    state: Mutex<State>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    /// Creates an engine without devices, see [`Engine::start`].
    pub fn new() -> Self {
        let effects = Effect::all();
        let current_effect = effects.len() - 1;
        Self { effects, state: Mutex::new(State { devices: Default::default(), current_effect }) }
    }

    /// Finds the connected devices, takes control of them and turns their lights off. It can be called again to look
    /// for new devices, as long as the running effect is applied again later.
    pub fn start(&self) {
        self.stop_effects();
        let mut state = self.state.lock().unwrap();
        // The previous devices have to be closed before opening them again
        state.devices = Default::default();
        let devices = detect();
        for dev in &devices {
            info!(target: LOG, "{} ({} LEDs)", dev.name(), dev.leds.len());
            dev.set_color(Color::BLACK);
        }
        state.devices = Arc::new(devices);
    }

    /// Turns the lights off and releases the devices.
    pub fn stop(&self) {
        self.stop_effects();
        let devices = std::mem::take(&mut self.state.lock().unwrap().devices);
        for dev in devices.iter() {
            dev.forget_last_frame();
            dev.set_color(Color::BLACK);
        }
        for dev in devices.iter() {
            dev.flush(Duration::from_secs(1));
        }
    }

    fn stop_effects(&self) {
        for effect in &self.effects {
            effect.stop();
        }
    }

    pub fn available_effects(&self) -> Vec<String> {
        self.effects.iter().map(|e| e.name.to_string()).collect()
    }

    /// Runs an effect on every device. `brightness` is a percentage, and `color` is ignored by the effects without it.
    pub fn apply_effect(&self, name: &str, brightness: u8, color: Option<&str>) {
        self.stop_effects();
        let mut state = self.state.lock().unwrap();
        if let Some((idx, effect)) = self.effects.iter().enumerate().find(|(_, e)| e.name == name) {
            if let Some(c) = color.filter(|_| effect.supports_color()) {
                effect.set_color(c);
            }
            // Something else may have changed the lights meanwhile
            state.devices.iter().for_each(Device::forget_last_frame);
            effect.start(state.devices.clone(), brightness);
            state.current_effect = idx;
        }
    }

    /// Color of the current effect, if it has one.
    pub fn color(&self) -> Option<String> {
        let idx = self.state.lock().unwrap().current_effect;
        self.effects.get(idx).and_then(|e| e.color())
    }

    /// Stops using an unplugged device.
    pub fn disable_device(&self, vid: u16, pid: u16) {
        for dev in self.state.lock().unwrap().devices.iter().filter(|d| d.usb_id == Some((vid, pid))) {
            dev.disable();
        }
    }

    /// Devices under control
    pub fn devices(&self) -> Devices {
        self.state.lock().unwrap().devices.clone()
    }
}

/// Interfaces of the supported devices. The nodes of the devices that have just been plugged aren't accessible until
/// udev applies its rules, so this waits for them.
fn supported_interfaces() -> Vec<(&'static Supported, HidInterface)> {
    const TIMEOUT: Duration = Duration::from_secs(2);
    let start = Instant::now();
    loop {
        let interfaces = hid::interfaces();
        let found: Vec<_> = CATALOG
            .iter()
            .flat_map(|s| interfaces.iter().filter(|i| s.matches(i)).map(move |i| (s, i.clone())))
            .collect();
        let Some((s, itf)) = found.iter().find(|(_, i)| !i.accessible()) else {
            return found;
        };
        if start.elapsed() > TIMEOUT {
            warn!(target: LOG, "No permission to use {} ({}), check the udev rules", s.name, itf.path.display());
            return found.into_iter().filter(|(_, i)| i.accessible()).collect();
        }
        sleep_ms(100);
    }
}

fn detect() -> Vec<Device> {
    let board = std::fs::read_to_string("/sys/class/dmi/id/board_name").unwrap_or_default().trim().to_string();
    let mut devices = vec![];
    // Entries of the catalog already opened on a physical device, as some match several of its interfaces
    let mut opened = vec![];
    for (supported, itf) in supported_interfaces() {
        let key = (std::ptr::from_ref(supported), itf.parent.clone());
        if opened.contains(&key) {
            continue;
        }
        let result = HidRaw::open(&itf.path).and_then(|hid| {
            let target = Target {
                hid: Box::new(hid),
                name: supported.name,
                pid: itf.pid,
                release: itf.release,
                board: board.clone(),
            };
            drivers::open(supported, target)
        });
        match result {
            Ok(Some(dev)) => {
                debug!(target: LOG, "{} found in {}", dev.name, itf.path.display());
                devices.push(into_device(dev, Some((itf.vid, itf.pid))));
                opened.push(key);
            }
            Ok(None) => debug!(target: LOG, "{} isn't usable through {}", supported.name, itf.path.display()),
            Err(e) => warn!(target: LOG, "Couldn't open {} ({}): {e}", supported.name, itf.path.display()),
        }
    }
    match drivers::tuf_laptop::open() {
        Ok(dev) => devices.extend(dev.map(|d| into_device(d, None))),
        Err(e) => warn!(target: LOG, "Couldn't open the keyboard of the laptop: {e}"),
    }
    devices
}

fn into_device(dev: Opened, usb_id: Option<(u16, u16)>) -> Device {
    Device::new(dev.name, dev.kind, dev.layout, usb_id, dev.driver)
}
