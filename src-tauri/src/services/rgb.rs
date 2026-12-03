//! Aura lighting service.

use std::{
    sync::{LazyLock, Mutex},
    time::Instant,
};

use log::info;
use rog_rgb::Engine;

use crate::{
    clients::shell::asusctl_client::ASUSCTL,
    models::{hardware::RgbBrightness, settings::EffectConfig},
    services::configuration,
    utils::{
        elapsed_secs,
        event_bus::{self, Event},
        logger::tabbed,
    },
};

const LOG: &str = "RgbService";

static ENGINE: LazyLock<Engine> = LazyLock::new(Engine::new);

struct State {
    effect: String,
    /// The effect is not the one chosen by the user (e.g. while gaming), so it must not be stored
    temporal: bool,
    brightness: RgbBrightness,
    color: Option<String>,
}

pub struct RgbService {
    state: Mutex<State>,
    action: Mutex<()>,
}

/// Takes control of the connected devices, releasing the previous ones.
fn start_engine() {
    // asusd would keep its own effect on the keyboard of the laptop
    if ASUSCTL.available() {
        ASUSCTL.turn_off_aura();
    }
    ENGINE.start();
}

fn percentage(brightness: RgbBrightness) -> u8 {
    brightness.value() as u8
}

static SERVICE: LazyLock<RgbService> = LazyLock::new(|| {
    info!(target: LOG, "Initializing RgbService");
    tabbed(|| {
        start_engine();
        let service = RgbService {
            state: Mutex::new(State {
                effect: "Static".into(),
                temporal: false,
                brightness: RgbBrightness::Max,
                color: None,
            }),
            action: Mutex::new(()),
        };
        service.restore_aura();
        service
    })
});

pub fn get() -> &'static RgbService {
    &SERVICE
}

impl RgbService {
    pub fn start(&'static self) {
        event_bus::subscribe(|e| match e {
            Event::OnBattery { on_battery, gaming: false } => get().apply_battery_mode(*on_battery),
            Event::UsbAdded => get().reload(),
            Event::UsbRemoved(devs) => {
                for dev in devs {
                    if let (Some(name), Some((vendor, product))) = (dev.rgb_device_name(), dev.ids()) {
                        info!(target: LOG, "Disabling {name}");
                        ENGINE.disable_device(vendor, product);
                    }
                }
            }
            Event::ApplicationShutdown => {
                info!(target: LOG, "Stopping RGB engine");
                ENGINE.stop();
            }
            _ => {}
        });
    }

    /// Turns the lights off on battery, without changing the chosen brightness.
    pub fn apply_battery_mode(&self, on_battery: bool) {
        let s = self.state.lock().unwrap();
        let brightness = if on_battery { RgbBrightness::Off } else { s.brightness };
        ENGINE.apply_effect(&s.effect, percentage(brightness), s.color.as_deref());
    }

    fn color_for(effect: &str) -> Option<String> {
        configuration::read(|c| c.aura.config.get(effect).map(|e| e.color.clone()))
    }

    pub fn restore_aura(&self) {
        let (effect, brightness) = configuration::read(|c| {
            (c.aura.last_effect.clone().unwrap_or_else(|| "Static".into()), c.aura.brightness)
        });
        {
            let mut s = self.state.lock().unwrap();
            s.effect = effect.clone();
            s.temporal = false;
            s.brightness = brightness;
            s.color = Self::color_for(&effect);
        }
        self.apply_aura();
        let mut s = self.state.lock().unwrap();
        if s.color.is_none() {
            s.color = ENGINE.color();
        }
        event_bus::emit(Event::RgbEffect(s.effect.clone()));
        event_bus::emit(Event::RgbBrightness(s.brightness));
        event_bus::emit(Event::RgbColor(s.color.clone()));
    }

    pub fn available_effects(&self) -> Vec<String> {
        let mut all = ENGINE.available_effects();
        all.sort();
        all
    }

    pub fn current_effect(&self) -> String {
        self.state.lock().unwrap().effect.clone()
    }

    pub fn current_brightness(&self) -> RgbBrightness {
        self.state.lock().unwrap().brightness
    }

    pub fn color(&self) -> Option<String> {
        self.state.lock().unwrap().color.clone()
    }

    pub fn set_brightness(&self, brightness: RgbBrightness) {
        let _guard = self.action.lock().unwrap();
        if self.current_brightness() != brightness {
            self.state.lock().unwrap().brightness = brightness;
            self.apply_aura();
            event_bus::emit(Event::RgbBrightness(brightness));
        }
    }

    pub fn set_effect(&self, effect: &str, temporal: bool) {
        let _guard = self.action.lock().unwrap();
        let (current, was_temporal) = {
            let s = self.state.lock().unwrap();
            (s.effect.clone(), s.temporal)
        };
        // Choosing the effect that is temporarily applied has to store it
        if current != effect || (was_temporal && !temporal) {
            {
                let mut s = self.state.lock().unwrap();
                s.effect = effect.to_string();
                s.temporal = temporal;
                s.color = Self::color_for(effect);
            }
            self.apply_aura();
            {
                let mut s = self.state.lock().unwrap();
                if s.color.is_none() {
                    s.color = ENGINE.color();
                }
            }
            event_bus::emit(Event::RgbEffect(effect.to_string()));
            event_bus::emit(Event::RgbColor(ENGINE.color()));
        }
    }

    pub fn set_color(&self, color: &str) {
        let _guard = self.action.lock().unwrap();
        let supports = self.state.lock().unwrap().color.is_some();
        if supports {
            self.state.lock().unwrap().color = Some(color.to_string());
            self.apply_aura();
            event_bus::emit(Event::RgbColor(ENGINE.color()));
        }
    }

    fn reload(&self) {
        let t0 = Instant::now();
        info!(target: LOG, "Looking for devices");
        tabbed(|| {
            start_engine();
            self.apply_aura();
        });
        info!(target: LOG, "Reloaded after {} seconds", elapsed_secs(t0));
    }

    fn apply_aura(&self) {
        info!(target: LOG, "Applying aura settings");
        let t0 = Instant::now();
        tabbed(|| {
            let (effect, temporal, brightness, color) = {
                let s = self.state.lock().unwrap();
                (s.effect.clone(), s.temporal, s.brightness, s.color.clone())
            };
            ENGINE.apply_effect(&effect, percentage(brightness), color.as_deref());
            configuration::update(|c| {
                c.aura.brightness = brightness;
                if !temporal {
                    c.aura.last_effect = Some(effect.clone());
                }
                if let Some(color) = &color {
                    c.aura.config.insert(effect.clone(), EffectConfig { color: color.clone() });
                }
            });
        });
        info!(target: LOG, "Aura applied after {} seconds", elapsed_secs(t0));
    }

    pub fn increase_brightness(&self) -> RgbBrightness {
        let next = self.current_brightness().next();
        self.set_brightness(next);
        next
    }

    pub fn decrease_brightness(&self) -> RgbBrightness {
        let next = self.current_brightness().previous();
        self.set_brightness(next);
        next
    }

    pub fn next_effect(&self) -> String {
        let list = self.available_effects();
        let current = self.current_effect();
        let idx = list.iter().position(|e| *e == current).map(|i| (i + 1) % list.len()).unwrap_or(0);
        let next = list[idx].clone();
        self.set_effect(&next, false);
        next
    }
}
