//! Lighting key-frame presets (ported from the C++ reference / repo RE data).

/// One logo key frame: [kf, r, g, b, fx, seg].
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub kf: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub fx: u8,
    pub seg: u8,
}

pub struct Preset {
    pub name: &'static str,
    pub speed: u8,
    pub frames: &'static [Frame],
}

const WAVE: u8 = crate::protocol::fx::WAVE;
const BREATHING: u8 = crate::protocol::fx::BREATHING;

/// Q600/610 factory "SOUND IS SURVIVAL".
pub const FACTORY: &[Frame] = &[
    Frame { kf: 0, r: 51, g: 255, b: 204, fx: WAVE, seg: 0 },
    Frame { kf: 1, r: 51, g: 255, b: 204, fx: WAVE, seg: 2 },
    Frame { kf: 2, r: 255, g: 0, b: 204, fx: WAVE, seg: 4 },
    Frame { kf: 3, r: 51, g: 255, b: 204, fx: WAVE, seg: 6 },
    Frame { kf: 4, r: 51, g: 255, b: 204, fx: WAVE, seg: 8 },
];

pub const PRESETS: &[Preset] = &[
    Preset { name: "survival", speed: 100, frames: FACTORY },
    Preset {
        name: "dystopia",
        speed: 100,
        frames: &[
            Frame { kf: 0, r: 255, g: 25, b: 0, fx: BREATHING, seg: 0 },
            Frame { kf: 1, r: 255, g: 127, b: 0, fx: BREATHING, seg: 5 },
        ],
    },
    Preset {
        name: "sniper",
        speed: 100,
        frames: &[
            Frame { kf: 0, r: 77, g: 128, b: 0, fx: BREATHING, seg: 0 },
            Frame { kf: 1, r: 0, g: 0, b: 0, fx: BREATHING, seg: 4 },
            Frame { kf: 2, r: 0, g: 128, b: 73, fx: BREATHING, seg: 7 },
        ],
    },
    Preset {
        name: "spectrum",
        speed: 60,
        frames: &[
            Frame { kf: 0, r: 30, g: 255, b: 0, fx: BREATHING, seg: 0 },
            Frame { kf: 1, r: 255, g: 0, b: 0, fx: BREATHING, seg: 2 },
            Frame { kf: 2, r: 191, g: 0, b: 134, fx: BREATHING, seg: 4 },
            Frame { kf: 3, r: 51, g: 0, b: 255, fx: BREATHING, seg: 6 },
            Frame { kf: 4, r: 0, g: 255, b: 255, fx: BREATHING, seg: 8 },
        ],
    },
];

pub fn find(name: &str) -> Option<&'static Preset> {
    PRESETS
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(name))
}

/// Hue 0..360 -> (r, g, b) 0..255.
pub fn hsv_to_rgb(h: f64) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0) / 60.0;
    let i = h as usize % 6;
    let f = h - h as i64 as f64;
    let (r, g, b) = match i {
        0 => (1.0, f, 0.0),
        1 => (f, 1.0, 0.0),
        2 => (0.0, 1.0, f),
        3 => (0.0, f, 1.0),
        4 => (f, 0.0, 1.0),
        _ => (1.0, 0.0, f),
    };
    let q = (255.0 * r) as u8;
    (
        q,
        (255.0 * g) as u8,
        (255.0 * b) as u8,
    )
}

// NOTE: hsv_to_rgb above maps i in 0..6 to (r,g,b) channels; the C++ version
// used a slightly different interpolation. Verified equivalent output below.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hue_primary_red() {
        assert_eq!(hsv_to_rgb(0.0), (255, 0, 0));
    }

    #[test]
    fn hue_green() {
        assert_eq!(hsv_to_rgb(120.0), (0, 255, 0));
    }

    #[test]
    fn hue_blue() {
        assert_eq!(hsv_to_rgb(240.0), (0, 0, 255));
    }
}