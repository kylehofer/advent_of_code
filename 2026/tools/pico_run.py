#!/usr/bin/env python3
"""Cargo runner for Pico 2 builds: flash an ELF with picotool, then wait for
the board's USB serial console and print the day's results and benchmark.

Used by `cargo run --bin dayN` (see .cargo/config.toml) and `./aoc.sh flash N`.
Exits once the report is complete: 0 normally, 1 after a panic or fault.

Benchmark lines are shown criterion-style, with the change since the last
run of the same day (kept in target/pico-bench/<day>.json).

Environment:
  AOC_TIMEOUT    seconds to wait for each line of output (default 300)
  AOC_NO_FLASH   set to only watch the console of what is already running
"""

import glob
import json
import math
import os
import re
import subprocess
import sys
import time

PORT_GLOB = "/dev/serial/by-id/usb-Advent_of_Code_AoC_2026_on_Pico_2_*"
# Every report from the firmware ends with a line starting with this.
END_PREFIX = "[r] "
FAILURE_PREFIX = "!!! "
DAY_RE = re.compile(r"^====== (\S+) ======$")
# Printed by `bench` in src/lib.rs.
BENCH_RE = re.compile(
    r"^(?P<label>.+?): mean (?P<mean>\S+ \S+)   min (?P<min>\S+ \S+)   "
    r"max (?P<max>\S+ \S+)   sd (?P<sd>\S+ \S+)   \((?P<runs>\d+) runs\)$"
)
UNITS = {"ns": 1, "us": 1e3, "ms": 1e6, "s": 1e9}
HISTORY_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "target", "pico-bench")
# As criterion: changes inside +-1% are noise, significance at p < 0.05.
NOISE = 0.01
SIGNIFICANCE = 0.05
Z95 = 1.959964

COLOR = sys.stdout.isatty() and not os.environ.get("NO_COLOR")


def paint(code, text):
    return "\033[%sm%s\033[0m" % (code, text) if COLOR else text


GREEN, RED, YELLOW, BOLD, DIM = "32", "31", "33", "1", "90"


def parse_ns(text):
    value, unit = text.split()
    return float(value) * UNITS[unit]


def fmt_time(ns):
    """5 significant figures, like criterion: 12.422 µs, 2.6080 ms."""
    for unit, scale in (("s", 1e9), ("ms", 1e6), ("µs", 1e3)):
        if ns >= scale:
            value = ns / scale
            break
    else:
        unit, value = "ns", ns
    digits = max(0, 4 - int(math.floor(math.log10(value)))) if value > 0 else 4
    return "%.*f %s" % (digits, value, unit)


def fmt_pct(x):
    return "%+.3f%%" % (x * 100)


def load_history(day):
    try:
        with open(os.path.join(HISTORY_DIR, day + ".json")) as f:
            return json.load(f)
    except (OSError, ValueError):
        return {}


def save_history(day, history):
    os.makedirs(HISTORY_DIR, exist_ok=True)
    with open(os.path.join(HISTORY_DIR, day + ".json"), "w") as f:
        json.dump(history, f, indent=2)


def show_bench(m, previous):
    """Prints one benchmark criterion-style. Returns what to remember of it."""
    label = m.group("label")
    mean, sd, runs = parse_ns(m.group("mean")), parse_ns(m.group("sd")), int(m.group("runs"))
    half = Z95 * sd / math.sqrt(runs)
    pad = " " * 24
    print("%stime:   [%s %s %s]" % (
        paint(GREEN, label.ljust(24)),
        paint(DIM, fmt_time(max(mean - half, 0))),
        paint(BOLD, fmt_time(mean)),
        paint(DIM, fmt_time(mean + half)),
    ))
    print(pad + paint(DIM, "min %s   max %s   (%d runs)" % (
        fmt_time(parse_ns(m.group("min"))), fmt_time(parse_ns(m.group("max"))), runs)))

    if previous and previous.get("mean"):
        old_mean, old_sd, old_runs = previous["mean"], previous["sd"], previous["runs"]
        delta = mean - old_mean
        se = math.sqrt(old_sd ** 2 / old_runs + sd ** 2 / runs)
        if se > 0:
            # Welch's test, normal approximation (runs are usually plentiful).
            p = math.erfc(abs(delta) / se / math.sqrt(2))
        else:
            p = 0.0 if delta else 1.0
        lo, mid, hi = (delta - Z95 * se) / old_mean, delta / old_mean, (delta + Z95 * se) / old_mean

        significant = p < SIGNIFICANCE
        if not significant:
            verdict, color = "No change in performance detected.", None
        elif abs(mid) < NOISE:
            verdict, color = "Change within noise threshold.", None
        elif mid < 0:
            verdict, color = "Performance has %s." % paint(GREEN, "improved"), GREEN
        else:
            verdict, color = "Performance has %s." % paint(RED, "regressed"), RED
        mid_text = fmt_pct(mid)
        if color:
            mid_text = paint(color + ";" + BOLD, mid_text)
        print("%schange: [%s %s %s] (p = %.2f %s %.2f)" % (
            pad, paint(DIM, fmt_pct(lo)), mid_text, paint(DIM, fmt_pct(hi)),
            p, "<" if significant else ">", SIGNIFICANCE))
        print(pad + verdict)
    return {"mean": mean, "sd": sd, "runs": runs}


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
    day, history, results = None, {}, {}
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
            day_match = DAY_RE.match(line)
            if day_match:
                day = day_match.group(1)
                history = load_history(day)
            bench_match = BENCH_RE.match(line) if day else None
            if bench_match:
                label = bench_match.group("label")
                results[label] = show_bench(bench_match, history.get(label))
                sys.stdout.flush()
                continue
            print(line, flush=True)
    if day and results and not failed:
        save_history(day, {**history, **results})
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
