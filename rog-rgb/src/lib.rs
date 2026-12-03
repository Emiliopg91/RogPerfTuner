//! RGB lighting engine for Asus ROG and TUF devices.
//!
//! Talks to the devices directly through `hidraw` (or sysfs for the TUF laptops), without any external process or
//! library. Effects are rendered in software, so every device only needs its per-LED ("direct") mode.
//!
//! - [`engine`]: entry point, owns the devices and the running effect
//! - [`effects`]: one file per lighting effect
//! - [`device`]: what an effect sees of a device, plus the thread writing its frames
//! - [`catalog`]: every supported device and how to recognize it
//! - [`drivers`]: one file per protocol
//! - [`hid`]: `hidraw` access
//! - [`data`]: LED layouts
//!
//! The protocols and the layouts come from [OpenRGB](https://openrgb.org) (GPL-2.0-or-later).

pub mod catalog;
pub mod color;
mod data;
pub mod device;
mod drivers;
pub mod effects;
pub mod engine;
mod hid;
mod utils;

pub use catalog::device_name;
pub use color::Color;
pub use engine::Engine;
