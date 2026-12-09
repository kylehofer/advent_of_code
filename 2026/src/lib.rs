//! Shared runtime for Advent of Code 2026 solutions.
//!
//! Each day is its own binary (`src/bin/dayN/main.rs`) that provides
//! `part1`/`part2` and hands them to [`aoc_main!`]. The same day builds for:
//!
//! * the Pico 2 (`no_std`): results and benchmarks go to USB serial, see
//!   [`pico`];
//! * the laptop (`std`): results and a quick benchmark go to stdout, and
//!   the day can be unit tested and benchmarked with criterion.

#![cfg_attr(target_os = "none", no_std)]

extern crate alloc;

use core::alloc::{GlobalAlloc, Layout};
use core::fmt::{self, Display};
use core::hint::black_box;
use core::ops::{Add, BitXorAssign, Mul, Neg};
use core::str::Chars;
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
pub use pico::{Instant, delay_us, now_us};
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

/// A point in time, for measuring how long something took in nanoseconds.
#[cfg(not(target_os = "none"))]
#[derive(Clone, Copy)]
pub struct Instant(std::time::Instant);

#[cfg(not(target_os = "none"))]
impl Instant {
    pub fn now() -> Self {
        Self(std::time::Instant::now())
    }

    /// Nanoseconds since `self`.
    pub fn elapsed_ns(&self) -> u64 {
        self.0.elapsed().as_nanos() as u64
    }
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

/// Each part is re-run for about this long to benchmark it, or until it
/// has run `BENCH_MAX_RUNS` times. The laptop gets a quick benchmark
/// (criterion via `./aoc.sh bench` is the thorough one); the Pico has
/// nothing else, so it runs for longer with no cap.
#[cfg(target_os = "none")]
const BENCH_BUDGET_NS: u64 = 2_000_000_000;
#[cfg(target_os = "none")]
const BENCH_MAX_RUNS: u64 = u64::MAX;
#[cfg(not(target_os = "none"))]
const BENCH_BUDGET_NS: u64 = 1_000_000_000;
#[cfg(not(target_os = "none"))]
const BENCH_MAX_RUNS: u64 = 10_000;

/// What a part may return: any integer type, a `char`, a string, a
/// character buffer, or a tuple of answers, e.g. `u64`, `(i32, i32)`,
/// `Vec<char>`, `[u8; 8]`, `&'static str` or `(u64, Vec<char>)`.
pub trait Answer {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result;
}

macro_rules! answer_integers {
    ($($t:ty),*) => {$(
        impl Answer for $t {
            fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
                Display::fmt(self, f)
            }
        }
    )*};
}
answer_integers!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

// Prints as `(a, b, ...)`. The type parameters double as the element names.
macro_rules! answer_tuple {
    ($first:ident $(, $rest:ident)*) => {
        impl<$first: Answer $(, $rest: Answer)*> Answer for ($first, $($rest,)*) {
            #[allow(non_snake_case)]
            fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
                let ($first, $($rest,)*) = self;
                f.write_str("(")?;
                $first.fmt_answer(f)?;
                $(
                    f.write_str(", ")?;
                    $rest.fmt_answer(f)?;
                )*
                f.write_str(")")
            }
        }
    };
}
answer_tuple!(A, B);
answer_tuple!(A, B, C);
answer_tuple!(A, B, C, D);

// Text answers: a `char`, a string, or a character buffer (`[char; N]`,
// `Vec<char>`, `[u8; N]`, `Vec<u8>`, ...). Buffers print up to their first
// NUL, so a part can return a zero-padded scratch buffer as is.

/// Writes `chars` up to (not including) the first `'\0'`.
fn fmt_char_buffer(chars: impl Iterator<Item = char>, f: &mut fmt::Formatter) -> fmt::Result {
    use core::fmt::Write as _;
    for c in chars.take_while(|&c| c != '\0') {
        f.write_char(c)?;
    }
    Ok(())
}

impl Answer for char {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
        Display::fmt(self, f)
    }
}

impl Answer for str {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self)
    }
}

impl Answer for alloc::string::String {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self)
    }
}

impl Answer for [char] {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt_char_buffer(self.iter().copied(), f)
    }
}

/// Bytes are shown as ASCII/Latin-1 characters.
impl Answer for [u8] {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt_char_buffer(self.iter().map(|&b| char::from(b)), f)
    }
}

impl<const N: usize> Answer for [char; N] {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.as_slice().fmt_answer(f)
    }
}

impl<const N: usize> Answer for [u8; N] {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.as_slice().fmt_answer(f)
    }
}

impl Answer for alloc::vec::Vec<char> {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.as_slice().fmt_answer(f)
    }
}

impl Answer for alloc::vec::Vec<u8> {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.as_slice().fmt_answer(f)
    }
}

impl<T: Answer + ?Sized> Answer for alloc::boxed::Box<T> {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
        (**self).fmt_answer(f)
    }
}

impl<T: Answer + ?Sized> Answer for &T {
    fn fmt_answer(&self, f: &mut fmt::Formatter) -> fmt::Result {
        (**self).fmt_answer(f)
    }
}

/// Displays an [`Answer`].
struct ShowAnswer<'a, T>(&'a T);

impl<T: Answer> Display for ShowAnswer<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.0.fmt_answer(f)
    }
}

/// Prints both parts' answers for the example and the real input, then
/// benchmarks both parts on the real input.
pub fn execute_day<A: Answer, B: Answer>(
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
fn solve<T: Answer>(label: &str, input: &str, part: fn(&str) -> T) -> u64 {
    print!("{label}: ");
    let baseline = HEAP.reset_peak();
    let start = Instant::now();
    let result = part(input);
    let elapsed = start.elapsed_ns();
    // Only what the part itself allocated (the result included).
    let peak = HEAP.peak() - baseline;
    println!(
        "{}   ({}, peak heap {} B)",
        ShowAnswer(&result),
        Nanos(elapsed),
        peak
    );
    elapsed
}

/// Re-runs a part for about [`BENCH_BUDGET_NS`] (at most [`BENCH_MAX_RUNS`]
/// times) and prints mean/min/max/sd. Skipped when a single run already
/// takes longer than that.
fn bench<T>(label: &str, input: &str, part: fn(&str) -> T, first_run_ns: u64) {
    if first_run_ns >= BENCH_BUDGET_NS {
        println!("{label}: skipped, one run takes {}", Nanos(first_run_ns));
        return;
    }
    let (mut runs, mut total, mut min, mut max) = (0u64, 0u64, u64::MAX, 0u64);
    let mut total_sq = 0u128;
    while runs < BENCH_MAX_RUNS && total < BENCH_BUDGET_NS {
        let start = Instant::now();
        black_box(part(black_box(input)));
        let elapsed = start.elapsed_ns();
        runs += 1;
        total += elapsed;
        total_sq += u128::from(elapsed) * u128::from(elapsed);
        min = min.min(elapsed);
        max = max.max(elapsed);
    }
    // Sample standard deviation; tools/pico_run.py uses it to compare runs.
    let sd = if runs > 1 {
        let (n, sum) = (u128::from(runs), u128::from(total));
        let variance = total_sq.saturating_sub(sum * sum / n) / (n - 1);
        variance.isqrt() as u64
    } else {
        0
    };
    // tools/pico_run.py parses this line: keep its format in step.
    println!(
        "{label}: mean {}   min {}   max {}   sd {}   ({runs} runs)",
        Nanos(total / runs),
        Nanos(min),
        Nanos(max),
        Nanos(sd)
    );
}

/// Formats nanoseconds as `123 ns`, `12.345 us`, `12.345 ms` or `1.234 s`.
struct Nanos(u64);

impl Display for Nanos {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let ns = self.0;
        let (unit, scale) = match ns {
            0..1_000 => return write!(f, "{ns} ns"),
            1_000..1_000_000 => ("us", 1_000),
            1_000_000..1_000_000_000 => ("ms", 1_000_000),
            _ => ("s", 1_000_000_000),
        };
        let thousandths = scale / 1_000;
        write!(f, "{}.{:03} {unit}", ns / scale, ns % scale / thousandths)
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
        core::mem::swap(a, b)
    }
}

#[inline]
pub fn read_chars_iter(character: u8, data: &[u8]) -> impl Iterator<Item = usize> + '_ {
    data.iter()
        .enumerate()
        .filter(move |&(_, &byte)| byte == character)
        .map(|(index, _)| index)
}

#[inline]
pub fn find_first(character: u8, data: &[u8]) -> Option<usize> {
    data.iter().position(|&byte| byte == character)
}

/**
 * Fast loading 1-4 digit numbers using wanna be simd
 */
#[inline(always)]
pub fn swar4(raw: u32, shift: u32) -> u32 {
    // Converts ASCII to digits, and then shift out results we don't want
    // For example a 3 digit number we will shift 1 to omit the upper value
    // Bytes are LE, hence why a left shift
    let mut value = (raw ^ 0x3030_3030) << shift;
    // We multiply our lanes by 10 to convert our number into it's correct
    // power of 10. Then we add our original value shifted 8 bits across
    // That gives us 2 lanes where they are a * 10 + b
    value = value.wrapping_mul(10) + (value >> 8);
    // Combining are remaining paired lanes to get our final number
    ((value & 0x00FF_00FF).wrapping_mul(0x0064_0001)) >> 16
}

pub const fn oneline_size(input: &str) -> usize {
    let bytes = input.as_bytes();
    let mut index = 0;
    let mut len = 0;
    while index < bytes.len() {
        if bytes[index] != b'\n' && bytes[index] != b'\r' {
            len += 1;
        }
        index += 1;
    }
    len
}

pub const fn oneline<const N: usize>(input: &str) -> [u8; N] {
    let bytes = input.as_bytes();
    let mut out = [0u8; N];
    let mut index_in = 0;
    let mut index_out = 0;
    while index_in < bytes.len() {
        if bytes[index_in] != b'\n' && bytes[index_in] != b'\r' {
            out[index_out] = bytes[index_in];
            index_out += 1;
        }
        index_in += 1;
    }
    out
}

/**
 * Helper function to replace .lines() on inputs with small lines (less than 16 characters)
 */
#[inline(always)]
pub fn for_each_line<F: FnMut(&[u8])>(input: &str, mut callback: F) {
    let byte = input.as_bytes();
    let mut start = 0;
    for index in 0..byte.len() {
        if byte[index] == b'\n' {
            callback(&byte[start..index]);
            start = index + 1;
        }
    }
    if start < byte.len() {
        callback(&byte[start..]);
    }
}

pub fn read_until_integer<T>(input: &mut Chars<'_>, out: &mut T) -> char
where
    T: Mul<Output = T> + Add<Output = T> + From<u8> + Copy,
{
    let mut has_int = false;
    for c in input {
        match c {
            '0'..='9' => {
                has_int = true;
                *out = (*out * T::from(10)) + T::from(c as u8 - b'0');
            }
            _ => {
                if has_int {
                    return c;
                }
            }
        }
    }
    '\0'
}

pub fn read_until_signed_integer<T>(input: &mut Chars<'_>, out: &mut T) -> char
where
    T: Mul<Output = T> + Add<Output = T> + From<u8> + Copy + Neg<Output = T>,
{
    let mut has_int = false;
    let mut negative = false;
    for c in input {
        match c {
            '0'..='9' => {
                has_int = true;
                *out = (*out * T::from(10)) + T::from(c as u8 - b'0');
            }
            '-' if !has_int => negative = true,
            _ => {
                if has_int {
                    if negative {
                        *out = -*out;
                    }
                    return c;
                }
                // Only a '-' directly before the digits counts as a sign
                negative = false;
            }
        }
    }
    if has_int && negative {
        *out = -*out;
    }
    '\0'
}

pub const fn str_to_u64(s: &str) -> u64 {
    let b = s.as_bytes();
    let mut v = 0u64;
    let mut i = 0;
    while i < b.len() && i < 8 {
        v = (v << 8) | b[i] as u64;
        i += 1;
    }
    v
}

pub fn u64_to_str(v: u64) -> alloc::string::String {
    v.to_be_bytes()
        .iter()
        .filter(|&&b| b != 0)
        .map(|&b| b as char)
        .collect()
}
