//! Lists the connected devices, their zones and their LEDs. With the name of an effect, runs it during 5 seconds.
//! Close RogPerfTuner before, so it doesn't write to the devices at the same time.
//!
//! `cargo run --example devices [-- "Rainbow wave"]`

use std::{thread::sleep, time::Duration};

struct Logger;

impl log::Log for Logger {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, r: &log::Record) {
        eprintln!("[{}] {}: {}", r.level(), r.target(), r.args());
    }
    fn flush(&self) {}
}

fn main() {
    let _ = log::set_logger(&Logger).map(|_| log::set_max_level(log::LevelFilter::Debug));
    let engine = rog_rgb::Engine::new();
    engine.start();
    for dev in engine.devices().iter() {
        println!("device {} kind={:?}", dev.name(), dev.kind);
        for zone in &dev.zones {
            print!("  zone {} leds={}", zone.name, zone.leds_count);
            if zone.is_matrix() {
                let positions: Vec<String> = (0..zone.rows)
                    .flat_map(|r| (0..zone.cols).map(move |c| (r, c)))
                    .map(|(r, c)| zone.led_at(r, c).map_or("-".into(), |v| v.to_string()))
                    .collect();
                print!(" matrix {}x{}: {}", zone.rows, zone.cols, positions.join(","));
            }
            println!();
        }
        dev.leds.iter().for_each(|led| println!("  led {led}"));
    }
    if let Some(effect) = std::env::args().nth(1) {
        engine.apply_effect(&effect, 100, None);
        sleep(Duration::from_secs(5));
        engine.stop();
    }
}
