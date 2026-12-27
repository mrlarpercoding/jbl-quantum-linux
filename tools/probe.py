#!/usr/bin/env python3
"""Live verification probe for the JBL Quantum 610 HIDV1 wire protocol.

Reads every mapped feature report (GET) and optionally round-trips a SET,
then listens for interrupt IN notifications. No dependencies (ctypes/fcntl).

Usage:
  probe.py [device] [--set-roundtrip] [--listen SECS]
"""
import ctypes
import fcntl
import os
import select
import sys
import time

IOC_WRITE, IOC_READ = 1, 2


def ioc(direction, typ, nr, size):
    return (direction << 30) | (ord(typ) << 8) | nr | (size << 16)


HIDIOCSFEATURE = lambda size: ioc(IOC_WRITE | IOC_READ, "H", 0x06, size)
HIDIOCGFEATURE = lambda size: ioc(IOC_WRITE | IOC_READ, "H", 0x07, size)

# (name, payload size) — payload sizes from the 491-byte report descriptor
FEATURES = {
    0x49: ("Battery level", 1),
    0x50: ("Hardware version", 2),
    0x51: ("Firmware version", 12),
    0x4A: ("Lighting state", 1),
    0x5C: ("Sidetone level", 1),
    0x67: ("Microphone mute", 1),
    0x62: ("Game/chat balance", 1),
    0x68: ("Wireless connection", 1),
    0x75: ("Standby timer", 1),
}


def get_feature(fd, report_id, payload_len):
    size = 1 + payload_len
    buf = bytearray(size)
    buf[0] = report_id
    res = fcntl.ioctl(fd, HIDIOCGFEATURE(size), buf)
    return bytes(res)


def set_feature(fd, report_id, payload):
    size = 1 + len(payload)
    buf = bytearray(size)
    buf[0] = report_id
    buf[1:1 + len(payload)] = payload
    fcntl.ioctl(fd, HIDIOCSFEATURE(size), buf)


def parse(name, rid, data):
    payload = data[1:]
    out = f"  0x{rid:02X} {name:<20} raw={payload.hex(' ')}"
    if rid == 0x49 and len(payload) >= 1:
        out += f"  -> battery {payload[0]}%"
    elif rid == 0x50 and len(payload) >= 2:
        out += f"  -> HW v{payload[1]}.{payload[0]}"
    elif rid == 0x51 and len(payload) >= 6:
        b = payload
        out += (f"  -> IC1 v{b[2]}.{b[1]}.{b[0]}"
                f"  IC2 v{b[5]}.{b[4]}.{b[3]}")
    return out


def main():
    args = sys.argv[1:]
    device = "/dev/hidraw6"
    listen_secs = 3.0
    set_roundtrip = "--set-roundtrip" in args
    pos = [a for a in args if not a.startswith("--")]
    if "--listen" in args:
        idx = args.index("--listen")
        listen_secs = float(args[idx + 1])
        pos = [a for i, a in enumerate(args)
               if not a.startswith("--") and i != idx + 1]
    if pos:
        device = pos[0]

    fd = os.open(device, os.O_RDWR | os.O_NONBLOCK)
    try:
        print(f"== {device}: GET feature reports")
        values = {}
        for rid, (name, plen) in sorted(FEATURES.items()):
            try:
                data = get_feature(fd, rid, plen)
                values[rid] = data
                print(parse(name, rid, data))
            except OSError as e:
                print(f"  0x{rid:02X} {name:<20} ERROR {e}")

        if set_roundtrip and 0x5C in values:
            lvl = values[0x5C][1:2]
            print(f"\n== SET round-trip: sidetone 0x5D = {lvl.hex()} (same value)")
            set_feature(fd, 0x5D, lvl)
            time.sleep(0.1)
            back = get_feature(fd, 0x5C, 1)
            print(f"   read-back 0x5C = {back.hex(' ')}  "
                  f"{'OK' if back[1:2] == lvl else 'MISMATCH'}")

        print(f"\n== Listening for interrupt IN notifications ({listen_secs}s)")
        deadline = time.time() + listen_secs
        while time.time() < deadline:
            r, _, _ = select.select([fd], [], [], 0.2)
            if not r:
                continue
            try:
                data = os.read(fd, 64)
            except BlockingIOError:
                continue
            if data:
                rid = data[0]
                print(f"  notify id=0x{rid:02X} payload={data[1:].hex(' ')}")
    finally:
        os.close(fd)


if __name__ == "__main__":
    main()