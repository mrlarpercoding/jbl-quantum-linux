// JBL Quantum for Linux — CLI (C++ reference implementation).
// Talks to the Quantum610/910 dongle over hidraw. See docs/PROTOCOL.md.
#include "protocol.h"
#include "hid_backend.h"
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>
#include <array>
#include <thread>
#include <chrono>
#include <cmath>

using namespace jbl;

static HidBackend g_dev;

// ---------- helpers ----------
static bool open_device() {
    if (g_dev.is_open()) return true;
    if (g_dev.open(kVid, 0)) return true; // tries 610 then 910
    std::fprintf(stderr,
        "error: JBL Quantum dongle not found (0ecb:205c/2088).\n"
        "       Plug in the dongle, or fix permissions:\n"
        "         sudo install -m644 tools/99-jbl-quantum.rules /etc/udev/rules.d/\n"
        "         sudo udevadm control --reload && sudo udevadm trigger\n");
    return false;
}

static void hr(const char* title) {
    std::printf("\n\033[1m%s\033[0m\n", title);
    std::printf("────────────────────────────────────────\n");
}

// Lighting key frame: [grp, kf, r, g, b, fx, seg]
static bool set_keyframe(uint8_t kf, uint8_t r, uint8_t g, uint8_t b, Fx fx, uint8_t seg) {
    return g_dev.feature_set(kLightKeyFrm, {kGrpLogo, kf, r, g, b, static_cast<uint8_t>(fx), seg});
}
static bool set_anim(uint8_t speed, uint8_t count) {
    return g_dev.feature_set(kLightAnim, {kGrpLogo, speed, count});
}

// Port of the repo's apply_frames: off -> anim(count) -> frames -> anim -> on.
static void apply_frames(uint8_t speed, const std::vector<std::array<uint8_t,6>>& frames) {
    g_dev.feature_set(kLightSet, {0});            // off
    std::this_thread::sleep_for(std::chrono::milliseconds(1000));
    set_anim(speed, static_cast<uint8_t>(frames.size()));
    std::this_thread::sleep_for(std::chrono::milliseconds(300));
    for (auto& f : frames) {                      // {kf,r,g,b,fx,seg}
        set_keyframe(f[0], f[1], f[2], f[3], static_cast<Fx>(f[4]), f[5]);
        std::this_thread::sleep_for(std::chrono::milliseconds(200));
    }
    set_anim(speed, static_cast<uint8_t>(frames.size()));
    std::this_thread::sleep_for(std::chrono::milliseconds(500));
    g_dev.feature_set(kLightSet, {1});            // on
}

struct Frame { uint8_t kf, r, g, b, fx, seg; };
static std::vector<std::array<uint8_t,6>> to_arr(const std::vector<Frame>& v) {
    std::vector<std::array<uint8_t,6>> o;
    for (auto& f : v) o.push_back({f.kf, f.r, f.g, f.b, f.fx, f.seg});
    return o;
}

// Q600/610 factory "SOUND IS SURVIVAL" + stock presets (from RE).
static const std::vector<Frame> kFactory = {
    {0, 51,255,204, kFxWave, 0}, {1, 51,255,204, kFxWave, 2}, {2,255,  0,204, kFxWave, 4},
    {3, 51,255,204, kFxWave, 6}, {4, 51,255,204, kFxWave, 8},
};
struct Preset { const char* name; uint8_t speed; std::vector<Frame> frames; };
static const std::vector<Preset> kPresets = {
    {"survival", 100, kFactory},
    {"dystopia", 100, {{0,255, 25,  0,kFxBreathing,0},{1,255,127, 0,kFxBreathing,5}}},
    {"sniper",   100, {{0, 77,128,  0,kFxBreathing,0},{1,  0,  0, 0,kFxBreathing,4},{2,  0,128,73,kFxBreathing,7}}},
    {"spectrum",  60, {{0, 30,255,  0,kFxBreathing,0},{1,255,  0,  0,kFxBreathing,2},
                       {2,191,  0,134,kFxBreathing,4},{3, 51,  0,255,kFxBreathing,6},{4,  0,255,255,kFxBreathing,8}}},
};

static void hsv_to_rgb(double h, double& r, double& g, double& b) {
    h = std::fmod(h, 360.0) / 60.0;
    int i = static_cast<int>(h) % 6;
    double f = h - std::floor(h);
    double q = 255 * (1 - f), t = 255 * f;
    switch (i) {
        case 0: r=255; g=t;   b=0;   break;
        case 1: r=q;   g=255; b=0;   break;
        case 2: r=0;   g=255; b=t;   break;
        case 3: r=0;   g=q;   b=255; break;
        case 4: r=t;   g=0;   b=255; break;
        default:r=255; g=0;   b=q;   break;
    }
}

// ---------- subcommands ----------
static int cmd_status() {
    if (!open_device()) return 1;
    hr("JBL Quantum — status");
    if (auto b = g_dev.feature_get(kBattery, 1))
        std::printf("  Battery      : %3d%%\n", (*b)[0]);
    else std::printf("  Battery      : n/a\n");
    if (auto m = g_dev.feature_get(kMute, 1))
        std::printf("  Mic mute     : %s\n", (*m)[0] ? "unmuted" : "MUTED");
    if (auto l = g_dev.feature_get(kLink, 1))
        std::printf("  Link         : %s\n", (*l)[0] ? "connected" : "off / out of range");
    if (auto bal = g_dev.feature_get(kBalance, 1)) {
        int v = (*bal)[0];
        std::printf("  Game/Chat    : %2d  (%s)\n", v, v == 0 ? "full Game" : v == 16 ? "full Chat" : "mid");
    }
    if (auto ls = g_dev.feature_get(kLightState, 1))
        std::printf("  Lighting     : %s\n", (*ls)[0] ? "on" : "off");
    if (auto st = g_dev.feature_get(kSidetoneGet, 1))
        std::printf("  Sidetone     : %d\n", (*st)[0]);
    if (auto sb = g_dev.feature_get(kStandby, 1))
        std::printf("  Standby      : %d\n", (*sb)[0]);
    if (auto hw = g_dev.feature_get(kHwVersion, 2))
        std::printf("  HW version   : %d.%d\n", (*hw)[1], (*hw)[0]);
    if (auto fw = g_dev.feature_get(kFwVersion, 12))
        std::printf("  FW version   : %d.%d.%d\n", (*fw)[2], (*fw)[1], (*fw)[0]);
    if (auto ser = g_dev.feature_get(kSerial, 16))
        std::printf("  Serial       : %s\n", std::string(ser->begin(), ser->end()).c_str());
    std::printf("\n  device: %s\n", g_dev.path().c_str());
    return 0;
}

static int cmd_battery() {
    if (!open_device()) return 1;
    if (auto b = g_dev.feature_get(kBattery, 1)) { std::printf("%d%%\n", (*b)[0]); return 0; }
    std::fprintf(stderr, "battery read failed\n"); return 1;
}
static int cmd_version() {
    if (!open_device()) return 1;
    bool ok = false;
    if (auto hw = g_dev.feature_get(kHwVersion, 2)) { std::printf("HW: %d.%d\n", (*hw)[1], (*hw)[0]); ok = true; }
    if (auto fw = g_dev.feature_get(kFwVersion, 12)) { std::printf("FW: %d.%d.%d\n", (*fw)[2], (*fw)[1], (*fw)[0]); ok = true; }
    return ok ? 0 : 1;
}
static int cmd_serial() {
    if (!open_device()) return 1;
    if (auto s = g_dev.feature_get(kSerial, 16)) {
        std::string str(s->begin(), s->end());
        // trim trailing NULs
        while (!str.empty() && str.back() == '\0') str.pop_back();
        std::printf("%s\n", str.c_str());
        return 0;
    }
    std::fprintf(stderr, "serial read failed\n"); return 1;
}

static int cmd_light(int argc, char** argv) {
    if (!open_device()) return 1;
    if (argc < 2) {
        std::printf("usage: jbl light on|off|state\n"
                    "       jbl light color R G B\n"
                    "       jbl light preset <survival|dystopia|sniper|spectrum>\n"
                    "       jbl light cycle [interval_sec] [duration_sec]\n"
                    "       jbl light factory\n");
        return 1;
    }
    std::string sub = argv[1];
    if (sub == "on")  { std::printf("lighting on:  %s\n", g_dev.feature_set(kLightSet, {1}) ? "ok" : "FAIL"); return 0; }
    if (sub == "off") { std::printf("lighting off: %s\n", g_dev.feature_set(kLightSet, {0}) ? "ok" : "FAIL"); return 0; }
    if (sub == "state") {
        if (auto s = g_dev.feature_get(kLightState, 1))
            std::printf("state: %d (%s)\n", (*s)[0], (*s)[0] ? "on" : "off");
        return 0;
    }
    if (sub == "color" && argc >= 5) {
        int r = std::atoi(argv[2]), g = std::atoi(argv[3]), b = std::atoi(argv[4]);
        bool ok = set_keyframe(0, r, g, b, kFxSolid, 0) && set_anim(100, 1);
        std::printf("solid RGB(%d,%d,%d): %s\n", r, g, b, ok ? "ok" : "FAIL");
        return 0;
    }
    if (sub == "factory") { apply_frames(100, to_arr(kFactory)); std::printf("factory preset applied.\n"); return 0; }
    if (sub == "preset" && argc >= 3) {
        std::string name = argv[2];
        for (auto& p : kPresets) {
            if (name == p.name) {
                apply_frames(p.speed, to_arr(p.frames));
                std::printf("preset '%s' applied.\n", p.name);
                return 0;
            }
        }
        std::fprintf(stderr, "unknown preset '%s'\n", name.c_str());
        return 1;
    }
    if (sub == "cycle") {
        double interval = (argc >= 3) ? std::atof(argv[2]) : 0.15;
        double duration = (argc >= 4) ? std::atof(argv[3]) : 0.0;
        std::printf("software spectrum: SOLID hue step every %.2fs (Ctrl-C to stop).\n", interval);
        double hue = 0; auto t0 = std::chrono::steady_clock::now();
        while (true) {
            double r, g, b; hsv_to_rgb(hue, r, g, b);
            set_keyframe(0, (uint8_t)r, (uint8_t)g, (uint8_t)b, kFxSolid, 0);
            set_anim(100, 1);
            hue = std::fmod(hue + 6, 360);
            std::this_thread::sleep_for(std::chrono::milliseconds((int)(interval * 1000)));
            if (duration > 0) {
                double el = std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count();
                if (el >= duration) break;
            }
        }
        return 0;
    }
    std::fprintf(stderr, "bad light args\n");
    return 1;
}

static int cmd_simple_set(uint8_t rid, const char* label, int argc, char** argv, uint8_t lo, uint8_t hi) {
    if (!open_device()) return 1;
    if (argc < 2) { std::printf("usage: jbl %s <0..%d>\n", label, hi); return 1; }
    int v = std::atoi(argv[1]);
    if (v < lo || v > hi) { std::fprintf(stderr, "%s out of range %d..%d\n", label, lo, hi); return 1; }
    bool ok = g_dev.feature_set(rid, {(uint8_t)v});
    std::printf("%s = %d: %s\n", label, v, ok ? "ok" : "FAIL");
    return 0;
}

static int cmd_monitor(int argc, char** argv) {
    if (!open_device()) return 1;
    int seconds = (argc >= 2) ? std::atoi(argv[1]) : 0; // 0 = until Ctrl-C
    std::printf("monitoring interrupt events on %s (Ctrl-C to stop)...\n", g_dev.path().c_str());
    auto t_end = std::chrono::steady_clock::now() + std::chrono::seconds(seconds);
    while (true) {
        auto ev = g_dev.read_event(250);
        if (!ev) {
            if (seconds > 0 && std::chrono::steady_clock::now() >= t_end) break;
            continue;
        }
        const auto& p = *ev;
        std::printf("  [%02zu] id=0x%02X  %s\n", p.size(), p[0], hexdump(p.data(), p.size()).c_str());
        if (seconds > 0 && std::chrono::steady_clock::now() >= t_end) break;
    }
    return 0;
}

static void usage() {
    std::printf(
"JBL Quantum for Linux — control the Quantum610/910 dongle over hidraw.\n"
"\n"
"usage: jbl <command> [args]\n"
"\n"
"commands:\n"
"  status                 battery, mute, link, balance, lighting, versions, serial\n"
"  battery                just the battery percentage\n"
"  version                hardware + firmware version\n"
"  serial                 serial / lot string\n"
"  light on|off|state     earcup logo lighting on/off\n"
"  light color R G B      solid color (0-255 each)\n"
"  light preset <name>    survival | dystopia | sniper | spectrum\n"
"  light factory          restore stock 'SOUND IS SURVIVAL'\n"
"  light cycle [int] [dur] software rainbow (interval s, duration s; 0=forever)\n"
"  sidetone <0..255>      sidetone level (live-verified)\n"
"  standby <0..255>       standby timer (live-verified)\n"
"  led <0|1>              boom-mic LED\n"
"  monitor [seconds]      live interrupt-event log (0 = until Ctrl-C)\n"
"  help                   this text\n"
"\n"
"notes:\n"
"  * EQ is host-side on Windows (APO); on Linux use the PipeWire convolver\n"
"    (see tools/ + docs). This tool does not send dongle EQ commands.\n"
"  * spin_cw/spin_ccw effects crash the 610 firmware; 'rise' mutes audio.\n"
"    Only solid/breathing/wave/glitch are safe.\n");
}

int main(int argc, char** argv) {
    if (argc < 2) { usage(); return 1; }
    std::string cmd = argv[1];
    if (cmd == "status")   return cmd_status();
    if (cmd == "battery")  return cmd_battery();
    if (cmd == "version")  return cmd_version();
    if (cmd == "serial")   return cmd_serial();
    if (cmd == "light")    return cmd_light(argc - 1, argv + 1);
    if (cmd == "sidetone") return cmd_simple_set(kSidetoneSet, "sidetone", argc - 1, argv + 1, 0, 255);
    if (cmd == "standby")  return cmd_simple_set(kStandby, "standby", argc - 1, argv + 1, 0, 255);
    if (cmd == "led") {
        if (!open_device()) return 1;
        if (argc < 3) { std::printf("usage: jbl led <0|1>\n"); return 1; }
        int v = std::atoi(argv[2]);
        bool ok = g_dev.write_output(kOutLedBlock, {(uint8_t)(v ? 2 : 0)});
        std::printf("boom LED %s: %s\n", v ? "on" : "off", ok ? "ok" : "FAIL");
        return 0;
    }
    if (cmd == "monitor")  return cmd_monitor(argc - 1, argv + 1);
    usage();
    return cmd == "help" ? 0 : 1;
}