//! High-level device API: status polling + all control operations.

use std::time::{Duration, Instant};

use crate::hidraw::HidBackend;
use crate::presets::Frame;
use crate::protocol::{feature, fx, event, GRP_LOGO, VID};

#[derive(Debug, Default, Clone)]
pub struct Status {
    pub battery: Option<u8>,
    pub mute: Option<u8>,
    pub link: Option<u8>,
    pub balance: Option<u8>,
    pub lighting: Option<u8>,
    pub sidetone: Option<u8>,
    pub standby: Option<u8>,
    /// (major, minor) from HW_VERSION [50 minor major].
    pub hw: Option<(u8, u8)>,
    /// (major, minor, patch) from FW_VERSION [51 ...] displayed fw[2].fw[1].fw[0].
    pub fw: Option<(u8, u8, u8)>,
    pub serial: Option<String>,
    pub path: String,
}

pub struct Device {
    be: HidBackend,
}

impl Device {
    /// Open the dongle (tries 610 then 910).
    pub fn open() -> Result<Self, std::io::Error> {
        Ok(Device {
            be: HidBackend::open(VID, 0)?,
        })
    }

    pub fn path(&self) -> &str {
        self.be.path().to_str().unwrap_or_default()
    }

    // ---- raw feature helpers ----

    pub fn set_feature(&self, rid: u8, payload: &[u8]) -> bool {
        self.be.feature_set(rid, payload)
    }

    pub fn read_event(&self, timeout_ms: i32) -> Option<Vec<u8>> {
        self.be.read_event(timeout_ms)
    }

    // ---- status ----

    pub fn status(&self) -> Status {
        let mut s = Status::default();
        s.battery = self
            .be
            .feature_get(feature::BATTERY, 1)
            .map(|v| v[0]);
        s.mute = self.be.feature_get(feature::MUTE, 1).map(|v| v[0]);
        s.link = self.be.feature_get(feature::LINK, 1).map(|v| v[0]);
        s.balance = self.be.feature_get(feature::BALANCE, 1).map(|v| v[0]);
        s.lighting = self
            .be
            .feature_get(feature::LIGHT_STATE, 1)
            .map(|v| v[0]);
        s.sidetone = self
            .be
            .feature_get(feature::SIDETONE_GET, 1)
            .map(|v| v[0]);
        s.standby = self.be.feature_get(feature::STANDBY, 1).map(|v| v[0]);
        s.hw = self
            .be
            .feature_get(feature::HW_VERSION, 2)
            .map(|v| (v[1], v[0])); // (major, minor)
        s.fw = self
            .be
            .feature_get(feature::FW_VERSION, 12)
            .map(|v| (v[2], v[1], v[0])); // (major, minor, patch)
        s.serial = self
            .be
            .feature_get(feature::SERIAL, 16)
            .map(|v| String::from_utf8_lossy(&v).trim_end_matches('\0').to_string());
        s.path = self.path().to_string();
        s
    }

    // ---- lighting ----

    pub fn light_set(&self, on: bool) -> bool {
        self.set_feature(feature::LIGHT_SET, &[on as u8])
    }

    pub fn light_state(&self) -> Option<u8> {
        self.be
            .feature_get(feature::LIGHT_STATE, 1)
            .map(|v| v[0])
    }

    pub fn set_keyframe(&self, kf: u8, r: u8, g: u8, b: u8, fx: u8, seg: u8) -> bool {
        self.set_feature(feature::LIGHT_KEYFRM, &[GRP_LOGO, kf, r, g, b, fx, seg])
    }

    /// speed is one of {25, 50, 75, 100}; count = key-frame count.
    pub fn set_anim(&self, speed: u8, count: u8) -> bool {
        self.set_feature(feature::LIGHT_ANIM, &[GRP_LOGO, speed, count])
    }

    /// Solid color on the logo (key-frame 0 + 1-frame anim).
    pub fn light_color(&self, r: u8, g: u8, b: u8) -> bool {
        self.set_keyframe(0, r, g, b, fx::SOLID, 0) && self.set_anim(100, 1)
    }

    /// off -> anim(count) -> frames -> anim -> on (repo's apply_frames).
    pub fn apply_frames(&self, speed: u8, frames: &[Frame]) {
        let _ = self.light_set(false);
        std::thread::sleep(Duration::from_millis(1000));
        self.set_anim(speed, frames.len() as u8);
        std::thread::sleep(Duration::from_millis(300));
        for f in frames {
            self.set_keyframe(f.kf, f.r, f.g, f.b, f.fx, f.seg);
            std::thread::sleep(Duration::from_millis(200));
        }
        self.set_anim(speed, frames.len() as u8);
        std::thread::sleep(Duration::from_millis(500));
        let _ = self.light_set(true);
    }

    // ---- sound / power ----

    pub fn sidetone_set(&self, level: u8) -> bool {
        self.set_feature(feature::SIDETONE_SET, &[level])
    }

    pub fn sidetone_get(&self) -> Option<u8> {
        self.be
            .feature_get(feature::SIDETONE_GET, 1)
            .map(|v| v[0])
    }

    pub fn standby_set(&self, minutes: u8) -> bool {
        self.set_feature(feature::STANDBY, &[minutes])
    }

    pub fn led(&self, on: bool) -> bool {
        self.be
            .write_output(crate::protocol::output::LED_BLOCK, &[on as u8])
    }

    // ---- events ----

    /// Decode an event packet into (id, name, value).
    pub fn decode_event(p: &[u8]) -> Option<(&'static str, Option<u8>)> {
        let id = *p.first()?;
        let v = p.get(1).copied();
        let name = match id {
            event::MUTE => "mute",
            event::POWER_OFF => "power_off",
            event::BATTERY => "battery",
            event::POWER => "power",
            event::BALANCE => "balance",
            _ => return Some(("unknown", Some(id))),
        };
        Some((name, v))
    }

    /// Block until an event arrives (or timeout), for monitors.
    pub fn wait_event(&self, timeout: Duration) -> Option<Vec<u8>> {
        let start = Instant::now();
        loop {
            if let Some(p) = self.read_event(250) {
                return Some(p);
            }
            if start.elapsed() >= timeout {
                return None;
            }
        }
    }
}