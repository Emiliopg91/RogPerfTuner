//! HID devices through the `hidraw` nodes of the kernel.

mod descriptor;
mod enumerate;

use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::Path,
    time::{Duration, Instant},
};

pub use enumerate::{HidInterface, interfaces};

/// What the drivers need from a HID device. Every buffer starts with the report id (0 when the device has none).
pub trait Hid: Send {
    /// Sends an output report.
    fn write(&self, report: &[u8]) -> io::Result<()>;
    /// Reads an input report. Returns 0 after `timeout`. There is no leading byte if reports aren't numbered.
    fn read(&self, buf: &mut [u8], timeout: Duration) -> io::Result<usize>;
    fn set_feature(&self, report: &[u8]) -> io::Result<()>;
    /// Reads the feature report whose id is `buf[0]`.
    fn get_feature(&self, buf: &mut [u8]) -> io::Result<usize>;

    /// Discards the pending input reports.
    fn drain(&self) {
        let mut buf = [0; 256];
        // The kernel queues up to 64 reports, so this ends even if the device never stops sending them
        for _ in 0..64 {
            if !matches!(self.read(&mut buf, Duration::ZERO), Ok(n) if n > 0) {
                break;
            }
        }
    }

    /// Sends a request and waits for the first input report accepted by `is_reply`, as devices may send
    /// unrelated ones.
    fn query(&self, request: &[u8], is_reply: &dyn Fn(&[u8]) -> bool) -> io::Result<[u8; 65]> {
        const TIMEOUT: Duration = Duration::from_millis(500);
        self.drain();
        self.write(request)?;
        let start = Instant::now();
        while let Some(left) = TIMEOUT.checked_sub(start.elapsed()) {
            let mut buf = [0; 65];
            if self.read(&mut buf, left)? > 0 && is_reply(&buf) {
                return Ok(buf);
            }
        }
        Err(io::Error::new(io::ErrorKind::TimedOut, "the device didn't answer"))
    }
}

pub struct HidRaw(File);

impl HidRaw {
    pub fn open(path: &Path) -> io::Result<Self> {
        OpenOptions::new().read(true).write(true).custom_flags(libc::O_NONBLOCK).open(path).map(Self)
    }

    /// `HIDIOCSFEATURE` (6) and `HIDIOCGFEATURE` (7): `_IOC(_IOC_WRITE | _IOC_READ, 'H', nr, len)`
    fn feature_ioctl(&self, nr: u64, buf: *mut u8, len: usize) -> io::Result<usize> {
        let request = (3 << 30) | ((len as u64) << 16) | ((b'H' as u64) << 8) | nr;
        match unsafe { libc::ioctl(self.0.as_raw_fd(), request as _, buf) } {
            n if n < 0 => Err(io::Error::last_os_error()),
            n => Ok(n as usize),
        }
    }
}

impl Hid for HidRaw {
    fn write(&self, report: &[u8]) -> io::Result<()> {
        // Each call is a report, so it can't be split
        (&self.0).write(report).map(|_| ())
    }

    fn read(&self, buf: &mut [u8], timeout: Duration) -> io::Result<usize> {
        let mut fd = libc::pollfd { fd: self.0.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        match unsafe { libc::poll(&mut fd, 1, timeout.as_millis() as i32) } {
            0 => Ok(0),
            n if n < 0 => Err(io::Error::last_os_error()),
            _ if fd.revents & (libc::POLLERR | libc::POLLHUP) != 0 => Err(io::Error::from_raw_os_error(libc::ENODEV)),
            _ => match (&self.0).read(buf) {
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(0),
                res => res,
            },
        }
    }

    fn set_feature(&self, report: &[u8]) -> io::Result<()> {
        // The kernel only reads from the buffer in this request
        self.feature_ioctl(6, report.as_ptr().cast_mut(), report.len()).map(|_| ())
    }

    fn get_feature(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.feature_ioctl(7, buf.as_mut_ptr(), buf.len())
    }
}

#[cfg(test)]
pub mod mock {
    //! Device recording what the drivers send.

    use super::*;
    use std::{
        collections::VecDeque,
        sync::{Arc, Mutex},
    };

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Sent {
        Output(Vec<u8>),
        Feature(Vec<u8>),
    }

    type Responder = dyn Fn(&[u8]) -> Option<Vec<u8>> + Send;

    /// Clones share what was sent. `responder` gives the answer to every report written or feature requested.
    #[derive(Clone)]
    pub struct MockHid {
        sent: Arc<Mutex<Vec<Sent>>>,
        input: Arc<Mutex<VecDeque<Vec<u8>>>>,
        responder: Arc<Mutex<Box<Responder>>>,
    }

    impl MockHid {
        pub fn new(responder: impl Fn(&[u8]) -> Option<Vec<u8>> + Send + 'static) -> Self {
            Self {
                sent: Default::default(),
                input: Default::default(),
                responder: Arc::new(Mutex::new(Box::new(responder))),
            }
        }

        pub fn silent() -> Self {
            Self::new(|_| None)
        }

        /// Everything sent since the last call
        pub fn take(&self) -> Vec<Sent> {
            std::mem::take(&mut self.sent.lock().unwrap())
        }
    }

    impl Hid for MockHid {
        fn write(&self, report: &[u8]) -> io::Result<()> {
            self.sent.lock().unwrap().push(Sent::Output(report.to_vec()));
            self.input.lock().unwrap().extend((self.responder.lock().unwrap())(report));
            Ok(())
        }

        fn read(&self, buf: &mut [u8], _timeout: Duration) -> io::Result<usize> {
            let Some(report) = self.input.lock().unwrap().pop_front() else {
                return Ok(0);
            };
            buf[..report.len()].copy_from_slice(&report);
            Ok(report.len())
        }

        fn set_feature(&self, report: &[u8]) -> io::Result<()> {
            self.sent.lock().unwrap().push(Sent::Feature(report.to_vec()));
            Ok(())
        }

        fn get_feature(&self, buf: &mut [u8]) -> io::Result<usize> {
            match (self.responder.lock().unwrap())(&buf[..1]) {
                Some(report) => {
                    buf[..report.len()].copy_from_slice(&report);
                    Ok(report.len())
                }
                None => Err(io::Error::from_raw_os_error(libc::EPIPE)),
            }
        }
    }
}
