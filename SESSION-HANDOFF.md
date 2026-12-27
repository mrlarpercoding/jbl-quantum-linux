# JBL Quantum for Linux — Session Handoff (resume here)

Last updated: 2026-12-26. **Status: COMPLETE & VERIFIED** — the GUI and the live PipeWire Equalizer are shipped, running, and autostarted. This file is the single source of truth to resume the work; see **§0 CURRENT STATUS** below. §1–§8 are historical planning notes (pre-completion), kept for context.
Project root: `/home/d2mi/Documents/JBL linux project/jbl-linux/`

---

## 0. CURRENT STATUS (2026-12-26) — COMPLETE & VERIFIED

The full deliverable is shipped, running, and autostarted. **This section is the authoritative resume point.**

### What ships (Rust workspace `rust/`)
- **`jbl-core`** (lib) — HID/device library, lighting, and the **generated** EQ presets (`src/eq.rs`, produced by `tools/gen_eq_presets.py` — never hand-edit). 4 unit tests pass.
- **`jbl-cli`** (bin `jbl`) — status/light/sidetone/standby/led/monitor. Verified byte-identical to the C++ oracle.
- **`jbl-gui`** (bin `jbl-gui`, deployed as `jbl-quantum`) — egui/eframe GUI + tray (tray-icon/KSNI). **JBL QuantumENGINE theme** (dark gaming panels, JBL orange `#FF4713`, RGB accents — deliberately NOT Windows 11 / Fluent). 3D-look penguin-in-headphones logo at `src/logo.png`. Key files: `src/app.rs` (theme via `jbl_visuals()` + UI tabs), `src/eq.rs` (EQ `discover()`/`apply_gains()` — hand-editable).

### Equalizer — the headline fix ("eq don't do anything")
- There is no clean HID "switch EQ" report on the Quantum610, so the EQ is **software EQ in the audio path**: a live PipeWire filter-chain.
- Node **`jbl_quantum_eq`** (Audio/Sink) with **10 chained `bq_peaking` bands** at [31, 62, 125, 250, 500, 1k, 2k, 4k, 8k, 16k] Hz. Config fragment: `~/.config/pipewire/pipewire.conf.d/jbl-quantum-eq.conf`. (Node **id** varies per PipeWire session — find it with `pw-dump | jq` by `node.name`.)
- **Per-band control (proven live):** `pw-cli set-param <id> Props '{"params":["eq_band_N:Gain",<dB>,...]}'`.
- **Routing = default-sink switch:** enable → `pactl set-default-sink jbl_quantum_eq`; disable → restore `alsa_output.usb-Harman_International_Inc_JBL_Quantum610_Wireless_0000000000000000-00.analog-stereo`.
- **Proof:** A/B recording measured **exactly 12.0 dB** for one band's Gain 0→12; the **BASS BOOST** preset was applied through the GUI's `apply_gains` path and all 10 live gains read back exact (`6,6,4,2,0,0,0,2,1,0`). Enable/disable cycle verified end-to-end.
- **Deviation from the original plan:** uses PipeWire's **built-in `bq_peaking`** biquads, NOT `lsp-plugins-lv2` (the latter needs `sudo pacman -S`). Built-in = no install, functionally equivalent 10-band peaking.
- Presets (BASS BOOST, CINEMATIC, FPS, MOBA, RPG, …) live in `jbl-core/src/eq.rs`.

### Autostart / running
- dinit user service `~/.config/dinit.d/jbl-quantum`, symlinked into `~/.config/dinit.d/umbriel-session.d/` (starts at login), plus XDG `~/.config/autostart/jbl-quantum.desktop`.
- Release binary symlinked to `/home/d2mi/.local/bin/jbl-quantum` (spaces-free path for dinit/desktop Exec).
- Window close = quit the process (Wayland: winit `set_visible` is a no-op and `is_visible()` returns `None`, so hide-to-tray is impossible; X / header Quit / tray Quit all exit).

### Final live state (as left)
- GUI **running** (started by the dinit service). EQ **enabled** (default sink = `jbl_quantum_eq`), all 10 gains **flat (0.0 dB)** — neutral default; apply presets in the GUI's Equalizer tab.

### Known limitation
- **No screenshot is possible here:** the display is headless — all DRM connectors report disconnected and the compositor exposes **no `wl_output`** (`grim` → "no wl_output"). The screenshot portal is healthy but capture never completes. Verify the theme visually once a display is attached.

### Environment gotchas (set on EVERY pw/dinit/GUI command)
- `export XDG_RUNTIME_DIR=/run/user/1000` and `export DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus` (the tool's inherited `/tmp/pwtest/run` is an empty leftover that breaks `pw-dump`/`pactl`/`dinitctl`).
- `WAYLAND_DISPLAY=wayland-0`. Fonts: DejaVu/Liberation/Noto Sans only — no emoji in GUI labels.
- Lighting FX safety: only fx `0`–`3` are safe (`4`/`5` crash firmware, `6` blanks logo + mutes audio). Never expose raw fx editing.
- dinit/PipeWire restart sequence if ever needed: `dinitctl stop pipewire-pulse; dinitctl stop wireplumber; dinitctl restart pipewire; dinitctl start wireplumber; dinitctl start pipewire-pulse`.

---

## 1. Where we are

**DONE & VERIFIED — Rust core + CLI (replaces the C++ reference).**
- Workspace: `rust/` (cargo). Members: `crates/jbl-core` (lib) + `crates/jbl-cli` (bin `jbl`).
- Builds clean. 4 unit tests pass (HSV + EQ-table shape).
- **Verified live against the Quantum610**: Rust `jbl status` output is byte-for-byte identical to the C++ `build/jbl status`.
  Live read: battery 65%, link connected, mic MUTED, game/chat 16 (full Chat), lighting on, sidetone 3, standby 6, HW 16.1, FW 1.9.2, serial HO0042-LL0010096.

**DONE — the GUI** (tray icon + control window). The `jbl-gui` crate exists and is shipped: egui/eframe + tray, JBL QuantumENGINE theme, builds clean, runs, autostarts. See **§0**.

---

## 2. File map

```
jbl-linux/
├── CMakeLists.txt, README.md            (C++ reference build)
├── docs/PROTOCOL.md                     (wire protocol — read this first)
├── src/                                 (C++ reference: main.cpp, hid_backend.*, protocol.h)
├── build/jbl                            (compiled C++ reference binary — works, use as oracle)
├── decompiled-src/JBLQuantumControl/
│   └── JBLQuantumControl.decompiled.cs  (decompiled Windows app — EQ presets live here)
├── tools/
│   ├── 99-jbl-quantum.rules             (udev rule; user installs with sudo)
│   ├── probe.py                         (live HID probe — no deps, ctypes/fcntl)
│   ├── set_test.py, verify_protocol.py  (protocol round-trip tests)
│   └── gen_eq_presets.py                (GENERATES eq.rs from the .cs — run it, don't hand-edit eq.rs)
└── rust/
    ├── Cargo.toml                       (workspace)
    └── crates/
        ├── jbl-core/src/
        │   ├── lib.rs
        │   ├── protocol.rs              (VID/PID, feature/event/output report IDs, fx effects)
        │   ├── hidraw.rs                (backend: feature GET/SET, write_output, read_event)
        │   ├── device.rs                (high-level: status(), light_*, sidetone, standby, led, events)
        │   ├── presets.rs               (lighting presets + hsv_to_rgb)
        │   └── eq.rs                    (GENERATED: 19 EQ presets, BAND_FREQS)
        └── jbl-cli/src/main.rs          (clap CLI: status/battery/version/serial/light/sidetone/standby/led/monitor)
```

---

## 3. Build / run / verify commands

```bash
cd "/home/d2mi/Documents/JBL linux project/jbl-linux/rust"
cargo build                      # debug
cargo build --release            # release (bin at target/release/jbl)
cargo test -p jbl-core           # unit tests
./target/debug/jbl status        # live device status
./target/debug/jbl --help
# Regenerate EQ data after changing the .cs or generator:
cd .. && python3 tools/gen_eq_presets.py
```

Device node: matches via `/sys/class/hidraw/hidrawN/device/uevent` `HID_ID=` (bus-independent).
Quantum610 = VID `0x0ecb` PID `0x205c`; Quantum910 = PID `0x2088`. (Node number varies — never hardcode `/dev/hidrawN`.)

---

## 4. HARD-WON FACTS (don't re-derive)

### 4a. hidraw ioctl encoding (this was a real bug, now fixed)
Per `uapi/linux/hidraw.h`, **both** feature ioctls are `_IOWR` (dir = WRITE|READ = 3):
- `HIDIOCSFEATURE(len) = _IOWR('H', 0x06, len)`  → SET, report-id nr **0x06**
- `HIDIOCGFEATURE(len) = _IOWR('H', 0x07, len)`  → GET, report-id nr **0x07**

The first Rust attempt used nr `0x06` + dir `2` for GET → every GET returned nothing (`n/a`).
Fixed in `hidraw.rs` (`hidiogetfeature` = nr 0x07 dir 3). Confirmed by `tools/probe.py` + live device.
`_IOC` encoding: `(dir<<30) | (type<<8) | (nr & 0xff) | (size<<16)`.

### 4b. Feature report IDs (verified)
`0x49` battery · `0x4A` light state · `0x4B` light set · `0x4C` light anim · `0x4D` light keyframe ·
`0x50` HW ver · `0x51` FW ver · `0x5C` sidetone get · `0x5D` sidetone set · `0x61` serial ·
`0x62` game/chat balance · `0x67` mute · `0x68` link · `0x75` standby.
Events (interrupt-IN): `0x06` mute, `0x07` power_off, `0x08` battery, `0x09` power, `0x10` balance.
Output: `0x2F` boom-mic LED block.

### 4c. Lighting FX safety (from RE — important)
Logo key-frame effects: `0` breathing, `1` solid, `2` wave, `3` glitch are SAFE.
`4`/`5` (spin) **crash firmware**. `6` (rise) blanks logo AND mutes audio. Only use 0–3.

### 4d. EQ — the big finding
- The Windows app's EQ goes through a **closed native lib**: `SetEQSetting(uint categoryId, EqPayload, byte saveOrNot)` is a P/Invoke `extern`. The `RenderEq*Prop` classes use internal QECommon **MsgIDs** (20993+), NOT HID report IDs.
- **There is no clean HID "switch EQ preset" report to replicate.** So real, audible EQ on Linux must be **software EQ via PipeWire** applied to the headset sink.
- 19 EQ presets ARE extracted (BASS BOOST, CINEMATIC, **FPS**, MOBA, RPG, LN3 Immersion/Thrill, CS2, LOL, Valorant, PUBG, GTA 5, Apex, WoW, Tarkov, Dota 2, Overwatch 2, Fortnite, FLAT) — each 10 bands at [31,62,125,250,500,1k,2k,4k,8k,16k] Hz, gains in dB. They live in `jbl-core/src/eq.rs` (generated).
- **"FPS mode" = the `FPS` EQ preset** (one of the game profiles).

---

## 5. Environment findings (for the GUI/tray)

- Desktop: **Noctalia** (Quickshell-based), `XDG_CURRENT_DESKTOP=umbriel`, **Wayland** (`wayland-0`), XWayland `:1` also up.
- **SNI tray WILL work**: a live `org.kde.StatusNotifierWatcher` is on the session bus (already has 2 registered items). Query with:
  `gdbus call --session --dest org.kde.StatusNotifierWatcher --object-path /StatusNotifierWatcher --method org.freedesktop.DBus.Properties.Get org.kde.StatusNotifierWatcher RegisteredStatusNotifierItems`
- **GUI/tray toolkit availability (all present):**
  - GTK3 **3.24.52** (+ `/usr/include/gtk-3.0` dev headers), GTK4 4.24.2, glib-2.0 **2.90.2**, Qt6.
  - ⇒ **Both** tray routes are viable:
    - **(A) `tray-icon` crate + GTK3** — the official `tray-icon/examples/egui.rs` pattern: egui/winit can't do tray on Linux, so spawn a thread that does `gtk::init()` + `TrayIconBuilder::build()` + `gtk::main()`. Proven, but adds the `gtk` crate + a second event loop.
    - **(B) `ksni` crate (v0.3.9)** — pure-Rust SNI (StatusNotifierItem), no GTK widgets. Needs an event-loop driver (glib or tokio). Lighter, arguably cleaner on a non-standard compositor.
  - Recommendation for tomorrow: try **(A) tray-icon+GTK3** first (official pattern, GTK3+headers confirmed). If the GTK-thread mix is flaky under Noctalia, fall back to **(B) ksni**.
- Audio: **PipeWire 1.6.12** running via **dinit user services** (`/etc/dinit.d/user/{pipewire,wireplumber,pipewire-pulse,dbus}`). Tools present: `pw-cli`, `pw-cat`, `pw-dump`, `pw-link`. `libpipewire-module-filter-chain.so` present. JBL is the default sink.
- **No EQ plugin installed** (LV2 dir has only core bundles; no LADSPA). pacman offers `lsp-plugins-lv2`, `calf`, `lsp-plugins-ladspa`, `mda` — but **sudo needs the user's password** (can't run non-interactively). User runs sudo commands in their own terminal.

---

## 6. GUI plan (next phase) — proposed

Stack: **egui/eframe** window + **tray** (route A or B above). New crate `rust/crates/jbl-gui` (bin e.g. `jbl-quantum`). Add to workspace `members`.

Tabs (mirror the Windows "Quantum Engine" settings app):
1. **Lighting** — on/off, solid color picker (RGB), stock presets (survival/dystopia/sniper/spectrum), factory, software spectrum "cycle". → uses `jbl-core` `Device::light_*` / `apply_frames` (already done).
2. **Sound** — sidetone slider (0–255), game/EQ **profile selector** (the 19 presets, "FPS mode" = FPS preset), game/chat balance if exposed. → sidetone via `Device::sidetone_set`; profiles drive the EQ backend.
3. **Equalizer** — 10-band gain sliders + curve plot, preset dropdown, per-band edit. UI only is easy; **audio backend = PipeWire filter-chain** (see §7).
4. **Info** — battery, link, mute, HW/FW, serial (from `Device::status()`).

Tray: SNI icon + menu (Show/Hide window, lighting quick-toggle, Quit). Window close should minimize-to-tray, not quit (configurable).

dinit integration (user is on dinit, NOT systemd): provide dinit + openrc + runit service/autostart units (they explicitly asked for dinit/openrc/"and more"). Autostart the GUI/tray on login (e.g. `~/.config/autostart` or a dinit user service).

---

## 7. EQ backend options (decide tomorrow)

Software EQ via PipeWire `filter-chain` on the JBL sink. Need an EQ plugin:
- **Option 1 — install a tested plugin** (least work, most robust): user runs `sudo pacman -S lsp-plugins-lv2` (or `calf`). Then a filter-chain config maps the 10 preset gains to the plugin's peaking-band params; switching preset = update params (pw-cli) or rebuild chain.
- **Option 2 — bundle our own EQ** (no sudo, self-contained): write a minimal 10-band peaking LADSPA (simpler ABI) or LV2 plugin in Rust as a cdylib, drop into `~/.ladspa`/`~/.lv2` (user dir, no root). More work + audio-testing risk.
- **Option 3 — defer EQ audio**: ship the EQ UI + presets now, wire audio later.

PipeWire filter-chain mechanics (for whoever implements): create a `libpipewire-module-filter-chain` node (capture→EQ→sink) linked before the hardware sink; set LADSPA/LV2 control params for the 10 gains. Reference: PipeWire filter-chain docs / Renancer (Rust app that does exactly this).

---

## 8. Open questions for the user (tomorrow)

1. Tray route: OK to start with **tray-icon + GTK3** (needs the `gtk` crate), or prefer pure-Rust **ksni**? (Both available.)
2. EQ audio backend: **install `lsp-plugins-lv2`** (you run the sudo), or have me **build a bundled EQ plugin** (no install), or **defer EQ audio** and ship the UI first?
3. Tray behavior: close-window = minimize-to-tray (yes/no)? Any quick actions you want in the tray menu?
4. Autostart: want the GUI to launch on login? Via dinit user service or XDG autostart?

---

## 9. Quick reference — device control that already works

```bash
jbl status                 # full status (verified == C++)
jbl light on|off|state
jbl light color 255 0 0    # solid RGB
jbl light preset survival  # survival|dystopia|sniper|spectrum
jbl light factory
jbl light cycle 0.15       # software spectrum (interval s; add duration s)
jbl sidetone 128
jbl standby 6
jbl led 1
jbl monitor 5              # interrupt-event log for 5s
```
`jbl-core::device::Device` exposes: `open()`, `status()`, `light_set/state/color`, `set_keyframe`, `set_anim`, `apply_frames`, `sidetone_set/get`, `standby_set`, `led`, `read_event`, `decode_event`, `wait_event`.