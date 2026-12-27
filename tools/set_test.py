#!/usr/bin/env python3
"""Test whether HID feature-SET reports reach the Q610 dongle.

Strategy: send a SET, then watch the interrupt-IN line for the device's
state-echo push (lighting set 0x4B -> push 0x07, mic-mute set 0x67 -> push 0x06).
An echo proves SET is processed; silence (while GET is also empty) means the
whole feature-report path is gated behind a handshake.
"""
import fcntl
import os
import select
import sys
import time

IOC = (3 << 30) | (0x48 << 8)
DEV = sys.argv[1] if len(sys.argv) > 1 else "/dev/hidraw6"


def set_feat(fd, rid, payload):
    size = 1 + len(payload)
    buf = bytearray(size)
    buf[0] = rid
    buf[1:] = payload
    try:
        fcntl.ioctl(fd, IOC | 0x06 | (size << 16), buf)
        return "ACK"
    except OSError as e:
        return f"ERR {e}"


def drain(fd, tag, secs=1.5):
    end = time.time() + secs
    pushes = []
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.15)
        if r:
            data = os.read(fd, 64)
            if data:
                pushes.append(data)
                print(f"   PUSH id=0x{data[0]:02X} {data[1:].hex(' ')}   [{tag}]", flush=True)
    return pushes


def main():
    fd = os.open(DEV, os.O_RDWR | os.O_NONBLOCK)
    try:
        print("== feature-SET reachability test", flush=True)
        # 1) lighting state set 0x4B -> expect push 0x07
        for val in (1, 0, 2):
            res = set_feat(fd, 0x4B, bytes([val]))
            print(f"SET 0x4B (lighting) = {val}  -> {res}", flush=True)
            drain(fd, f"lighting={val}")
        # 2) mic mute set 0x67 -> expect push 0x06
        for val in (1, 0):
            res = set_feat(fd, 0x67, bytes([val]))
            print(f"SET 0x67 (mic mute) = {val}  -> {res}", flush=True)
            drain(fd, f"micmute={val}")
        print("== done: any PUSH above = SET is processed by the device", flush=True)
    finally:
        os.close(fd)


if __name__ == "__main__":
    main()