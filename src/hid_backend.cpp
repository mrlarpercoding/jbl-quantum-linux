#include "hid_backend.h"
#include <fcntl.h>
#include <unistd.h>
#include <poll.h>
#include <sys/ioctl.h>
#include <linux/hidraw.h>
#include <dirent.h>
#include <cstring>
#include <cstdlib>
#include <fstream>

namespace jbl {

std::string HidBackend::find_node(uint16_t vid, uint16_t pid) {
    // Match via /sys/class/hidraw/hidrawN/device/uevent HID_ID=bus:vid:pid
    // (zero-padded 8-hex fields). Bus-independent and robust to renumbering.
    for (int i = 0; i < 128; ++i) {
        const std::string base = "/sys/class/hidraw/hidraw" + std::to_string(i);
        std::ifstream ue(base + "/device/uevent");
        if (!ue) continue;
        std::string line;
        while (std::getline(ue, line)) {
            if (line.rfind("HID_ID=", 0) != 0) continue;
            const std::string v = line.substr(7);
            size_t p1 = v.find(':');
            if (p1 == std::string::npos) continue;
            size_t p2 = v.find(':', p1 + 1);
            if (p2 == std::string::npos) continue;
            uint32_t f_vid = std::strtoul(v.substr(p1 + 1, p2 - p1 - 1).c_str(), nullptr, 16);
            uint32_t f_pid = std::strtoul(v.substr(p2 + 1).c_str(), nullptr, 16);
            if (f_vid == vid && f_pid == pid)
                return "/dev/hidraw" + std::to_string(i);
        }
    }
    return {};
}

bool HidBackend::open(uint16_t vid, uint16_t pid) {
    std::string p = find_node(vid, pid);
    if (p.empty() && pid == 0) {
        // convenience: caller passed 0 -> try known PIDs
        p = find_node(vid, kPid610);
        if (p.empty()) p = find_node(vid, kPid910);
    }
    if (p.empty()) return false;
    int fd = ::open(p.c_str(), O_RDWR | O_CLOEXEC);
    if (fd < 0) return false;
    fd_ = fd;
    path_ = std::move(p);
    return true;
}

void HidBackend::close() {
    if (fd_ >= 0) { ::close(fd_); fd_ = -1; }
    path_.clear();
}

std::optional<std::vector<uint8_t>> HidBackend::feature_get(uint8_t rid, size_t payload_len) {
    if (fd_ < 0) return std::nullopt;
    const size_t total = payload_len + 1; // leading report-id byte
    std::vector<uint8_t> buf(total, 0);
    buf[0] = rid;
    if (::ioctl(fd_, HIDIOCGFEATURE(total), buf.data()) < 0)
        return std::nullopt;
    if (buf[0] != rid)
        return std::nullopt; // floor-fallback: firmware echoed a different report
    return std::vector<uint8_t>(buf.begin() + 1, buf.end());
}

bool HidBackend::feature_set(uint8_t rid, const std::vector<uint8_t>& payload) {
    if (fd_ < 0) return false;
    std::vector<uint8_t> buf;
    buf.reserve(payload.size() + 1);
    buf.push_back(rid);
    buf.insert(buf.end(), payload.begin(), payload.end());
    // This kernel's hidraw SET_REPORT returns bytes-written (>=0) on success,
    // not 0; -1 signals error. Do not require rc==0.
    return ::ioctl(fd_, HIDIOCSFEATURE(buf.size()), buf.data()) >= 0;
}

bool HidBackend::write_output(uint8_t rid, const std::vector<uint8_t>& payload) {
    if (fd_ < 0) return false;
    std::vector<uint8_t> buf;
    buf.reserve(payload.size() + 1);
    buf.push_back(rid);
    buf.insert(buf.end(), payload.begin(), payload.end());
    return ::write(fd_, buf.data(), buf.size()) == static_cast<ssize_t>(buf.size());
}

std::optional<std::vector<uint8_t>> HidBackend::read_event(int timeout_ms) {
    if (fd_ < 0) return std::nullopt;
    if (timeout_ms >= 0) {
        pollfd pfd{fd_, POLLIN, 0};
        int r = ::poll(&pfd, 1, timeout_ms);
        if (r <= 0) return std::nullopt;
    }
    uint8_t buf[64];
    ssize_t n = ::read(fd_, buf, sizeof(buf));
    if (n <= 0) return std::nullopt;
    return std::vector<uint8_t>(buf, buf + n);
}

} // namespace jbl