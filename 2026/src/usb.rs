//! USB serial console (CDC-ACM) plus the picotool reset interface.
//!
//! The USB device is polled from the USBCTRL_IRQ interrupt, so it stays
//! responsive (to the host, to picotool) while a solution is busy computing.
//! Output written while no terminal is attached is dropped.

use core::cell::RefCell;

use critical_section::Mutex;
use usb_device::class_prelude::UsbBusAllocator;
use usb_device::device::{StringDescriptors, UsbDevice, UsbDeviceBuilder, UsbVidPid};
use usbd_serial::SerialPort;

use crate::hal;
use crate::reset_interface::{Pending, ResetInterface};

type Bus = hal::usb::UsbBus;

/// Raspberry Pi's VID with the Pico SDK's "stdio over USB on RP2350" PID.
/// picotool only offers `-f` (reboot a running program into BOOTSEL) for
/// devices with one of the PIDs it knows about.
const VID_PID: UsbVidPid = UsbVidPid(0x2e8a, 0x0009);

/// Bytes received from the terminal, waiting for [`read_byte`].
const RX_CAPACITY: usize = 64;

struct Usb {
    device: UsbDevice<'static, Bus>,
    serial: SerialPort<'static, Bus>,
    reset: ResetInterface,
    rx: [u8; RX_CAPACITY],
    rx_len: usize,
}

static USB: Mutex<RefCell<Option<Usb>>> = Mutex::new(RefCell::new(None));

/// Runs `f` on the USB state. Returns `None` before [`init`], or when the
/// state is already borrowed (which can only happen if a panic or fault
/// interrupted USB code part way through).
fn with_usb<R>(f: impl FnOnce(&mut Usb) -> R) -> Option<R> {
    critical_section::with(|cs| {
        let mut usb = USB.borrow(cs).try_borrow_mut().ok()?;
        usb.as_mut().map(f)
    })
}

pub(crate) fn init(bus: Bus) {
    let alloc: &'static UsbBusAllocator<Bus> =
        cortex_m::singleton!(: UsbBusAllocator<Bus> = UsbBusAllocator::new(bus)).unwrap();

    let serial = SerialPort::new(alloc);
    let reset = ResetInterface::new(alloc);
    let device = UsbDeviceBuilder::new(alloc, VID_PID)
        .strings(&[StringDescriptors::default()
            .manufacturer("Advent of Code")
            .product("AoC 2026 on Pico 2")
            .serial_number(chip_id_serial())])
        .unwrap()
        .composite_with_iads()
        .max_packet_size_0(64)
        .unwrap()
        .build();

    critical_section::with(|cs| {
        USB.borrow(cs).replace(Some(Usb {
            device,
            serial,
            reset,
            rx: [0; RX_CAPACITY],
            rx_len: 0,
        }));
    });

    // SAFETY: the handler only touches USB through the critical-section mutex.
    unsafe { cortex_m::peripheral::NVIC::unmask(hal::pac::Interrupt::USBCTRL_IRQ) };
}

/// The chip ID as 16 hex digits: the serial number the boot ROM uses in
/// BOOTSEL mode. Using the same one lets `picotool -f` follow the board
/// through its reboot into BOOTSEL.
fn chip_id_serial() -> &'static str {
    let buf: &'static mut [u8; 16] = cortex_m::singleton!(: [u8; 16] = [0; 16]).unwrap();
    let Ok(Some(info)) = hal::rom_data::sys_info_api::chip_info() else {
        return "AOC2026";
    };
    let id = (u64::from(info.wafer_id) << 32) | u64::from(info.device_id);
    for (i, b) in buf.iter_mut().enumerate() {
        let nibble = (id >> (60 - 4 * i)) & 0xf;
        *b = b"0123456789ABCDEF"[nibble as usize];
    }
    core::str::from_utf8(buf).unwrap()
}

/// Services the USB hardware. Called from the USB interrupt, and directly
/// while blocked on output or after a panic or fault, when interrupts may not
/// be able to run.
pub fn poll() {
    let pending = with_usb(|usb| {
        if usb.device.poll(&mut [&mut usb.serial, &mut usb.reset]) {
            // Always drain the endpoint: an unread OUT buffer keeps the
            // interrupt asserted and would starve the main program.
            let mut buf = [0u8; 64];
            if let Ok(n) = usb.serial.read(&mut buf) {
                for &b in &buf[..n] {
                    if usb.rx_len < RX_CAPACITY {
                        usb.rx[usb.rx_len] = b;
                        usb.rx_len += 1;
                    }
                }
            }
        }
        usb.reset.pending()
    })
    .flatten();

    if let Some(pending) = pending {
        // Give the host time to collect the acknowledgement of its request.
        crate::delay_us(10_000);
        match pending {
            Pending::BootSel(disable_mask) => reboot_to_bootsel(disable_mask),
            Pending::Restart => restart(),
        }
    }
}

/// True while a terminal has the serial port open.
pub fn connected() -> bool {
    with_usb(|usb| usb.serial.dtr()).unwrap_or(false)
}

/// Takes the oldest byte typed into the terminal, if any.
pub fn read_byte() -> Option<u8> {
    with_usb(|usb| {
        if usb.rx_len == 0 {
            return None;
        }
        let b = usb.rx[0];
        usb.rx.copy_within(1..usb.rx_len, 0);
        usb.rx_len -= 1;
        Some(b)
    })
    .flatten()
}

/// Sends `bytes` to the terminal. Gives up if no terminal is attached, or if
/// the host stops reading for a while.
pub fn write(mut bytes: &[u8]) {
    const STALL_TIMEOUT_US: u64 = 250_000;
    let mut last_progress = crate::now_us();
    while !bytes.is_empty() {
        let written = with_usb(|usb| {
            if !usb.serial.dtr() {
                return None;
            }
            match usb.serial.write(bytes) {
                Ok(n) => Some(n),
                Err(usb_device::UsbError::WouldBlock) => Some(0),
                Err(_) => None,
            }
        })
        .flatten();
        match written {
            None => return,
            Some(0) => {
                if crate::now_us() - last_progress > STALL_TIMEOUT_US {
                    return;
                }
                poll();
            }
            Some(n) => {
                bytes = &bytes[n..];
                last_progress = crate::now_us();
            }
        }
    }
}

/// Waits until everything written so far has been sent, or a short timeout.
pub fn flush() {
    let start = crate::now_us();
    while crate::now_us() - start < 100_000 {
        match with_usb(|usb| usb.serial.flush()) {
            Some(Err(usb_device::UsbError::WouldBlock)) => poll(),
            _ => return,
        }
    }
}

pub fn reboot_to_bootsel(disable_mask: u16) -> ! {
    hal::reboot::reboot(
        hal::reboot::RebootKind::BootSel {
            msd_disabled: disable_mask & 1 != 0,
            picoboot_disabled: disable_mask & 2 != 0,
        },
        hal::reboot::RebootArch::Normal,
    )
}

pub fn restart() -> ! {
    hal::reboot::reboot(hal::reboot::RebootKind::Normal, hal::reboot::RebootArch::Normal)
}
