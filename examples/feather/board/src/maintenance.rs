/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Maintenance contract v1: bootloader entry that never depends on the wire protocol or the dispatcher.

#![expect(unsafe_code, reason = "the double-reset marker must live in RAM that boot does not initialize")]

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::{mem::MaybeUninit, ptr::addr_of_mut};

// Third Party Imports
use embassy_time::Timer;
use embassy_usb::{
    Handler,
    control::{OutResponse, Recipient, Request, RequestType},
};

// Local Imports
use crate::restart::Requests;
use helios_mesh_protocol::{node::Bootloader, usb::requests_bootloader};

/* === Constants === */

const SET_LINE_CODING: u8 = 0x20;

// A Second Reset Within This Window Of Boot Enters The USB Bootloader.
const DOUBLE_RESET_WINDOW_MS: u64 = 500;

// "HELI" And Its Complement; Random Power-On RAM Matching Both Words Is Negligible.
const ARMED: [u32; 2] = [0x4845_4C49, !0x4845_4C49];
const DISARMED: [u32; 2] = [0; 2];

// Uninitialized RAM Survives A RUN-Pin Reset, So The Marker Carries Across The First Tap.
#[unsafe(link_section = ".uninit.helios_double_reset")]
static mut DOUBLE_RESET: MaybeUninit<[u32; 2]> = MaybeUninit::uninit();

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/// Observes CDC line coding ahead of the CDC class and requests the bootloader on the 1200 baud touch.
pub(crate) struct BootloaderTouch {
    requests: &'static Requests,
}

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl BootloaderTouch {
    pub(crate) const fn new(requests: &'static Requests) -> Self {
        Self { requests }
    }
}

impl Handler for BootloaderTouch {
    fn control_out(&mut self, request: Request, data: &[u8]) -> Option<OutResponse> {
        if request.request_type == RequestType::Class
            && request.recipient == Recipient::Interface
            && request.request == SET_LINE_CODING
            && requests_bootloader(data)
        {
            // The Restart Resident Waits Long Enough For The CDC Class To Acknowledge This Transfer.
            self.requests.schedule(Some(Bootloader::Usb));
        }
        // Never Claim The Request: The CDC Class Still Records The Line Coding.
        None
    }
}

/* === Public Functions === */

/// Enters the USB bootloader when the previous boot was reset again inside the window, then arms the marker.
pub(crate) fn check_double_reset() {
    let marker = marker();
    // SAFETY: Runs Once Before Any Task Starts; Volatile Access Keeps The Uninitialized Read Explicit.
    let armed = unsafe { marker.read_volatile() } == ARMED;
    // SAFETY: Same Single-Threaded Boot Context As Above.
    unsafe { marker.write_volatile(if armed { DISARMED } else { ARMED }) };
    if armed {
        embassy_rp::rom_data::reset_to_usb_boot(0, 0);
    }
}

#[embassy_executor::task]
pub(crate) async fn disarm_double_reset() {
    Timer::after_millis(DOUBLE_RESET_WINDOW_MS).await;
    // SAFETY: Only This Task Writes The Marker After Boot, And A Word Write Is Atomic On Cortex-M0+.
    unsafe { marker().write_volatile(DISARMED) };
}

/* === Private Functions === */

fn marker() -> *mut [u32; 2] {
    addr_of_mut!(DOUBLE_RESET).cast()
}

/* === Tests === */
