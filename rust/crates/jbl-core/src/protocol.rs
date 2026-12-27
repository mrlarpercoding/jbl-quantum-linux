//! JBL Quantum 610 (0ecb:205c) / 910 (0ecb:2088) HID protocol constants.
//!
//! Source of truth: decompiled JBLQuantumControl (QECommon/HIDV1*Prop.cs) plus
//! the live-verified packet map. All multi-byte values are little-endian on the
//! wire except where noted per-report.

pub const VID: u16 = 0x0ECB;
pub const PID610: u16 = 0x205C;
pub const PID910: u16 = 0x2088;

/// Feature report IDs (GET/SET via hidraw HIDIOCGFEATURE / HIDIOCSFEATURE).
pub mod feature {
    pub const BATTERY: u8 = 0x49; // GET  [49 pct]              pct 0..100
    pub const LIGHT_STATE: u8 = 0x4A; // GET  [4a on]               on!=0
    pub const LIGHT_SET: u8 = 0x4B; // SET  [4b 0|1]
    pub const LIGHT_ANIM: u8 = 0x4C; // SET  [4c grp speed count]  speed in {100,75,50,25}
    pub const LIGHT_KEYFRM: u8 = 0x4D; // SET  [4d grp kf r g b fx seg]
    pub const HW_VERSION: u8 = 0x50; // GET  [50 minor major]
    pub const FW_VERSION: u8 = 0x51; // GET  [51 12B] 4x{build,minor,major}
    pub const SERIAL: u8 = 0x61; // GET  [61 ascii 16]
    pub const BALANCE: u8 = 0x62; // GET  [62 00=game .. 10=chat]
    pub const SIDETONE_GET: u8 = 0x5C; // GET  [5c level]
    pub const SIDETONE_SET: u8 = 0x5D; // SET  [5d level]            works live
    pub const MUTE: u8 = 0x67; // GET  [67 00=muted 01=unmuted] (SET accepted, no effect)
    pub const LINK: u8 = 0x68; // GET  [68 01=connected 00=off]
    pub const STANDBY: u8 = 0x75; // GET/SET [75 minutes]       works live
}

/// Interrupt (event) report IDs, device -> host.
pub mod event {
    pub const MUTE: u8 = 0x06; // [06 00=muted 01=unmuted]
    pub const POWER_OFF: u8 = 0x07; // single-shot sleep strobe
    pub const BATTERY: u8 = 0x08; // [08 pct]
    pub const POWER: u8 = 0x09; // [09 01=on 00=off]
    pub const BALANCE: u8 = 0x10; // [10 00..10] game/chat dial
}

/// Output report IDs (host -> device via write()).
pub mod output {
    pub const LED_BLOCK: u8 = 0x2F; // boom-mic LED state block
}

/// Logo lighting key-frame effects. 0..3 SAFE (verified). 4/5 CRASH firmware.
/// 6 blanks the logo AND mutes audio.
pub mod fx {
    pub const BREATHING: u8 = 0;
    pub const SOLID: u8 = 1;
    pub const WAVE: u8 = 2;
    pub const GLITCH: u8 = 3;
    pub const SPIN_CW: u8 = 4; // TOXIC
    pub const SPIN_CCW: u8 = 5; // TOXIC
    pub const RISE: u8 = 6; // blanks logo + mutes audio
}

/// DEFAULT_LOGO group (earcup logos).
pub const GRP_LOGO: u8 = 0;

/// Lowercase hex of `bytes`, space separated.
pub fn hexdump(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 3);
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        s.push_str(&format!("{:02x}", b));
    }
    s
}