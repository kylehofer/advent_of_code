//! The Pico SDK's "reset interface", so that `picotool ... -f` can reboot a
//! running program into BOOTSEL (or just restart it) over USB, without anyone
//! having to hold the BOOTSEL button.
//!
//! picotool looks for a vendor interface with subclass 0 and protocol 1 on a
//! device with the Raspberry Pi VID, then sends a class request addressed to
//! that interface. See `pico/usb_reset_interface.h` in the Pico SDK.

use usb_device::class_prelude::*;
use usb_device::control::{Recipient, RequestType};

const RESET_INTERFACE_SUBCLASS: u8 = 0x00;
const RESET_INTERFACE_PROTOCOL: u8 = 0x01;
const RESET_REQUEST_BOOTSEL: u8 = 0x01;
const RESET_REQUEST_FLASH: u8 = 0x02;

#[derive(Clone, Copy)]
pub enum Pending {
    /// Reboot into the USB bootloader. The bits are the SDK's "disable
    /// interface" mask: bit 0 disables mass storage, bit 1 disables PICOBOOT.
    BootSel(u16),
    /// Restart the program that is already in flash.
    Restart,
}

pub struct ResetInterface {
    interface: InterfaceNumber,
    pending: Option<Pending>,
}

impl ResetInterface {
    pub fn new<B: UsbBus>(alloc: &UsbBusAllocator<B>) -> Self {
        Self {
            interface: alloc.interface(),
            pending: None,
        }
    }

    /// A reboot picotool asked for. It is acted on after the control
    /// transfer has been acknowledged, so picotool doesn't see an error.
    pub fn pending(&self) -> Option<Pending> {
        self.pending
    }
}

impl<B: UsbBus> UsbClass<B> for ResetInterface {
    fn get_configuration_descriptors(&self, writer: &mut DescriptorWriter) -> usb_device::Result<()> {
        writer.interface(
            self.interface,
            0xff, // vendor specific
            RESET_INTERFACE_SUBCLASS,
            RESET_INTERFACE_PROTOCOL,
        )
    }

    fn control_out(&mut self, xfer: ControlOut<B>) {
        let req = *xfer.request();
        if req.request_type != RequestType::Class
            || req.recipient != Recipient::Interface
            || req.index != u8::from(self.interface) as u16
        {
            return;
        }
        let pending = match req.request {
            RESET_REQUEST_BOOTSEL => Pending::BootSel(req.value),
            RESET_REQUEST_FLASH => Pending::Restart,
            _ => {
                let _ = xfer.reject();
                return;
            }
        };
        if xfer.accept().is_ok() {
            self.pending = Some(pending);
        }
    }
}
