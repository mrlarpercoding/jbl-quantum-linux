# AGENTS.md — JBL Quantum Linux

Unofficial, fully vibecoded control panel for JBL Quantum 610/910 headsets on
Linux. **JBL/Harman does not support Linux** — there is no official Linux
QuantumENGINE app and no official Linux HID documentation. Everything here is
reverse-engineered from the Windows QuantumENGINE 2.9.4 installer + live
hidraw poking. Do not claim affiliation or official support anywhere.

## Layout

| Path | What |
|---|---|
| `rust/crates/jbl-core` | Protocol + hidraw backend + EQ presets (generated). Library. |
| `rust/crates/jbl-cli` | `jbl` CLI (status / battery / light / sidetone / standby / led / monitor). |
| `rust/crates/jbl-gui` | `jbl-gui` (installed as `jbl-quantum`): egui + winit tray app. |
| `packaging/` | Arch `PKGBUILD`, desktop entry, EQ example config, icon. |
| `build-pkg.sh` | Builds source tarball + `.pkg.tar.zst` via makepkg. |
| `docs/PROTOCOL.md` | Wire protocol: report IDs, payloads, PID table. Source of truth for the HID layer. |
| `tools/` | probe/verify scripts, udev rule. |
| `src/` | C++ reference implementation — protocol oracle only. The Rust workspace is the real app. |
| `extracted/`, `decompiled-src/` | Windows originals / decompiled C#. Gitignored, local only. |

## Hardware / protocol facts (do not re-derive)

- Quantum610: VID `0x0ecb` PID `0x205c`; Quantum910: PID `0x2088`.
- Commands = HID **feature reports** over hidraw EP0 (`SET_REPORT [PropID][payload]`,
  `GET_REPORT [PropID]`); notifications = interrupt IN. The dongle HID has no OUT
  endpoint. Feature ioctls are `_IOWR` (nr `0x06` SET, `0x07` GET, dir 3).
- Report IDs in `rust/crates/jbl-core/src/protocol.rs`; full table in `docs/PROTOCOL.md`.
- Mute report `0x67`: `0` = muted, non-zero = unmuted. (Was inverted in the GUI
  header/Sound tab once — keep the polarity consistent with `jbl-cli`.)
- Lighting FX **0–3 are safe only**. FX 4/5 crash firmware; FX 6 blanks the logo
  and mutes audio. Never expose raw FX editing in the GUI.
- `jbl-core/src/eq.rs` is **generated** by `tools/gen_eq_presets.py` — never
  hand-edit it; edit the generator and re-run.

## GUI constraints (hard-won, do not undo)

- Stack: eframe + winit 0.30 on Wayland. **The compositor owns window mapping:**
  winit's `set_visible()` is a no-op and `is_visible()` always returns `None` on
  Wayland (verified in winit 0.30.13 source). Hide-to-tray therefore only works
  on X11; on Wayland the process stays alive and the tray icon re-focuses.
  The "Close to tray" checkbox (`~/.config/jbl-quantum/close-to-tray`) is wired
  honestly with that limitation documented in its hover text.
- Default behaviour: X button quits. Header Quit and tray Quit always quit.
- Window: 760×600, min 640×480. Tab content is wrapped in a `ScrollArea`
  (`tab_content`) — the Equalizer tab (10 band sliders) overflows at minimum
  size; do not remove the scroll area.
- Tray backend is tray-icon `ksni` (pure D-Bus, no GTK). Do not swap it for
  GTK/libappindicator.
- Icon: `rust/crates/jbl-gui/src/logo.png` and `packaging/jbl-quantum.png` must
  stay identical (square orange Tux-with-headphones, 512×512).

## Build / test / ship

```sh
cd rust && cargo test --workspace && cargo clippy --workspace --all-targets
./build-pkg.sh                                    # Arch package
sudo pacman -U packaging/jbl-quantum-0.1.0-1-x86_64.pkg.tar.zst
```

- GUI service (dinit): `~/.config/dinit.d/jbl-quantum`, `depends-on = pipewire`,
  `restart = false`. Restart with `dinitctl restart jbl-quantum` (needs
  `XDG_RUNTIME_DIR=/run/user/1000` + `DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus`).
- Display is headless in this environment: no `wl_output`, no screenshots, no
  vision model. Do not claim visual verification — verify builds/tests only.
- `sudo` requires a password; never assume passwordless sudo.
- EQ PipeWire config is shipped as an **example** under
  `/usr/share/jbl-quantum/pipewire.conf.d/`, never auto-loaded system-wide
  (would duplicate the user's `~/.config/pipewire/pipewire.conf.d/` copy).

## Git

- Remote: `https://github.com/mrlarpercoding/jbl-quantum-linux` (public), branch
  `main`. `gh` is authenticated as `mrlarpercoding` (HTTPS). Push after every
  verified change; keep the tree clean.
