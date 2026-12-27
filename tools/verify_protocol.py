#!/usr/bin/env python3
"""Validate the JBL Quantum610 HID control path over hidraw with CORRECT ioctls.

HIDIOCGFEATURE(len) = _IOC(WRITE|READ,'H',0x07,len)   (GET feature report)
HIDIOCSFEATURE(len) = _IOC(WRITE|READ,'H',0x06,len)   (SET feature report)
Buffer layout: data[0] = report ID, data[1:] = payload. Exact payload+1 length.
Ref: Tymon3310/jbl-quantum-linux docs/QUANTUM610_PACKETS.md (verified live).
"""
import fcntl, os, glob, sys

VID, PID = 0x0ECB, 0x205C

def _ioc(direction, typ, nr, size):
    return (direction << 30) | (ord(typ) << 8) | nr | (size << 16)

_IOC_WRITE, _IOC_READ = 0x1, 0x2
def HIDIOCGFEATURE(n): return _ioc(_IOC_WRITE | _IOC_READ, 'H', 0x07, n)
def HIDIOCSFEATURE(n): return _ioc(_IOC_WRITE | _IOC_READ, 'H', 0x06, n)

def _uevent_ids(path):
    import re
    try:
        m = re.search(r"^HID_ID=([0-9A-Fa-f]{4}):([0-9A-Fa-f]{8}):([0-9A-Fa-f]{8})$",
                      open(path).read(), re.M)
    except Exception:
        return None
    if not m:
        return None
    return int(m.group(2), 16), int(m.group(3), 16)

def find_hidraw():
    # Reliable: match via /sys/class/hidraw HID_ID uevent (bus-independent).
    for h in sorted(glob.glob("/sys/class/hidraw/hidraw*")):
        ids = _uevent_ids(os.path.join(h, "device", "uevent"))
        if ids and ids == (VID, PID):
            return "/dev/" + os.path.basename(h)
    return None

def feat_get(fd, rid, length):
    buf = bytearray(length)
    buf[0] = rid
    try:
        fcntl.ioctl(fd, HIDIOCGFEATURE(length), buf, True)
    except OSError as e:
        return None, f"ioctl error {e.errno}: {e.strerror}"
    return bytes(buf), None

def feat_set(fd, rid, payload):
    buf = bytearray([rid]) + bytearray(payload)
    try:
        fcntl.ioctl(fd, HIDIOCSFEATURE(len(buf)), buf, True)
    except OSError as e:
        return False, f"ioctl error {e.errno}: {e.strerror}"
    return True, None

def main():
    path = find_hidraw()
    if not path:
        print("device not found"); return 1
    st = os.stat(path)
    print(f"hidraw: {path}  mode={oct(st.st_mode & 0o777)} uid={st.st_uid} writable={os.access(path, os.W_OK)}")
    if not os.access(path, os.R_OK):
        print("NOT readable - need udev rule or sudo"); return 2
    fd = os.open(path, os.O_RDWR | os.O_NONBLOCK)
    try:
        # (rid, length, label)
        reads = [
            (0x49, 2,  "battery %"),
            (0x67, 2,  "mic mute (01=unmuted)"),
            (0x68, 2,  "link (01=connected)"),
            (0x4A, 2,  "lighting state"),
            (0x50, 3,  "HW version"),
            (0x61, 17, "serial"),
            (0x62, 2,  "game/chat balance"),
            (0x75, 2,  "standby timer"),
        ]
        print("\n=== FEATURE GET (validated: first byte must == requested ID) ===")
        ok = 0
        for rid, ln, label in reads:
            data, err = feat_get(fd, rid, ln)
            if err:
                print(f"  GET 0x{rid:02X} [{label}]: ERROR {err}")
                continue
            valid = data[0] == rid
            ok += valid
            hx = " ".join(f"{b:02x}" for b in data)
            note = "" if valid else "  <-- FALLBACK/MISMATCH"
            print(f"  GET 0x{rid:02X} [{label}]: {hx}{note}")
        print(f"\n  {ok}/{len(reads)} reports validated (first-byte match)")

        # reversible lighting on/off round-trip (the definitive host->device proof)
        print("\n=== FEATURE SET round-trip: lighting 0x4B off -> on (reversible) ===")
        before, _ = feat_get(fd, 0x4A, 2)
        print(f"  state before: {before and ' '.join(f'{b:02x}' for b in before)}")
        s1, e1 = feat_set(fd, 0x4B, bytes([0]))   # off
        print(f"  SET 0x4B off: {'OK' if s1 else e1}")
        after_off, _ = feat_get(fd, 0x4A, 2)
        print(f"  state after off: {after_off and ' '.join(f'{b:02x}' for b in after_off)}")
        s2, e2 = feat_set(fd, 0x4B, bytes([1]))   # on (restore)
        print(f"  SET 0x4B on:  {'OK' if s2 else e2}")
        after_on, _ = feat_get(fd, 0x4A, 2)
        print(f"  state after on:  {after_on and ' '.join(f'{b:02x}' for b in after_on)}")
    finally:
        os.close(fd)
    return 0

if __name__ == "__main__":
    raise SystemExit(main())