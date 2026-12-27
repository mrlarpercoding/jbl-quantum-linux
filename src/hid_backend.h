#pragma once
// hidraw backend for the JBL Quantum dongle. No libusb/hidapi dependency:
// plain /dev/hidraw + ioctl(feature) + read/write(interrupt/output).
// Verified live on Quantum610 (0ecb:205c), /dev/hidraw6, no root needed
// (user in `input` group, or install tools/99-jbl-quantum.rules).
#include "protocol.h"
#include <cstdint>
#include <optional>
#include <string>
#include <vector>

namespace jbl {

class HidBackend {
public:
    // Locate + open the JBL hidraw node for vid/pid. Tries the 610 then 910 PID
    // when pid==0. Returns false if no matching node or no permission.
    bool open(uint16_t vid, uint16_t pid);
    void close();
    bool is_open() const { return fd_ >= 0; }
    const std::string& path() const { return path_; }

    // Feature GET. Reads `payload_len` bytes after the report id.
    // Returns payload (id stripped) or nullopt on ioctl error / floor-fallback
    // mismatch (data[0] != rid) -- the firmware returns the previous implemented
    // report for unimplemented IDs, so we MUST validate the echoed id.
    std::optional<std::vector<uint8_t>> feature_get(uint8_t rid, size_t payload_len);

    // Feature SET. payload excludes the report id (prepended here).
    bool feature_set(uint8_t rid, const std::vector<uint8_t>& payload);

    // Output report via write() to hidraw (e.g. boom-mic LED 0x2F).
    bool write_output(uint8_t rid, const std::vector<uint8_t>& payload);

    // Interrupt-IN event. Returns full packet [id, data...] or nullopt on
    // timeout / error. timeout_ms<0 blocks.
    std::optional<std::vector<uint8_t>> read_event(int timeout_ms);

private:
    int  fd_ = -1;
    std::string path_;
    static std::string find_node(uint16_t vid, uint16_t pid);
};

} // namespace jbl