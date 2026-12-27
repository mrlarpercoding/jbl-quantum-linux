# JBL Quantum for Linux — Reverse-Engineering Notes

Target app: **JBL QuantumENGINE 2.9.4** (installer: `../JBL_QuantumENGINE_Installer_2.9.4_x64.exe`)
Hardware validated against: **JBL Quantum 610 Wireless** (dongle `0ecb:205c` on USB)
Sources: `../decompiled-src/` (decompiled C#), `../extracted/` (app DLLs), live USB descriptors.

## 1. Device identity

- VID `0x0ECB` (Harman International).
- Q610 **dongle** PID `0x205C` (8284) — the USB device when the 2.4 GHz dongle is plugged in.
- Q610 **headset** USB PID `0x205B` (8283) — headset on its own USB cable.
- Full product PID table: Appendix A.

## 2. USB layout (Q610 dongle)

6 interfaces (from `lsusb -v -d 0ecb:205c`):

| IF | Class | Notes |
|----|-------|-------|
| 0 | AudioControl | — |
| 1 | AudioStreaming | OUT iso EP1 (512 B) — speaker stream A |
| 2 | AudioControl | — |
| 3 | AudioStreaming | OUT iso EP2 (512 B) — speaker stream B |
| 4 | AudioStreaming | IN EP1 — microphone stream |
| 5 | **HID** | usage page **0xFF13 (65299)**, EP 0x83 interrupt **IN only, 16 B** — **no OUT endpoint** |

Report descriptor: 491 bytes → `../tools/q610_report_descriptor.bin` (+ `.hex` dump here).

Because the HID interface has **no OUT endpoint**, all commands travel as **feature reports**
over the control endpoint (EP0). The 61-byte "Output" report ID 6 declared in the descriptor
is not used by the Q610 flow.

## 3. Wire protocol (HIDV1 — legacy devices incl. Q610)

From `HIDDevice`/`HIDV1Device` (`decompiled-src/JBLQuantumControl/...HIDMessage.cs`) and
`FuncHIDV1Get/Set/Input` (`PropertyHIDV1.cs`):

- **Command (set)**: `SET_REPORT(Feature)` with buffer `[PropID][payload...]`
- **Read (get)**: `GET_REPORT(Feature)` with buffer `[PropID]` → device returns `[PropID][payload...]`
- **Notification**: interrupt IN report `[PropID][payload...]`; dispatcher keys on the first byte
- Device verified by reading feature `0x50` (`HARDWARE_INFO_COMMAND = 80`).
- Usage page must be 65299 (0xFF13) for HIDV1 products.

Linux access (hidraw, driver `hid-generic`, node e.g. `/dev/hidraw6` — find via
`/sys/class/hidraw/hidraw*/device` symlink containing `0ECB:205C`):

```
HIDIOCSFEATURE(len) = _IOC(_IOC_WRITE|_IOC_READ, 'H', 0x06, len)   /* set feature report */
HIDIOCGFEATURE(len) = _IOC(_IOC_WRITE|_IOC_READ, 'H', 0x07, len)   /* get feature report */
read()/write() on the hidraw node = interrupt IN/OUT reports
```

hidapi equivalents: `hid_send_feature_report`, `hid_get_feature_report`, `hid_read`.

## 4. Q610 command table (wire IDs)

Cross-referenced: decompiled `HIDV1*Prop` classes (GetID/SetID/InputID bytes) ↔ report descriptor.
Feature report sizes in the descriptor exclude the report-ID byte.

| ID | Function | Dir | Payload | Notes |
|------|----------|-----|---------|-------|
| `0x49` | Battery level | get | u8 percent | notify on input `0x08` (u8) |
| `0x50` | Hardware version | get | `{u8 minor, u8 major}` | feature 2 B; used in `Verify()` |
| `0x51` | Firmware version | get | `FIRMWARE_VERSION` | feature 12 B; struct = `{u8 IC1Build, IC1Minor, IC1Major, u8 IC2Build, IC2Minor, IC2Major}` (6 B; 12 B suggests two entries — verify live) |
| `0x59` | Reboot | set | command | |
| `0x5C` | Sidetone level | get | u8 (`SidetoneLevel` enum) | |
| `0x5D` | Sidetone level | set | u8 | |
| `0x60` | Factory reset | set | `FACTORY_RESET` (1 B) | |
| `0x62` | Game/chat balance | get (read-only on Q610) | u8 | notify on input `0x10` (u8) |
| `0x67` | Microphone mute state | get + set | u8 | notify on input `0x06` (u8) |
| `0x68` | Wireless connection state | get + set | u8 | notify on input `0x09` (u8) |
| `0x4A` | Lighting state | get | u8 | notify on input `0x07` (u8) |
| `0x4B` | Lighting state | set | u8 | |
| `0x4C` | Lighting animation | set (write-only) | `LIGHTING_ANIMATION` 3 B | |
| `0x4D` | Lighting keyframe | set (write-only) | `LIGHTING_KEY_FRAME` 7 B | |
| `0x75` | Standby / auto power-off | get + set | u8 | |
| `0x5A` | Lighting config/data block | set? | 16 B | TBD |
| `0x61` | Lighting config/data block | set? | 16 B | TBD |

Unmapped feature IDs (probably other products / phase 2): `0x52` (2 B), `0x53` (1 B),
`0x69` (1 B), `0x7A` (1 B), `0x7B` (1 B), `0x7C` (6 B), `0x7D` (1 B), `0x7E` (1 B);
input `0x12` (2 B).

Shared-library IDs **not** on Q610 (other products): `0x45/0x46` + input `0x02` = ANC state
(Quantum 810 etc.), `0x0B` = battery status 6 B (TWS), `0x76` + input `0x11` = polar pattern
(Quantum Stream), `0x77/0x78/0x79` = brightness/VU-meter, `0x29/0x54` = gesture control,
`0x70` = find-my-device, `0x58` = firmware-update status.

## 5. Q610 feature surface (from `ProductQ610`, QuantumServer `Q610.cs`)

16 features registered: RC wireless device create, card layout, **mic state (read/notify)**,
**game/chat balance (read)**, **sidetone (rw+notify)**, **auto power-off (rw+notify)**,
**battery (read+notify)**, function-available, **firmware version**, **factory reset**,
**lighting (HIDV1, 5 ms send interval)**, system power wake-up monitor, **wireless connection**,
render audio effects (spectrum, **HarmanX spatial**, **render EQ**, footstep AE, limiter,
nanoleaf cross-control, stream dump, playback session, game render device path),
capture audio effects (**capture EQ**, capture device, system gain, **mic DSP** — noise gate
-54/-48/-42 dB, reduction 40/60/80 % bands, capture stream dump, capture device path).

Defaults: `EqConfig-Q610.xml`, `QELimiter-Q610.xml`, `param_Q610_x64.bin`,
lighting presets = Q600 series, render EQ presets = Q910 series.

## 6. EQ path — phase 2 (not yet on the wire)

Render/capture EQ go through **`RCDevice`** (`RCCategoryID.QUANTUM_610`, QuantumServer ~137279),
not plain feature IDs. `RCDevice` protocol + `AirohaPeqLibrary`-style COFE/PEQ coefficient
generation still need RE. Preset data: `EqConfig-Q610.xml` (render bands), capture EQ presets.

## 7. Architecture notes

- **QuantumEngine (UI)** ↔ **QuantumServer** talk over QEIPC using **ushort property IDs**
  (e.g. battery Get=8203/0x200B) — these are *inter-process*, **not** wire IDs.
- Wire IDs live in `HIDV1*Prop` service constructors: `base((byte)GetID, (byte)SetID, (byte)InputID)`.
- Transports: **HIDV1** (legacy: Q350/360/400/520/600/610/650/800/810/850/910/950 family),
  **HIDV2**, **HIDV3** (usage 0xFF12), and **AirohaHidCoreLib** (new chips: Quantum ONE etc.;
  `HidD_SetOutputReport` + `AirohaPeqLibrary.dll` COFE/PEQ DSP engine; `BaseApiScheduleData`
  scheduler → 61-byte output report ID 6).
- FOTA: legacy processors → `QuantumFWUpdaterLegacy`; Q610 chip group = `CHIP_DONGLE`,
  `ProcessorType.PROCESSOR_LEGACY`, chip `USB_WIRELESS_TX` "q610_tx", `BinaryEncodeType.ENCODE_QFP`.

## 8. Where things live

| Path | What |
|------|------|
| `../decompiled-src/` | Decompiled C#: JBLQuantumControl, QuantumEngine, QuantumServer, QuantumFWUpdater |
| `../extracted/` | App binaries from installer 2.9.4 (479 files: DLLs, XML, bins) |
| `../tools/q610_report_descriptor.bin` | Raw 491-byte report descriptor (live device) |
| `docs/q610_report_descriptor.hex` | Hex dump of the same |
| Live hardware | Q610 dongle; hidraw node via `0ECB:205C` sysfs symlink |

## Appendix A — Product VID/PID table (VID 0x0ECB)

| Product | Dongle | Headset | Other |
|---------|--------|---------|-------|
| Quantum 350 | — | 0x20B2 (8370) | — |
| Quantum 360 | — | 0x2115 (8469) | — |
| Quantum 360P | — | 0x20CB (8363) | — |
| Quantum 360X | — | 0x20C5 (8357) | DFU dongle 0x2144, DFU headset 0x2146; alt 0x2142 (8514) |
| Quantum 400 | 0x1F46 V1 (8006) | 0x1F4B (8011) | V2 dongle 0x2039 (8249), Q400B 0x20EE (8430) |
| Quantum 520 | 0x219D (8589) | 0x219E (8590) | — |
| Quantum 520X | 0x21A7 (8615) | 0x21A9 (8617) | Xbox dongle 0x21AA (8618) |
| **Quantum 610** | **0x205C (8284)** | **0x205B (8283)** | — |
| Quantum 650 | 0x2125 (8485) | 0x2126 (8486) | — |
| Quantum 650X | 0x213B (8507) | 0x213D (8509) | Xbox dongle 0x213C (8508) |
| Quantum 800 | 0x1F47 V1 (8007) | 0x1F4A USB (8010) | V2 dongle 0x203E (8254), AUX 0x1F49 (8009), DFU 0x0100/0x0101 |
| Quantum 810 | 0x2069 (8297) | 0x206A (8298) | — |
| Quantum 850 | 0x2199 HID (8601), 0x219A (8602) | 0x219B (8603) | HRTF 0x219C (8604) |
| Quantum 910 | 0x20A8 (8328) | 0x20A9 (8329) | HRTF 0x20BC (8348) |
| Quantum 910P | 0x20C2 (8354) | 0x20C3 (8355) | HRTF 0x20C4 (8356) |
| Quantum 910X | 0x20BD (8349) | 0x20BE (8350) | Xbox dongle 0x20C0 (8352), HRTF 0x20BF (8351) |
| Quantum 910XB | 0x2147 (8519) | 0x2149 (8521) | Xbox dongle 0x2148 (8520), HRTF 0x214A (8522) |
| Quantum 950 | 0x2127 (8487) | 0x2128 (8488) | HRTF 0x2129 (8489) |
| Quantum 950X | — | — | 0x213E (8510), 0x2140 (8512) |
| Quantum One | 0x1F48 (8008) | — | V2 0x203A (8250), alt 0x20E2 (8386) |
| Quantum Stream | — | 0x205F (8287) | Talk 0x20CF (8367), Studio 0x20D0 (8368) |