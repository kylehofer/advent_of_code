#!/usr/bin/env bash
# Advent of Code 2026 on a Pico 2 (and the laptop).
#
#   ./aoc.sh new 3        create src/bin/day3 from the template
#
# On the Pico:
#   ./aoc.sh flash 3      build day 3, load it, print its results and benchmark
#   ./aoc.sh watch        run whatever is on the Pico again and print the report
#   ./aoc.sh monitor      interactive serial console ('r' rerun, 'b' BOOTSEL)
#   ./aoc.sh build 3      just build day 3 for the Pico
#   ./aoc.sh info         show which day is on the Pico
#
# On the laptop:
#   ./aoc.sh host 3       run day 3 (results + quick benchmark)
#   ./aoc.sh test 3       run day 3's unit tests
#   ./aoc.sh bench [3]    criterion benchmarks for day 3, or every day
#
# Set AOC_PROFILE=dev for the debug profile, AOC_TIMEOUT for how long `flash`
# waits for output (seconds, default 300), AOC_MONITOR for the terminal
# program (default: first of tio, picocom, minicom, screen).
set -euo pipefail
cd "$(dirname "$0")"

PROFILE="${AOC_PROFILE:-release}"
PORT_GLOB="/dev/serial/by-id/usb-Advent_of_Code_AoC_2026_on_Pico_2_*"
HOST_TARGET="$(rustc -vV | sed -n 's/^host: //p')"

die() { echo "error: $*" >&2; exit 1; }

# "3", "03" or "day3" -> "day3"; "template" stays as is.
bin_name() {
    local arg="${1:-}"
    [[ -n "$arg" ]] || die "which day? e.g. ./aoc.sh $CMD 3"
    case "$arg" in
        template) echo template ;;
        day[0-9]*) echo "day$((10#${arg#day}))" ;;
        [0-9]*) echo "day$((10#$arg))" ;;
        *) die "not a day: $arg" ;;
    esac
}

profile_flag() {
    if [[ "$PROFILE" == "release" ]]; then echo "--release"; else echo "--profile=$PROFILE"; fi
}

monitor() {
    local port="" i p
    for i in $(seq 50); do
        for p in $PORT_GLOB; do [[ -e "$p" ]] && port="$p"; done
        [[ -n "$port" ]] && break
        sleep 0.2
    done
    [[ -n "$port" ]] || die "no AoC Pico serial port found (is it plugged in and running a day?)"

    local tool="${AOC_MONITOR:-}"
    if [[ -z "$tool" ]]; then
        for t in tio picocom minicom screen; do
            command -v "$t" >/dev/null && { tool="$t"; break; }
        done
    fi
    echo "Serial console on $port ('r' runs again, 'b' reboots to BOOTSEL)"
    case "$tool" in
        tio) exec tio "$port" ;;
        picocom) echo "(exit: Ctrl-A Ctrl-X)"; exec picocom -q "$port" ;;
        minicom) echo "(exit: Ctrl-A X)"; sleep 1; exec minicom -o -D "$port" ;;
        screen) echo "(exit: Ctrl-A K)"; sleep 1; exec screen "$port" 115200 ;;
        "") die "no terminal program found; install tio, picocom, minicom or screen" ;;
        *) exec "$tool" "$port" ;;
    esac
}

CMD="${1:-}"
shift || true
case "$CMD" in
    new)
        bin="$(bin_name "${1:-}")"
        [[ "$bin" != template ]] || die "pick a day number"
        [[ ! -e "src/bin/$bin" ]] || die "src/bin/$bin already exists"
        cp -r src/bin/template "src/bin/$bin"
        : > "src/bin/$bin/test"
        : > "src/bin/$bin/input"
        echo "Created src/bin/$bin: paste the example into 'test' and your puzzle input into 'input'."
        ;;
    build)
        cargo build $(profile_flag) --bin "$(bin_name "${1:-}")"
        ;;
    flash | run)
        # The cargo runner (tools/pico_run.py) flashes with picotool, then
        # prints the report from the serial console.
        cargo run $(profile_flag) --bin "$(bin_name "${1:-}")"
        ;;
    watch)
        AOC_NO_FLASH=1 exec tools/pico_run.py
        ;;
    monitor)
        monitor
        ;;
    info)
        picotool info -f
        ;;
    host)
        cargo run $(profile_flag) --target "$HOST_TARGET" --bin "$(bin_name "${1:-}")"
        ;;
    test)
        cargo test $(profile_flag) --target "$HOST_TARGET" --bin "$(bin_name "${1:-}")"
        ;;
    bench)
        if [[ -n "${1:-}" ]]; then
            bin="$(bin_name "$1")"
            # Anchored, so day1 doesn't also match day10..day12.
            cargo bench --target "$HOST_TARGET" --bench benchmarks -- "^$bin/"
        else
            cargo bench --target "$HOST_TARGET" --bench benchmarks
        fi
        ;;
    *)
        sed -n '2,20s/^# \{0,1\}//p' "$0"
        exit 1
        ;;
esac
