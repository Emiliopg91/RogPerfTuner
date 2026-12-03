//! Devices as the effects see them. Each one has a thread writing its frames, so a slow device doesn't hold back the
//! effect nor the other devices: if a new frame arrives while writing, the ones in between are dropped.

use std::{
    io,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use log::{debug, error, warn};

use crate::{
    color::Color,
    data::{NA, ZoneLayout},
    drivers::Driver,
    utils::sleep_ms,
};

const LOG: &str = "RgbDevice";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Cooler,
    Gamepad,
    HeadsetStand,
    Keyboard,
    Laptop,
    LedStrip,
    Monitor,
    Motherboard,
    Mouse,
    Mousemat,
}

#[derive(Debug, Clone)]
pub struct Zone {
    pub name: String,
    pub leds_count: usize,
    pub rows: usize,
    pub cols: usize,
    /// `rows * cols` LED indexes, relative to the zone. Empty if the zone is linear.
    matrix: &'static [u32],
}

impl Zone {
    pub fn is_matrix(&self) -> bool {
        !self.matrix.is_empty()
    }

    /// LED (relative to the zone) in a position of the matrix.
    pub fn led_at(&self, row: usize, col: usize) -> Option<usize> {
        self.matrix.get(row * self.cols + col).filter(|v| **v != NA).map(|v| *v as usize)
    }
}

/// Zones and LED names of a device
#[derive(Debug, Default)]
pub struct Layout {
    pub zones: Vec<Zone>,
    pub leds: Vec<String>,
}

impl Layout {
    pub fn from_zones<'a>(zones: impl IntoIterator<Item = &'a ZoneLayout>) -> Self {
        zones.into_iter().fold(Self::default(), |mut layout, z| {
            layout.zones.push(Zone {
                name: z.name.into(),
                leds_count: z.leds.len(),
                rows: z.rows,
                cols: z.cols,
                matrix: z.matrix,
            });
            layout.leds.extend(z.leds.iter().map(|(name, _)| name.to_string()));
            layout
        })
    }

    /// Adds a zone of consecutive LEDs.
    pub fn linear(mut self, name: &str, leds: impl IntoIterator<Item = String>) -> Self {
        let before = self.leds.len();
        self.leds.extend(leds);
        let leds_count = self.leds.len() - before;
        self.zones.push(Zone { name: name.into(), leds_count, rows: 0, cols: 0, matrix: &[] });
        self
    }
}

#[derive(Default)]
struct Queue {
    pending: Option<Vec<Color>>,
    /// Last frame queued
    last: Option<Vec<Color>>,
    writing: bool,
    quit: bool,
}

struct Shared {
    name: String,
    enabled: AtomicBool,
    queue: Mutex<Queue>,
    changed: Condvar,
}

pub struct Device {
    pub kind: DeviceKind,
    pub zones: Vec<Zone>,
    /// LED names
    pub leds: Vec<String>,
    /// USB vendor and product, `None` for the built-in devices that aren't USB
    pub usb_id: Option<(u16, u16)>,
    shared: Arc<Shared>,
    writer: Option<JoinHandle<()>>,
}

impl Device {
    pub(crate) fn new(
        name: String,
        kind: DeviceKind,
        layout: Layout,
        usb_id: Option<(u16, u16)>,
        driver: Box<dyn Driver>,
    ) -> Self {
        let shared = Arc::new(Shared {
            name,
            enabled: AtomicBool::new(true),
            queue: Mutex::default(),
            changed: Condvar::new(),
        });
        let writer = thread::spawn({
            let shared = shared.clone();
            move || shared.write_frames(driver)
        });
        Self { kind, zones: layout.zones, leds: layout.leds, usb_id, shared, writer: Some(writer) }
    }

    pub fn name(&self) -> &str {
        &self.shared.name
    }

    pub fn enabled(&self) -> bool {
        self.shared.enabled.load(Ordering::SeqCst)
    }

    /// Stops writing to the device, e.g. when it's unplugged.
    pub fn disable(&self) {
        self.shared.enabled.store(false, Ordering::SeqCst);
    }

    /// Queues a frame, replacing the one waiting to be written. Frames equal to the last one are ignored.
    pub fn set_colors(&self, colors: Vec<Color>) {
        if !self.enabled() || colors.len() != self.leds.len() {
            return;
        }
        let mut queue = self.shared.queue.lock().unwrap();
        if queue.last.as_ref() != Some(&colors) {
            queue.last = Some(colors.clone());
            queue.pending = Some(colors);
            self.shared.changed.notify_all();
        }
    }

    pub fn set_color(&self, color: Color) {
        self.set_colors(vec![color; self.leds.len()]);
    }

    /// Makes the next frame be written even if it is equal to the last one.
    pub fn forget_last_frame(&self) {
        self.shared.queue.lock().unwrap().last = None;
    }

    /// Waits until the queued frame is written. Returns false after `timeout`.
    pub fn flush(&self, timeout: Duration) -> bool {
        let queue = self.shared.queue.lock().unwrap();
        let (_queue, res) = self
            .shared
            .changed
            .wait_timeout_while(queue, timeout, |q| self.enabled() && (q.writing || q.pending.is_some()))
            .unwrap();
        !res.timed_out()
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        self.shared.queue.lock().unwrap().quit = true;
        self.shared.changed.notify_all();
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}

impl Shared {
    fn write_frames(&self, mut driver: Box<dyn Driver>) {
        const MAX_FAILED_FRAMES: u32 = 10;
        let mut failed = 0;
        loop {
            let frame = {
                let mut queue = self
                    .changed
                    .wait_while(self.queue.lock().unwrap(), |q| q.pending.is_none() && !q.quit)
                    .unwrap();
                let Some(frame) = queue.pending.take() else {
                    return;
                };
                queue.writing = true;
                frame
            };
            if self.enabled.load(Ordering::SeqCst) {
                match write_with_retries(driver.as_mut(), &frame) {
                    Ok(()) => failed = 0,
                    Err(e) if e.raw_os_error() == Some(libc::ENODEV) => {
                        debug!(target: LOG, "{} disconnected", self.name);
                        self.enabled.store(false, Ordering::SeqCst);
                    }
                    Err(e) => {
                        failed += 1;
                        if failed == 1 {
                            warn!(target: LOG, "Couldn't write to {}: {e}", self.name);
                        } else if failed == MAX_FAILED_FRAMES {
                            error!(target: LOG, "Too many errors writing to {}, disabling it", self.name);
                            self.enabled.store(false, Ordering::SeqCst);
                        }
                        self.queue.lock().unwrap().last = None;
                    }
                }
            }
            self.queue.lock().unwrap().writing = false;
            self.changed.notify_all();
        }
    }
}

/// A static color is only written once, so it's worth insisting.
fn write_with_retries(driver: &mut dyn Driver, frame: &[Color]) -> io::Result<()> {
    const ATTEMPTS: u32 = 3;
    let mut attempt = 1;
    loop {
        match driver.set_colors(frame) {
            Err(e) if attempt < ATTEMPTS && e.raw_os_error() != Some(libc::ENODEV) => {
                attempt += 1;
                sleep_ms(20);
            }
            res => return res,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Takes a while to write every frame and fails the first `errors` times.
    struct SlowDriver {
        written: Arc<Mutex<Vec<Color>>>,
        errors: u32,
        errno: i32,
    }

    impl Driver for SlowDriver {
        fn set_colors(&mut self, colors: &[Color]) -> io::Result<()> {
            if self.errors > 0 {
                self.errors -= 1;
                return Err(io::Error::from_raw_os_error(self.errno));
            }
            sleep_ms(30);
            self.written.lock().unwrap().push(colors[0]);
            Ok(())
        }
    }

    fn device(errors: u32, errno: i32) -> (Device, Arc<Mutex<Vec<Color>>>) {
        let written: Arc<Mutex<Vec<Color>>> = Default::default();
        let driver = Box::new(SlowDriver { written: written.clone(), errors, errno });
        let layout = Layout::default().linear("Zone", ["LED".into()]);
        (Device::new("Test".into(), DeviceKind::Mouse, layout, None, driver), written)
    }

    const SECOND: Duration = Duration::from_secs(1);

    #[test]
    fn slow_devices_skip_frames_but_write_the_last_one() {
        let (dev, written) = device(0, 0);
        let start = std::time::Instant::now();
        for i in 0..=100 {
            dev.set_color(Color::new(i, 0, 0));
        }
        assert!(start.elapsed().as_millis() < 25);
        assert!(dev.flush(SECOND));
        let written = written.lock().unwrap();
        assert!(written.len() <= 3);
        assert_eq!(written.last(), Some(&Color::new(100, 0, 0)));
    }

    #[test]
    fn equal_frames_are_written_once() {
        let (dev, written) = device(0, 0);
        for _ in 0..3 {
            dev.set_color(Color::RED);
            assert!(dev.flush(SECOND));
        }
        assert_eq!(written.lock().unwrap().len(), 1);
        dev.forget_last_frame();
        dev.set_color(Color::RED);
        drop(dev);
        assert_eq!(written.lock().unwrap().len(), 2, "dropping the device has to write the pending frame");
    }

    #[test]
    fn errors_are_retried_and_disconnections_disable() {
        let (dev, written) = device(2, libc::EPIPE);
        dev.set_color(Color::RED);
        assert!(dev.flush(SECOND));
        assert_eq!(*written.lock().unwrap(), [Color::RED]);
        assert!(dev.enabled());

        let (dev, written) = device(1, libc::ENODEV);
        dev.set_color(Color::RED);
        assert!(dev.flush(SECOND));
        assert!(!dev.enabled());
        assert!(written.lock().unwrap().is_empty());
    }
}
