//! hidraw backend: feature GET/SET, output writes, interrupt-IN events.
//! Port of the C++ reference implementation (src/hid_backend.cpp).

use std::ffi::CString;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::io::RawFd;
use std::path::{Path, PathBuf};

use crate::protocol::{PID610, PID910};

// ---- Linux _IOC encoding (uapi/asm-generic/ioctl.h) ----
const IOC_NRBITS: u64 = 8;
const IOC_TYPEBITS: u64 = 8;
const IOC_SIZEBITS: u64 = 14;
const IOC_NRSHIFT: u64 = 0;
const IOC_TYPESHIFT: u64 = IOC_NRBITS + IOC_NRSHIFT; // 8
const IOC_SIZESHIFT: u64 = IOC_TYPESHIFT + IOC_TYPEBITS; // 16
const IOC_DIRSHIFT: u64 = IOC_SIZESHIFT + IOC_SIZEBITS; // 30
const IOC_READ: u64 = 2;
const IOC_WRITE: u64 = 1;

#[inline]
const fn ioc(dir: u64, ty: u8, nr: u64, size: usize) -> u64 {
    (dir << IOC_DIRSHIFT)
        | ((ty as u64) << IOC_TYPESHIFT)
        | ((nr & ((1u64 << IOC_NRBITS) - 1)) << IOC_NRSHIFT)
        | ((size as u64 & ((1u64 << IOC_SIZEBITS) - 1)) << IOC_SIZESHIFT)
}

// Per uapi/linux/hidraw.h both feature ioctls are _IOWR (dir = WRITE|READ = 3):
//   HIDIOCSFEATURE(len) = _IOWR('H', 0x06, len)
//   HIDIOCGFEATURE(len) = _IOWR('H', 0x07, len)
// Verified live against the Quantum610 dongle (tools/probe.py).

/// _IOWR('H', 0x06, len) — feature SET.
#[inline]
fn hidiocsetfeature(len: usize) -> u64 {
    ioc(IOC_READ | IOC_WRITE, b'H', 0x06, len)
}

/// _IOWR('H', 0x07, len) — feature GET.
#[inline]
fn hidiogetfeature(len: usize) -> u64 {
    ioc(IOC_READ | IOC_WRITE, b'H', 0x07, len)
}

/// Match a hidraw node via /sys/class/hidraw/hidrawN/device/uevent
/// (HID_ID=bus:vid:pid, zero-padded 8-hex fields). Bus-independent.
fn find_node(vid: u16, pid: u16) -> Option<PathBuf> {
    for i in 0..128u32 {
        let ue_path = format!("/sys/class/hidraw/hidraw{i}/device/uevent");
        let Ok(content) = fs::read_to_string(&ue_path) else {
            continue;
        };
        for line in content.lines() {
            let Some(v) = line.strip_prefix("HID_ID=") else {
                continue;
            };
            let mut parts = v.split(':');
            let _bus = parts.next();
            let (Some(vs), Some(ps)) = (parts.next(), parts.next()) else {
                continue;
            };
            let f_vid = u32::from_str_radix(vs, 16).unwrap_or(u32::MAX);
            let f_pid = u32::from_str_radix(ps, 16).unwrap_or(u32::MAX);
            if f_vid == vid as u32 && f_pid == pid as u32 {
                return Some(PathBuf::from(format!("/dev/hidraw{i}")));
            }
        }
    }
    None
}

pub struct HidBackend {
    fd: RawFd,
    path: PathBuf,
}

impl HidBackend {
    /// Open by VID/PID. `pid == 0` tries PID610 then PID910 (Quantum610/910 share
    /// the same feature surface; the dongle reports one or the other).
    pub fn open(vid: u16, pid: u16) -> io::Result<Self> {
        let path = match find_node(vid, pid) {
            Some(p) => p,
            None if pid == 0 => find_node(vid, PID610)
                .or_else(|| find_node(vid, PID910))
                .ok_or_else(not_found)?,
            None => return Err(not_found()),
        };
        let c_path = CString::new(path.as_os_str().as_bytes())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "path with NUL"))?;
        // SAFETY: libc::open with valid C string and flags.
        let fd = unsafe { libc::open(c_path.as_ptr(), libc::O_RDWR | libc::O_CLOEXEC) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { fd, path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn is_open(&self) -> bool {
        self.fd >= 0
    }

    /// Feature GET. Payload excludes report id. Returns None on error, or when
    /// the device echoed a different report id (unimplemented IDs return the
    /// previous implemented report, so the echoed id MUST be validated).
    pub fn feature_get(&self, rid: u8, payload_len: usize) -> Option<Vec<u8>> {
        if self.fd < 0 {
            return None;
        }
        let total = payload_len + 1;
        let mut buf = vec![0u8; total];
        buf[0] = rid;
        // SAFETY: buf is a valid mutable pointer of `total` bytes; ioctl writes into it.
        let rc = unsafe { libc::ioctl(self.fd, hidiogetfeature(total), buf.as_mut_ptr()) };
        if rc < 0 {
            return None;
        }
        if buf[0] != rid {
            return None;
        }
        Some(buf[1..].to_vec())
    }

    /// Feature SET. payload excludes report id (prepended here).
    pub fn feature_set(&self, rid: u8, payload: &[u8]) -> bool {
        if self.fd < 0 {
            return false;
        }
        let mut buf = Vec::with_capacity(payload.len() + 1);
        buf.push(rid);
        buf.extend_from_slice(payload);
        // SAFETY: buf is a valid pointer of buf.len() bytes.
        let rc = unsafe { libc::ioctl(self.fd, hidiocsetfeature(buf.len()), buf.as_ptr()) };
        rc >= 0
    }

    /// Output report via write() (e.g. boom-mic LED 0x2F).
    pub fn write_output(&self, rid: u8, payload: &[u8]) -> bool {
        if self.fd < 0 {
            return false;
        }
        let mut buf = Vec::with_capacity(payload.len() + 1);
        buf.push(rid);
        buf.extend_from_slice(payload);
        // SAFETY: buf is a valid pointer of buf.len() bytes.
        let n = unsafe { libc::write(self.fd, buf.as_ptr() as *const libc::c_void, buf.len()) };
        n == buf.len() as isize
    }

    /// Interrupt-IN event. Returns full packet [id, data...] or None on
    /// timeout/error. timeout_ms < 0 blocks.
    pub fn read_event(&self, timeout_ms: i32) -> Option<Vec<u8>> {
        if self.fd < 0 {
            return None;
        }
        if timeout_ms >= 0 {
            let mut pfd = libc::pollfd {
                fd: self.fd,
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: pfd is valid, 1 fd, finite timeout.
            let r = unsafe { libc::poll(&mut pfd, 1, timeout_ms) };
            if r <= 0 {
                return None;
            }
        }
        let mut buf = [0u8; 64];
        // SAFETY: buf is a valid mutable pointer of 64 bytes.
        let n = unsafe { libc::read(self.fd, buf.as_mut_ptr() as *mut libc::c_void, buf.len()) };
        if n <= 0 {
            return None;
        }
        Some(buf[..n as usize].to_vec())
    }
}

impl Drop for HidBackend {
    fn drop(&mut self) {
        if self.fd >= 0 {
            // SAFETY: fd owned by this struct, not closed elsewhere.
            unsafe { libc::close(self.fd) };
            self.fd = -1;
        }
    }
}

fn not_found() -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        "no JBL Quantum hidraw node found",
    )
}