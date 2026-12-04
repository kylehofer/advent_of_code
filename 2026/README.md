# Advent of Code 2026 — on a Raspberry Pi Pico 2 (and the laptop)

Each day is its own program: `src/bin/dayN/main.rs`, with the example in
`test` and the puzzle input in `input` (both compiled in). The same code
builds `no_std` for the Pico 2 or with `std` for the laptop.

## Daily loop

```sh
./aoc.sh new 3      # src/bin/day3 from the template
# paste the example into src/bin/day3/test, the input into src/bin/day3/input
./aoc.sh test 3     # laptop: unit tests against the example
./aoc.sh host 3     # laptop: answers + quick benchmark
./aoc.sh flash 3    # Pico: flash, then print answers + benchmark from the board
./aoc.sh bench 3    # laptop: criterion benchmark (no number = every day)
```

Every run (Pico or laptop) prints each part's answer for `test` and `input`
with its time and peak heap use, then benchmarks both parts on `input`
(mean/min/max/sd): about two seconds each on the Pico, and on the laptop a
quick one of up to a second or 10,000 runs. `flash` and `watch` show the Pico
benchmark criterion-style, with the change since that day's last run (kept in
`target/pico-bench/`); `./aoc.sh bench` is criterion itself. `./aoc.sh flash 3` is the same as
`cargo run --release --bin day3`; it exits once the report is printed.

Other Pico commands: `./aoc.sh watch` (rerun what's on the board and print
the report), `./aoc.sh monitor` (interactive console: `r` reruns, `b` reboots
into BOOTSEL), `./aoc.sh build 3`, `./aoc.sh info` (which day is loaded).

Flashing needs no button presses while any day is running: the firmware
implements the Pico SDK's reset interface, so `picotool load -f` reboots it
into BOOTSEL, even after a panic or crash. Hold BOOTSEL while plugging in only
the very first time, or if the board stops responding.

## Writing a solution

```rust
use aoc2026::prelude::*; // Vec, String, HashMap, HashSet, BTreeMap, VecDeque, format!, println! ...

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

pub fn part1(input: &str) -> u64 { ... }   // any `Display` type
pub fn part2(input: &str) -> u64 { ... }
```

Solutions are `no_std` + `alloc`: use the prelude, not `std::`. Keep
`part1`/`part2` `pub` (the benchmarks call them). `aoc_main!` also defines
`TEST` and `INPUT` for the unit tests.

## Memory (Pico)

The RP2350 has 512 KiB of RAM: 384 KiB heap, ~114 KiB stack. Change
`HEAP_SIZE` in `src/pico.rs` to trade one for the other. Stack overflows
(caught by the Cortex-M33 stack limit), panics, running out of heap and other
faults are reported on the console, and `flash` exits with status 1.

## Layout

- `src/lib.rs`: shared runner, benchmark, heap tracking, `aoc_main!`
- `src/pico.rs`, `src/usb.rs`, `src/reset_interface.rs`: Pico 2 only
- `benches/benchmarks.rs`: criterion. `build.rs` adds every `src/bin/dayN`.
- `tools/pico_run.py`: cargo runner that flashes and reads the report

## Requirements

`rustup target add thumbv8m.main-none-eabihf`, `picotool` 2.x with its udev
rules, `python3-serial` (pyserial), and for `monitor` one of `tio`,
`picocom`, `minicom` or `screen`.
