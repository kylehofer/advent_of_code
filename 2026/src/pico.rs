//! Pico 2 side: board bring-up, heap, stack limit, USB console, and reports
//! for panics and faults.

use core::fmt::{self, Write as _};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::{HEAP, hal, println, usb};

/// Pico 2 crystal frequency.
const XTAL_FREQ_HZ: u32 = 12_000_000;

/// Heap for `Vec`, `HashMap` and friends. The RP2350 has 512 KiB of main
/// RAM; the call stack gets whatever the heap and statics leave over
/// (about 114 KiB with this setting). Trade between the two here.
pub const HEAP_SIZE: usize = 384 * 1024;

/// Stack kept back below the stack limit, so the fault handler can still
/// report a stack overflow.
const FAULT_STACK_RESERVE: usize = 8 * 1024;

/// Top of main RAM, where the stack starts.
const RAM_END: usize = 0x2008_0000;

// ---------------------------------------------------------------------------
// Heap and stack
// ---------------------------------------------------------------------------

fn init_heap() {
    static mut HEAP_MEM: [core::mem::MaybeUninit<u8>; HEAP_SIZE] =
        [core::mem::MaybeUninit::uninit(); HEAP_SIZE];
    // SAFETY: called once, before anything allocates.
    unsafe { HEAP.inner().init(&raw mut HEAP_MEM as usize, HEAP_SIZE) }
}

unsafe extern "C" {
    /// End of all statics in RAM (heap included), from cortex-m-rt's linker
    /// script. The stack grows down from the top of RAM towards it. (Not
    /// `__sheap`: memory.x's `.end_block` moves that into flash.)
    static __euninit: u32;
}

fn stack_limit() -> usize {
    (&raw const __euninit) as usize + FAULT_STACK_RESERVE
}

/// Stack bytes available to solutions.
fn stack_size() -> usize {
    RAM_END - stack_limit()
}

/// Makes a stack overflow fault (and get reported) instead of silently
/// overwriting the heap, using the Cortex-M33's stack limit register.
fn init_stack_limit() {
    // SAFETY: the stack is far above the limit at this point.
    unsafe {
        cortex_m::register::msplim::write(stack_limit() as u32);
        // CCR.STKOFHFNMIGN: let the HardFault handler use the reserve below
        // the limit, so it can still run after an overflow.
        let scb = &*cortex_m::peripheral::SCB::PTR;
        scb.ccr.modify(|ccr| ccr | (1 << 10));
    }
}

// ---------------------------------------------------------------------------
// Time and output
// ---------------------------------------------------------------------------

/// Microseconds since boot, from TIMER0.
pub fn now_us() -> u64 {
    // SAFETY: read-only access to the free-running counter.
    let timer = unsafe { &*hal::pac::TIMER0::ptr() };
    let mut hi = timer.timerawh().read().bits();
    loop {
        let lo = timer.timerawl().read().bits();
        let hi_again = timer.timerawh().read().bits();
        if hi == hi_again {
            return (u64::from(hi) << 32) | u64::from(lo);
        }
        hi = hi_again;
    }
}

/// System clock in Hz, for turning cycle counts into nanoseconds.
static SYS_HZ: AtomicU32 = AtomicU32::new(150_000_000);

/// Starts the Cortex-M33 cycle counter (DWT CYCCNT), used for sub-microsecond
/// timing.
fn init_cycle_counter(sys_hz: u32) {
    SYS_HZ.store(sys_hz, Ordering::Relaxed);
    let mut cp = cortex_m::Peripherals::take().unwrap();
    cp.DCB.enable_trace();
    cp.DWT.enable_cycle_counter();
}

/// A point in time, read from both TIMER0 (µs, never wraps) and the cycle
/// counter (one tick per system clock cycle, wraps every 2^32 cycles: about
/// 28 s at 150 MHz).
#[derive(Clone, Copy)]
pub struct Instant {
    us: u64,
    cycles: u32,
}

impl Instant {
    pub fn now() -> Self {
        let us = now_us();
        let cycles = cortex_m::peripheral::DWT::cycle_count();
        Self { us, cycles }
    }

    /// Nanoseconds since `self`: cycle accurate for anything under 10 s, and
    /// from TIMER0 (µs resolution) past that, where the cycle counter may
    /// have wrapped.
    pub fn elapsed_ns(&self) -> u64 {
        let cycles = cortex_m::peripheral::DWT::cycle_count().wrapping_sub(self.cycles);
        let us = now_us() - self.us;
        if us < 10_000_000 {
            u64::from(cycles) * 1_000_000_000 / u64::from(SYS_HZ.load(Ordering::Relaxed))
        } else {
            us * 1_000
        }
    }
}

pub fn delay_us(us: u64) {
    let start = now_us();
    while now_us() - start < us {}
}

/// `core::fmt` sink for the USB serial console. Turns `\n` into `\r\n` so
/// raw terminals (minicom, screen) line up.
pub struct Console;

impl fmt::Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let mut rest = s;
        while let Some(i) = rest.find('\n') {
            usb::write(rest[..i].as_bytes());
            usb::write(b"\r\n");
            rest = &rest[i + 1..];
        }
        usb::write(rest.as_bytes());
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Running a day
// ---------------------------------------------------------------------------

/// Last line of every report. `tools/pico-run.sh` stops reading here.
const END_MARKER: &str = "[r] run again   [b] reboot to BOOTSEL";

/// Brings up the board and runs a day each time a terminal connects. Called
/// by the `main` that [`aoc_main!`](crate::aoc_main) generates.
pub fn run<A: crate::Answer, B: crate::Answer>(
    name: &str,
    test: &str,
    input: &str,
    part1: fn(&str) -> A,
    part2: fn(&str) -> B,
) -> ! {
    init_stack_limit();
    init_heap();

    let mut pac = hal::pac::Peripherals::take().unwrap();
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);
    let clocks = hal::clocks::init_clocks_and_plls(
        XTAL_FREQ_HZ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .unwrap();
    let sys_mhz = hal::Clock::freq(&clocks.system_clock).to_MHz();
    init_cycle_counter(hal::Clock::freq(&clocks.system_clock).to_Hz());
    let _timer = hal::Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);
    usb::init(hal::usb::UsbBus::new(
        pac.USB,
        pac.USB_DPRAM,
        clocks.usb_clock,
        true,
        &mut pac.RESETS,
    ));

    loop {
        // Wait for a terminal, then give it a moment to get ready.
        while !usb::connected() {
            cortex_m::asm::wfi();
        }
        delay_us(100_000);

        println!();
        println!(
            "Pico 2 @ {} MHz, heap {} KiB, stack {} KiB",
            sys_mhz,
            HEAP_SIZE / 1024,
            stack_size() / 1024
        );
        crate::execute_day(name, test, input, part1, part2);
        println!();
        println!("{END_MARKER}");
        usb::flush();
        // Ignore anything typed while solving.
        while usb::read_byte().is_some() {}

        // Run again on 'r' or when a terminal reconnects.
        loop {
            if !usb::connected() {
                break;
            }
            match usb::read_byte() {
                Some(b'r' | b'R') => break,
                Some(b'b' | b'B') => {
                    println!("Rebooting to BOOTSEL...");
                    usb::flush();
                    usb::reboot_to_bootsel(0);
                }
                _ => cortex_m::asm::wfi(),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Panics and faults
// ---------------------------------------------------------------------------

static FAILED: AtomicBool = AtomicBool::new(false);

/// After a panic or fault: keep USB alive so the message can be read (it is
/// repeated whenever a terminal connects) and picotool can still reflash
/// without the BOOTSEL button. 'r' restarts, 'b' reboots to BOOTSEL.
fn halt_with_report(report: impl Fn(&mut Console)) -> ! {
    cortex_m::interrupt::disable();
    if FAILED.swap(true, Ordering::Relaxed) {
        // Failed again while reporting; nothing more we can safely do.
        loop {
            usb::poll();
        }
    }
    let mut was_connected = false;
    loop {
        usb::poll();
        let connected = usb::connected();
        if connected && !was_connected {
            delay_us(100_000);
            let mut console = Console;
            let _ = writeln!(console);
            report(&mut console);
            let _ = writeln!(console, "[r] restart   [b] reboot to BOOTSEL");
        }
        was_connected = connected;
        match usb::read_byte() {
            Some(b'r' | b'R') => usb::restart(),
            Some(b'b' | b'B') => usb::reboot_to_bootsel(0),
            _ => {}
        }
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    halt_with_report(|console| {
        let _ = writeln!(console, "!!! PANIC: {info}");
    })
}

/// Called by the HardFault handler that [`aoc_main!`](crate::aoc_main)
/// installs.
#[doc(hidden)]
pub fn on_hard_fault(frame: &cortex_m_rt::ExceptionFrame) -> ! {
    // SAFETY: read-only access to the fault status registers.
    let cfsr = unsafe { (*cortex_m::peripheral::SCB::PTR).cfsr.read() };
    let stack_overflow = cfsr & (1 << 20) != 0; // UFSR.STKOF
    let pc = frame.pc();
    halt_with_report(move |console| {
        if stack_overflow {
            let _ = writeln!(
                console,
                "!!! STACK OVERFLOW: more than {} KiB of stack used. Recurse less, or lower HEAP_SIZE in src/pico.rs.",
                stack_size() / 1024
            );
        } else {
            let _ = writeln!(console, "!!! HARD FAULT: CFSR={cfsr:#010x} PC={pc:#010x}");
        }
    })
}
