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

| Phase | Item | State |
|-------|------|-------|
| ✅ | REA toolchain installed, Ghidra + decompilers configured | done |
| ✅ | Installer unpacked, 479 app files + decompiled C# saved | done |
| ✅ | HID report descriptor + wire protocol mapped (battery, versions, mic mute, sidetone, game/chat, wireless, standby, lighting state, reboot, factory reset) | done — see `docs/PROTOCOL.md` |
| ✅ | Project skeleton saved to Documents | done |
| ⬜ | Live verification probe against the Q610 dongle | next |
| ⬜ | C++ CLI (hidapi): status / battery / mic mute / sidetone / lighting | pending |
| ⬜ | Rust rewrite of the CLI | pending |
| ⬜ | EQ (render/capture) + mic DSP via `RCDevice` path | phase 2 |
| ⬜ | Full lighting (animations/keyframes), FOTA | phase 2 |

## Layout

```
jbl-linux/
├── docs/
│   ├── PROTOCOL.md                 ← the RE findings (wire IDs, payloads, PID table)
│   └── q610_report_descriptor.*    ← raw descriptor + hex dump
├── tools/
│   └── q610_report_descriptor.bin
├── src/                            ← C++ app (built next), then Rust rewrite
├── decompiled-src/                 ← decompiled C# from QuantumENGINE 2.9.4 (31 MB)
└── extracted/                      ← app binaries/XML/bins from installer (300 MB)
```

## Build (planned)

C++ first (fast to validate the wire protocol), then the Rust rewrite:

```sh
# C++
cd src && cmake -B build && cmake --build build
# Rust (after port)
cargo build --release
```

Requires `libusb`/`hidapi` and a JDK ≥ 25 + Ghidra 12.x only if re-decompiling.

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