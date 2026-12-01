#!/usr/bin/env python3
"""Cargo runner for Pico 2 builds: flash an ELF with picotool, then wait for
the board's USB serial console and print the day's results and benchmark.

Used by `cargo run --bin dayN` (see .cargo/config.toml) and `./aoc.sh flash N`.
Exits once the report is complete: 0 normally, 1 after a panic or fault.

Environment:
  AOC_TIMEOUT    seconds to wait for each line of output (default 300)
  AOC_NO_FLASH   set to only watch the console of what is already running
"""

import glob
import os
import subprocess
import sys
import time

PORT_GLOB = "/dev/serial/by-id/usb-Advent_of_Code_AoC_2026_on_Pico_2_*"
# Every report from the firmware ends with a line starting with this.
END_PREFIX = "[r] "
FAILURE_PREFIX = "!!! "


def flash(elf):
    # -f: reboot a running day into BOOTSEL first; -x: start it afterwards.
    cmd = ["picotool", "load", "-u", "-v", "-x", elf, "-t", "elf", "-f"]
    if subprocess.run(cmd).returncode != 0:
        sys.exit(
            "picotool failed. If the board isn't running one of these days, "
            "hold BOOTSEL while plugging it in, then try again."
        )


def wait_for_port(timeout=15.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        ports = glob.glob(PORT_GLOB)
        if ports:
            return ports[0]
        time.sleep(0.1)
    sys.exit("The Pico's serial port didn't appear (looked for %s)." % PORT_GLOB)


def watch(port, line_timeout):
    try:
        import serial
    except ImportError:
        sys.exit("pyserial is needed: pip install pyserial (or apt install python3-serial)")

    # The port can appear a moment before it can be opened.
    for attempt in range(50):
        try:
            # Opening the port asserts DTR, which starts the run.
            con = serial.Serial(port, timeout=line_timeout)
            break
        except serial.SerialException:
            if attempt == 49:
                raise
            time.sleep(0.1)

    failed = False
    with con:
        while True:
            raw = con.readline()
            if not raw:
                sys.exit("No output for %ds; giving up (set AOC_TIMEOUT to wait longer)." % line_timeout)
            line = raw.decode("utf-8", "replace").rstrip("\r\n")
            if line.startswith(END_PREFIX):
                break
            if line.startswith(FAILURE_PREFIX):
                failed = True
            print(line, flush=True)
    return 1 if failed else 0


def main():
    line_timeout = int(os.environ.get("AOC_TIMEOUT", "300"))
    if not os.environ.get("AOC_NO_FLASH"):
        if len(sys.argv) < 2:
            sys.exit("usage: pico_run.py <elf>")
        flash(sys.argv[1])
    port = wait_for_port()
    sys.exit(watch(port, line_timeout))


if __name__ == "__main__":
    main()
