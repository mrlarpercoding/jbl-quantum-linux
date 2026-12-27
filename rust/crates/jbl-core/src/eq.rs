//! 10-band EQ presets extracted from decompiled JBLQuantumControl.
//! GENERATED FILE — do not edit by hand. Regenerate with:
//!   python3 tools/gen_eq_presets.py

/// Band center frequencies (Hz) for the 10-band EQ.
pub const BAND_FREQS: [f32; 10] = [31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];

/// One 10-band EQ preset: display name, device preset id, per-band gains in dB.
pub struct EqPreset {
    pub name: &'static str,
    pub id: &'static str,
    pub gains: [f32; 10],
}

pub const EQ_PRESETS: &[EqPreset] = &[
    EqPreset { name: "BASS BOOST", id: "8b1a0603-b182-a2e8-9060-f4ee2df0fccb", gains: [6.0, 6.0, 4.0, 2.0, 0.0, 0.0, 0.0, 2.0, 1.0, 0.0] },
    EqPreset { name: "CINEMATIC", id: "b3894ee6-aa5b-70ff-425d-22e611f271f5", gains: [4.0, 3.0, 2.0, 0.0, -1.0, 1.0, 2.0, -1.0, -2.0, -2.0] },
    EqPreset { name: "FPS", id: "49f2f7fd-a212-cfdc-1ffc-221c07d8dd71", gains: [-5.0, -3.0, -1.0, 0.0, -1.0, 1.0, 4.0, 2.0, -1.0, 0.0] },
    EqPreset { name: "MOBA", id: "d1e40504-005b-f073-49a3-f6080d72d088", gains: [3.0, 4.0, 2.0, 1.0, -1.0, -1.0, 1.0, 2.0, -3.0, -3.0] },
    EqPreset { name: "RPG", id: "47108985-e643-430c-923f-8e1b3e29b3f1", gains: [3.0, 3.0, 3.0, 0.0, -2.0, -2.0, -2.0, 1.0, 2.0, -2.0] },
    EqPreset { name: "LN3 Immersion", id: "8f477efd-5ffc-98d5-4517-850ce84eaac2", gains: [4.0, 5.0, 4.0, 1.0, -3.0, -2.0, 1.0, 3.0, 1.0, -2.0] },
    EqPreset { name: "LN3 Thrill", id: "8ac09910-686c-c90a-f9d3-3d6b82ce2782", gains: [1.0, 0.0, -1.0, -5.0, 2.0, 1.0, 3.0, 4.0, 2.0, 1.0] },
    EqPreset { name: "CS2", id: "304fd324-7d29-69d1-f12c-949369e6ba31", gains: [-6.0, -4.0, -3.0, -2.0, 2.0, 3.0, 4.0, 4.0, 3.0, 0.0] },
    EqPreset { name: "LOL", id: "abd11d7b-2d57-4fe7-3a7c-8b0335b58bac", gains: [2.0, 3.0, 1.0, -3.0, -4.0, 1.0, 2.0, 4.0, 1.0, -3.0] },
    EqPreset { name: "Valorant", id: "ffe1d25d-c0f7-413c-8694-7c45e32d5c73", gains: [-3.0, 4.0, 3.0, -2.0, -1.0, 1.0, 3.0, 4.0, 1.0, -4.0] },
    EqPreset { name: "PUBG", id: "0e9d3bf5-1a6d-8c8b-3be6-855c0aca169a", gains: [-1.0, -2.0, -1.0, -1.0, 2.0, 3.0, 0.0, 5.0, 4.0, -2.0] },
    EqPreset { name: "GTA 5", id: "13c96c64-c0f1-c2f6-9761-897c402d48e9", gains: [-1.0, 1.0, 2.0, -3.0, 3.0, 4.0, 3.0, 3.0, 2.0, -2.0] },
    EqPreset { name: "Apex Legends", id: "78a6b92e-0fac-e2c1-841a-8f857a57891f", gains: [-6.0, 3.0, 2.0, -3.0, 2.0, 1.0, 2.0, 4.0, 1.0, -4.0] },
    EqPreset { name: "WoW", id: "ced8b1de-a80f-dc82-364c-e3cedd16180c", gains: [3.0, 2.0, 2.0, -1.0, -2.0, -1.0, 1.0, 3.0, -2.0, -2.0] },
    EqPreset { name: "Escape from Tarkov", id: "565567a1-470d-25c9-51de-b4ca07e90278", gains: [-4.0, 3.0, -3.0, 6.0, 3.0, 1.0, 3.0, 6.0, 2.0, 1.0] },
    EqPreset { name: "Dota 2", id: "3322d668-70d7-de2b-68a0-7ecac5403553", gains: [4.0, 3.0, 1.0, -4.0, -1.0, 3.0, 4.0, 1.0, 3.0, -4.0] },
    EqPreset { name: "Overwatch 2", id: "1dcdc22f-9317-cc22-b0c5-f941b1e9387c", gains: [2.0, 2.0, -4.0, 2.0, -6.0, 4.0, 6.0, 5.0, 2.0, -4.0] },
    EqPreset { name: "Fortnite", id: "7d3bc37c-aeb3-8030-7684-142f34373a96", gains: [-4.0, 3.0, 2.0, -3.0, -4.0, 3.0, 3.0, 4.0, 2.0, -4.0] },
    EqPreset { name: "FLAT", id: "70ed6958-5c61-d296-93ae-235891edaa6d", gains: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] },
];

pub fn find(name: &str) -> Option<&'static EqPreset> {
    EQ_PRESETS
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(name) || p.id.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_presets_have_10_bands() {
        for p in EQ_PRESETS {
            assert_eq!(p.gains.len(), 10, "{}", p.name);
        }
    }
}
