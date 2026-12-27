# JBL for Linux

> **Disclaimer — read this first.**
>
> This project is **fully vibecoded**: written by an AI coding agent working
> from reverse-engineered protocol notes and live hardware poking, not by a
> human audio engineer. Expect sharp edges, half-verified behaviour, and bugs
> that only show up with a real headset plugged in.
>
> It is **unofficial and unaffiliated with JBL / Harman**. JBL does not
> support Linux — there is no official Linux QuantumENGINE app, no official
> Linux HID protocol documentation, and no indication JBL gives a fuck about
> Linux. This exists because the dongle talks HID and Linux has `hidraw`.
>
> Use at your own risk. Nothing here is a guarantee that your headset,
> firmware, or PipeWire setup won't do something weird. (Lighting FX 4/5
> crash firmware and FX 6 blanks the logo and mutes audio — the GUI only
> exposes the safe 0–3.)

Linux-native replacement for the Windows **JBL QuantumENGINE** app, built by
reverse-engineering the official software. Hardware target: **JBL Quantum 610 Wireless**
(USB dongle `0ecb:205c`), with the HIDV1 command set covering the wider Quantum family.

## Status

Current state (2026-12-27) — **shipped and working on a real Quantum 610**:

| Item | State |
|------|-------|
| HID wire protocol mapped + live-verified against the Q610 dongle | ✅ done — see `docs/PROTOCOL.md` |
| Rust core (`jbl-core`): hidraw backend, status, lighting, sidetone, standby, LED | ✅ done |
| CLI (`jbl`): status / battery / version / serial / light / sidetone / standby / led / monitor | ✅ done |
| GUI (`jbl-quantum`): egui tray app — Lighting / Sound / Equalizer / Info tabs | ✅ done |
| Equalizer: live PipeWire filter-chain, 10 bands, 19 presets | ✅ done |
| Arch package: `jbl-quantum-0.1.0-1-x86_64.pkg.tar.zst` via `build-pkg.sh` | ✅ built |
| GitHub repo | ✅ https://github.com/mrlarpercoding/jbl-quantum-linux |

Not done: firmware updates (FOTA), mic DSP, and the C++ reference in `src/` is kept only as a protocol oracle — the Rust workspace is the real app.

> Why “saved to Documents”? The project was originally created in
> `~/Documents/JBL linux project/jbl-linux/` (that is the local working copy
> on this machine). The repo above is the source of truth now — the
> Documents folder is just where the code happens to live locally.

## Layout

```
jbl-linux/
├── rust/                           ← the real app: jbl-core + jbl-cli + jbl-gui
├── packaging/                      ← PKGBUILD, desktop entry, EQ config, icon
├── build-pkg.sh                    ← build an installable Arch .pkg.tar.zst
├── docs/PROTOCOL.md                ← the RE findings (wire IDs, payloads, PID table)
├── tools/                          ← probe / verify scripts + udev rule
├── src/                            ← C++ reference implementation (protocol oracle only)
└── (extracted/, decompiled-src/ — gitignored Windows originals, local only)
```

## Build

```sh
# Rust (GUI + CLI)
cd rust && cargo build --release

# Arch package (installable .pkg.tar.zst)
./build-pkg.sh
sudo pacman -U packaging/jbl-quantum-0.1.0-1-x86_64.pkg.tar.zst

# C++ reference only
cmake -B build && cmake --build build
```

## Live hardware check

```sh
lsusb -d 0ecb:205c          # dongle present?
# find the hidraw node:
for h in /sys/class/hidraw/hidraw*; do
  grep -q '0ECB:205C' "$h/device/uevent" 2>/dev/null && echo "$h"
done
```

## Key facts (TL;DR)

- Commands = HID **feature reports**: `SET_REPORT [PropID][payload]`, `GET_REPORT [PropID]`.
- Notifications = interrupt IN `[PropID][payload]` (hidraw read).
- Q610 dongle HID has **no OUT endpoint** — everything goes over EP0 control transfers.
- Battery `0x49`, HW version `0x50`, FW version `0x51`, mic mute `0x67`,
  sidetone `0x5C`/`0x5D`, game/chat `0x62`, wireless `0x68`, lighting `0x4A`/`0x4B`,
  standby `0x75`, reboot `0x59`, factory reset `0x60`. Full table: `docs/PROTOCOL.md`.