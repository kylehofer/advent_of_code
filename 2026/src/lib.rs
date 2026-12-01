//! Shared runtime for Advent of Code 2026 solutions.
//!
//! Each day is its own binary (`src/bin/dayN/main.rs`) that provides
//! `part1`/`part2` and hands them to [`aoc_main!`]. The same day builds for:
//!
//! * the Pico 2 (`no_std`): results and benchmarks go to USB serial, see
//!   [`pico`];
//! * the laptop (`std`): results and benchmarks go to stdout, and the day
//!   can be unit tested and benchmarked with criterion.

#![cfg_attr(target_os = "none", no_std)]

extern crate alloc;

use core::alloc::{GlobalAlloc, Layout};
use core::fmt::{self, Display};
use core::hint::black_box;
use core::ops::BitXorAssign;
use core::sync::atomic::{AtomicUsize, Ordering};

#[cfg(target_os = "none")]
pub mod pico;
#[cfg(target_os = "none")]
mod reset_interface;
#[cfg(target_os = "none")]
pub mod usb;

#[cfg(target_os = "none")]
pub use cortex_m_rt;
#[cfg(target_os = "none")]
pub use pico::{delay_us, now_us};
#[cfg(target_os = "none")]
pub use rp235x_hal as hal;

/// Everything a solution usually needs, on both the Pico and the laptop.
pub mod prelude {
    #[cfg(target_os = "none")]
    pub use crate::{print, println};
    pub use alloc::boxed::Box;
    pub use alloc::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};
    pub use alloc::format;
    pub use alloc::string::{String, ToString};
    pub use alloc::vec;
    pub use alloc::vec::Vec;
    pub use hashbrown::{HashMap, HashSet};
}

// ---------------------------------------------------------------------------
// Output and time
// ---------------------------------------------------------------------------

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    #[cfg(target_os = "none")]
    {
        use core::fmt::Write as _;
        let _ = pico::Console.write_fmt(args);
    }
    #[cfg(not(target_os = "none"))]
    {
        use std::io::Write as _;
        let mut out = std::io::stdout().lock();
        let _ = out.write_fmt(args);
        let _ = out.flush();
    }
}

/// Prints to the USB serial console on the Pico (dropped when no terminal is
/// attached), or stdout on the laptop.
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => { $crate::_print(format_args!($($arg)*)) };
}

/// [`print!`] with a newline.
#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($($arg:tt)*) => { $crate::_print(format_args!("{}\n", format_args!($($arg)*))) };
}

/// Microseconds since the program started.
#[cfg(not(target_os = "none"))]
pub fn now_us() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_micros() as u64
}

// ---------------------------------------------------------------------------
// Heap tracking
// ---------------------------------------------------------------------------

/// Wraps the real allocator to record peak heap use, which is printed for
/// each part. Worth watching: the Pico has 384 KiB of heap.
pub struct TrackingAlloc<A> {
    inner: A,
    used: AtomicUsize,
    peak: AtomicUsize,
}

impl<A> TrackingAlloc<A> {
    pub const fn new(inner: A) -> Self {
        Self {
            inner,
            used: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
        }
    }

    pub fn inner(&self) -> &A {
        &self.inner
    }

    fn grew(&self, bytes: usize) {
        let used = self.used.fetch_add(bytes, Ordering::Relaxed) + bytes;
        self.peak.fetch_max(used, Ordering::Relaxed);
    }

    /// Starts a new peak measurement from the current use, which it returns.
    fn reset_peak(&self) -> usize {
        let used = self.used.load(Ordering::Relaxed);
        self.peak.store(used, Ordering::Relaxed);
        used
    }

    fn peak(&self) -> usize {
        self.peak.load(Ordering::Relaxed)
    }
}

unsafe impl<A: GlobalAlloc> GlobalAlloc for TrackingAlloc<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { self.inner.alloc(layout) };
        if !ptr.is_null() {
            self.grew(layout.size());
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { self.inner.alloc_zeroed(layout) };
        if !ptr.is_null() {
            self.grew(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { self.inner.dealloc(ptr, layout) };
        self.used.fetch_sub(layout.size(), Ordering::Relaxed);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new = unsafe { self.inner.realloc(ptr, layout, new_size) };
        if !new.is_null() {
            self.used.fetch_sub(layout.size(), Ordering::Relaxed);
            self.grew(new_size);
        }
        new
    }
}

#[cfg(target_os = "none")]
#[global_allocator]
pub(crate) static HEAP: TrackingAlloc<embedded_alloc::TlsfHeap> =
    TrackingAlloc::new(embedded_alloc::TlsfHeap::empty());

#[cfg(not(target_os = "none"))]
#[global_allocator]
static HEAP: TrackingAlloc<std::alloc::System> = TrackingAlloc::new(std::alloc::System);

// ---------------------------------------------------------------------------
// Running and benchmarking a day
// ---------------------------------------------------------------------------

/// Each part is re-run for about this long to benchmark it.
const BENCH_BUDGET_US: u64 = 1_000_000;
const BENCH_MAX_RUNS: u32 = 10_000;

/// Prints both parts' answers for the example and the real input, then
/// benchmarks both parts on the real input.
pub fn execute_day<A: Display, B: Display>(
    name: &str,
    test: &str,
    input: &str,
    part1: fn(&str) -> A,
    part2: fn(&str) -> B,
) {
    println!("====== {name} ======");
    solve("Part 1 test  ", test, part1);
    let first1 = solve("Part 1 actual", input, part1);
    solve("Part 2 test  ", test, part2);
    let first2 = solve("Part 2 actual", input, part2);
    println!("------ benchmark (actual input) ------");
    bench("Part 1", input, part1, first1);
    bench("Part 2", input, part2, first2);
}

/// Runs a part once and prints its answer. Returns how long it took.
fn solve<T: Display>(label: &str, input: &str, part: fn(&str) -> T) -> u64 {
    print!("{label}: ");
    let baseline = HEAP.reset_peak();
    let start = now_us();
    let result = part(input);
    let elapsed = now_us() - start;
    // Only what the part itself allocated (the result included).
    let peak = HEAP.peak() - baseline;
    println!("{result}   ({}, peak heap {} B)", Micros(elapsed), peak);
    elapsed
}

/// Re-runs a part for about [`BENCH_BUDGET_US`] and prints min/mean/max.
/// Skipped when a single run already takes longer than that.
fn bench<T>(label: &str, input: &str, part: fn(&str) -> T, first_run_us: u64) {
    if first_run_us >= BENCH_BUDGET_US {
        println!("{label}: skipped, one run takes {}", Micros(first_run_us));
        return;
    }
    let (mut runs, mut total, mut min, mut max) = (0u32, 0u64, u64::MAX, 0u64);
    while runs < BENCH_MAX_RUNS && total < BENCH_BUDGET_US {
        let start = now_us();
        black_box(part(black_box(input)));
        let elapsed = now_us() - start;
        runs += 1;
        total += elapsed;
        min = min.min(elapsed);
        max = max.max(elapsed);
    }
    println!(
        "{label}: mean {}   min {}   max {}   ({runs} runs)",
        Micros(total / u64::from(runs)),
        Micros(min),
        Micros(max)
    );
}

/// Formats microseconds as `123 us`, `12.345 ms` or `1.234 s`.
struct Micros(u64);

impl Display for Micros {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let us = self.0;
        if us < 1_000 {
            write!(f, "{us} us")
        } else if us < 1_000_000 {
            write!(f, "{}.{:03} ms", us / 1_000, us % 1_000)
        } else {
            write!(f, "{}.{:03} s", us / 1_000_000, (us / 1_000) % 1_000)
        }
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

/// Turns a day's `part1`/`part2` into a program, for the Pico or the laptop
/// depending on the build target. Also defines `TEST` and `INPUT`, which the
/// criterion benchmarks use.
///
/// ```ignore
/// aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);
/// ```
#[cfg(target_os = "none")]
#[macro_export]
macro_rules! aoc_main {
    ($test:expr, $input:expr, $part1:path, $part2:path $(,)?) => {
        pub const TEST: &str = $test;
        pub const INPUT: &str = $input;

        /// Tells the RP2350 boot ROM how to start this program.
        #[unsafe(link_section = ".start_block")]
        #[used]
        pub static IMAGE_DEF: $crate::hal::block::ImageDef =
            $crate::hal::block::ImageDef::secure_exe();

        /// Lets `picotool info` show which day is on the board.
        #[unsafe(link_section = ".bi_entries")]
        #[used]
        pub static PICOTOOL_ENTRIES: [$crate::hal::binary_info::EntryAddr; 2] = [
            $crate::hal::binary_info::rp_cargo_bin_name!(),
            $crate::hal::binary_info::rp_program_description!(c"Advent of Code 2026"),
        ];

        #[$crate::hal::entry]
        fn main() -> ! {
            $crate::pico::run(env!("CARGO_BIN_NAME"), TEST, INPUT, $part1, $part2)
        }

        #[unsafe(no_mangle)]
        #[allow(non_snake_case)]
        extern "C" fn USBCTRL_IRQ() {
            $crate::usb::poll();
        }

        #[$crate::cortex_m_rt::exception]
        unsafe fn HardFault(frame: &$crate::cortex_m_rt::ExceptionFrame) -> ! {
            $crate::pico::on_hard_fault(frame)
        }
    };
}

#[cfg(not(target_os = "none"))]
#[macro_export]
macro_rules! aoc_main {
    ($test:expr, $input:expr, $part1:path, $part2:path $(,)?) => {
        pub const TEST: &str = $test;
        pub const INPUT: &str = $input;

        // Unused when the day is compiled into the benchmarks or tests.
        #[allow(dead_code)]
        pub fn main() {
            $crate::execute_day(module_path!(), TEST, INPUT, $part1, $part2);
        }
    };
}

#[inline]
pub fn xor_swap<T>(a: &mut T, b: &mut T)
where
    T: BitXorAssign + Copy + PartialEq,
{
    if a != b {
        *a ^= *b;
        *b ^= *a;
        *a ^= *b;
    }
}
