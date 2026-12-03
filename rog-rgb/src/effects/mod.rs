//! Lighting effects. Holds what every effect shares: the runner thread, the drawing context and helpers.
//! Each effect has its own file exposing `run(ctx, devices)`.

pub mod breathing_effect;
pub mod dance_floor_effect;
pub mod digital_rain_effect;
pub mod drops_effect;
pub mod gaming_effect;
pub mod rainbow_wave_effect;
pub mod spectrum_cycle_effect;
pub mod starry_night_effect;
pub mod static_effect;

use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

use log::info;

use crate::{color::Color, device::Device, utils::sleep_ms};

pub type Devices = Arc<Vec<Device>>;

/// What an effect thread gets to work with
pub struct EffectCtx {
    running: Arc<AtomicBool>,
    /// In `(0, 1]`
    brightness: f64,
    color: Option<Color>,
}

impl EffectCtx {
    pub fn running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Sleeps in slices of 100ms so a stop request is honored quickly.
    pub fn sleep(&self, seconds: f64) {
        let mut remaining = seconds * 1000.0;
        while self.running() && remaining > 0.0 {
            let nap = remaining.min(100.0);
            sleep_ms(nap as u64);
            remaining -= nap;
        }
    }

    pub fn color(&self) -> Color {
        self.color.unwrap_or(Color::RED)
    }

    pub fn set_colors(&self, dev: &Device, colors: &[Color]) {
        if self.running() {
            dev.set_colors(colors.iter().map(|c| c.scale(self.brightness)).collect());
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectKind {
    Breathing,
    DanceFloor,
    DigitalRain,
    Drops,
    Gaming,
    RainbowWave,
    SpectrumCycle,
    StarryNight,
    Static,
}

pub struct Effect {
    pub name: &'static str,
    kind: EffectKind,
    color: Mutex<Option<Color>>,
    running: Arc<AtomicBool>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Effect {
    fn new(name: &'static str, kind: EffectKind, color: Option<Color>) -> Self {
        Self {
            name,
            kind,
            color: Mutex::new(color),
            running: Arc::new(AtomicBool::new(false)),
            thread: Mutex::new(None),
        }
    }

    /// Every available effect
    pub fn all() -> Vec<Effect> {
        vec![
            Effect::new("Breathing", EffectKind::Breathing, Some(Color::RED)),
            Effect::new("Dance floor", EffectKind::DanceFloor, None),
            Effect::new("Digital rain", EffectKind::DigitalRain, Some(Color::GREEN)),
            Effect::new("Drops", EffectKind::Drops, None),
            Effect::new("Gaming", EffectKind::Gaming, None),
            Effect::new("Rainbow wave", EffectKind::RainbowWave, None),
            Effect::new("Spectrum cycle", EffectKind::SpectrumCycle, None),
            Effect::new("Starry night", EffectKind::StarryNight, None),
            Effect::new("Static", EffectKind::Static, Some(Color::RED)),
        ]
    }

    fn log_name(&self) -> String {
        let name: String = self.name.split(' ').map(capitalize).collect();
        format!("{name}Effect")
    }

    pub fn supports_color(&self) -> bool {
        self.color.lock().unwrap().is_some()
    }

    pub fn set_color(&self, hex: &str) {
        let mut c = self.color.lock().unwrap();
        if c.is_some() {
            *c = Some(Color::from_hex(hex));
        }
    }

    pub fn color(&self) -> Option<String> {
        self.color.lock().unwrap().map(|c| c.to_hex())
    }

    /// `brightness` is a percentage, 0 turns the lights off.
    pub fn start(&self, devices: Devices, brightness: u8) {
        self.stop();
        let log = self.log_name();
        if brightness == 0 {
            info!(target: log.as_str(), "Turning off RGB");
            for dev in devices.iter() {
                dev.set_color(Color::BLACK);
            }
            return;
        }
        let color = *self.color.lock().unwrap();
        match color {
            Some(c) => info!(target: log.as_str(), "Starting effect {} with {brightness}% brightness and color {}", self.name, c.to_hex().to_uppercase()),
            None => info!(target: log.as_str(), "Starting effect {} with {brightness}% brightness", self.name),
        }
        self.running.store(true, Ordering::SeqCst);
        let ctx = EffectCtx {
            running: self.running.clone(),
            brightness: brightness.min(100) as f64 / 100.0,
            color,
        };
        let kind = self.kind;
        let handle = thread::spawn(move || {
            match kind {
                EffectKind::Breathing => breathing_effect::run(&ctx, &devices),
                EffectKind::DanceFloor => dance_floor_effect::run(&ctx, &devices),
                EffectKind::DigitalRain => digital_rain_effect::run(&ctx, &devices),
                EffectKind::Drops => drops_effect::run(&ctx, &devices),
                EffectKind::Gaming => gaming_effect::run(&ctx, &devices),
                EffectKind::RainbowWave => rainbow_wave_effect::run(&ctx, &devices),
                EffectKind::SpectrumCycle => spectrum_cycle_effect::run(&ctx, &devices),
                EffectKind::StarryNight => starry_night_effect::run(&ctx, &devices),
                EffectKind::Static => static_effect::run(&ctx, &devices),
            }
            info!(target: log.as_str(), "Effect finished");
        });
        *self.thread.lock().unwrap() = Some(handle);
    }

    pub fn stop(&self) {
        if self.running.swap(false, Ordering::SeqCst) {
            info!(target: self.log_name().as_str(), "Stopping effect");
        }
        if let Some(handle) = self.thread.lock().unwrap().take() {
            let _ = handle.join();
        }
    }
}

fn capitalize(word: &str) -> String {
    let (first, rest) = word.split_at(word.chars().next().map_or(0, char::len_utf8));
    first.to_uppercase() + rest
}
