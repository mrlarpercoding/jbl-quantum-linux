#pragma once
// JBL Quantum 610 (0ecb:205c) / 910 (0ecb:2088) HID protocol constants.
// Source of truth: decompiled JBLQuantumControl (QECommon/HIDV1*Prop.cs) +
// live-verified packet map (Tymon3310/jbl-quantum-linux docs/QUANTUM610_PACKETS.md).
#include <cstdint>
#include <cstddef>
#include <string>

namespace jbl {

constexpr uint16_t kVid      = 0x0ECB;
constexpr uint16_t kPid610   = 0x205C;
constexpr uint16_t kPid910   = 0x2088;

// ---- Feature report IDs (GET/SET via hidraw HIDIOCGFEATURE / HIDIOCSFEATURE) ----
enum Feature : uint8_t {
    kBattery      = 0x49, // GET  [49 pct]              pct 0..100
    kLightState   = 0x4A, // GET  [4a on]               on!=0
    kLightSet     = 0x4B, // SET  [4b 0|1]
    kLightAnim    = 0x4C, // SET  [4c grp speed count]  speed in {100,75,50,25}
    kLightKeyFrm  = 0x4D, // SET  [4d grp kf r g b fx seg]
    kHwVersion    = 0x50, // GET  [50 minor major]
    kFwVersion    = 0x51, // GET  [51 12B] 4x{build,minor,major}
    kSerial       = 0x61, // GET  [61 ascii 16]
    kBalance      = 0x62, // GET  [62 00=game .. 10=chat]
    kSidetoneGet  = 0x5C, // GET  [5c level]
    kSidetoneSet  = 0x5D, // SET  [5d level]            works live
    kMute         = 0x67, // GET  [67 00=muted 01=unmuted] (SET accepted, no effect: physical only)
    kLink         = 0x68, // GET  [68 01=connected 00=off]
    kStandby      = 0x75, // GET/SET [75 minutes]       works live
};

// ---- Interrupt (event) report IDs, device -> host ----
enum Event : uint8_t {
    kEvMute      = 0x06, // [06 00=muted 01=unmuted]
    kEvPowerOff  = 0x07, // single-shot sleep strobe
    kEvBattery   = 0x08, // [08 pct]
    kEvPower     = 0x09, // [09 01=on 00=off]
    kEvBalance   = 0x10, // [10 00..10] game/chat dial
    kEvVolume    = 0x02, // consumer keys (no HID traffic on 610; volume is UAC)
};

// ---- Output report (host -> device via write() to hidraw) ----
enum Output : uint8_t {
    kOutLedBlock = 0x2F, // boom-mic LED state block
};

// Logo lighting key-frame effects (kLightKeyFrm fx byte).
// SAFE (verified): 0..3. 4/5 CRASH firmware. 6 blanks logo AND mutes audio.
enum Fx : uint8_t {
    kFxBreathing = 0,
    kFxSolid     = 1,
    kFxWave      = 2,
    kFxGlitch    = 3,
    kFxSpinCw    = 4,  // TOXIC
    kFxSpinCcw   = 5,  // TOXIC
    kFxRise      = 6,  // blanks logo + mutes audio
};
constexpr uint8_t kGrpLogo = 0; // DEFAULT_LOGO (earcup logos)

// Lowercase hex of n bytes, space separated.
inline std::string hexdump(const uint8_t* p, size_t n) {
    static const char* H = "0123456789abcdef";
    std::string s;
    for (size_t i = 0; i < n; ++i) {
        if (i) s += ' ';
        s += H[p[i] >> 4];
        s += H[p[i] & 15];
    }
    return s;
}

} // namespace jbl