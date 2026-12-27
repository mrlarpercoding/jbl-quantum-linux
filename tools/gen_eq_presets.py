#!/usr/bin/env python3
"""Generate jbl-core/src/eq.rs from the decompiled JBLQuantumControl source.

Extracts the 10-band EQ presets from the static constructor of
EqDefaultPresets (JBLQuantumControl.decompiled.cs) and emits a Rust data table.
Run from the jbl-linux directory:  python3 tools/gen_eq_presets.py
"""
import re
import sys
from pathlib import Path

SRC = Path(__file__).resolve().parent.parent / "decompiled-src/JBLQuantumControl/JBLQuantumControl.decompiled.cs"
OUT = Path(__file__).resolve().parent.parent / "rust/crates/jbl-core/src/eq.rs"

# EqualizerBandType names seen in the decompiled data (0x01 = TYPE_PEAK).
BAND10_RE = re.compile(
    r'dataList\s*=\s*new\s+EQUALIZER_PARAMETER\[10\]\s*\{(.*?)\};',
    re.DOTALL,
)
NAME_RE = re.compile(
    r'(\w+)_RENDER_EQ_BAND10\s*=\s*new\s+EQUALIZER_PRESET_DATA\(\s*"([^"]+)",\s*"([^"]+)",\s*in\s+dataList',
)
PARAM_RE = re.compile(
    r'new\s+EQUALIZER_PARAMETER\(\s*([0-9.]+)f?\s*,\s*(-?[0-9.]+)f?\s*,\s*(-?[0-9.]+)f?\s*,\s*EqualizerBandType\.TYPE_PEAK\s*\)',
)


def main() -> int:
    text = SRC.read_text(errors="replace")

    # Find all (name, id, dataList) blocks in order.
    presets = []
    for m in NAME_RE.finditer(text):
        var, name, pid = m.group(1), m.group(2), m.group(3)
        # The dataList assigned just before this NAME_RE match.
        head = text[: m.start()]
        dm = None
        for dm in BAND10_RE.finditer(head):
            pass
        if dm is None:
            print(f"ERROR: no dataList before {name}", file=sys.stderr)
            return 1
        params = PARAM_RE.findall(dm.group(1))
        if len(params) != 10:
            print(f"ERROR: {name}: got {len(params)} bands", file=sys.stderr)
            return 1
        gains = [float(g) for _, g, _ in params]
        presets.append((name, pid, gains))

    if not presets:
        print("ERROR: no presets found", file=sys.stderr)
        return 1

    lines = []
    lines.append("//! 10-band EQ presets extracted from decompiled JBLQuantumControl.")
    lines.append("//! GENERATED FILE — do not edit by hand. Regenerate with:")
    lines.append("//!   python3 tools/gen_eq_presets.py")
    lines.append("")
    lines.append("/// Band center frequencies (Hz) for the 10-band EQ.")
    lines.append("pub const BAND_FREQS: [f32; 10] = [31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];")
    lines.append("")
    lines.append("/// One 10-band EQ preset: display name, device preset id, per-band gains in dB.")
    lines.append("pub struct EqPreset {")
    lines.append("    pub name: &'static str,")
    lines.append("    pub id: &'static str,")
    lines.append("    pub gains: [f32; 10],")
    lines.append("}")
    lines.append("")
    lines.append("pub const EQ_PRESETS: &[EqPreset] = &[")
    def fmt(x):
        s = f"{x:g}"
        if not any(c in s for c in ".eE"):
            s += ".0"
        return s

    for name, pid, gains in presets:
        g = ", ".join(fmt(x) for x in gains)
        lines.append(f'    EqPreset {{ name: "{name}", id: "{pid}", gains: [{g}] }},')
    lines.append("];")
    lines.append("")
    lines.append("pub fn find(name: &str) -> Option<&'static EqPreset> {")
    lines.append("    EQ_PRESETS")
    lines.append("        .iter()")
    lines.append("        .find(|p| p.name.eq_ignore_ascii_case(name) || p.id.eq_ignore_ascii_case(name))")
    lines.append("}")
    lines.append("")
    lines.append("#[cfg(test)]")
    lines.append("mod tests {")
    lines.append("    use super::*;")
    lines.append("")
    lines.append("    #[test]")
    lines.append("    fn all_presets_have_10_bands() {")
    lines.append("        for p in EQ_PRESETS {")
    lines.append("            assert_eq!(p.gains.len(), 10, \"{}\", p.name);")
    lines.append("        }")
    lines.append("    }")
    lines.append("}")
    lines.append("")

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines))
    print(f"wrote {OUT} ({len(presets)} presets)")
    return 0


if __name__ == "__main__":
    sys.exit(main())