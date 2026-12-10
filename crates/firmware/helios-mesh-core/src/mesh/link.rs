/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// The `Link` adapter trait, and the transceiver that carries mesh envelopes over any link.

/* === Modules === */

/* === Re-Exports === */

pub use super::lora::{FREQUENCY_HZ, LoraLink};

/* === Imports === */

// Standard Library Imports
use core::future::Future;

// Third Party Imports
use embassy_time::{Duration, Instant, Timer};

// Local Imports
use helios_mesh_protocol::wire::mesh::{self, Envelope, Frame, MAX_PACKET_SIZE};

/* === Constants === */

/// The pause before a half-duplex link transmits, so a peer that just transmitted is listening again.
pub const HALF_DUPLEX_TURNAROUND: Duration = Duration::from_millis(2);

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/// What a link can do; the mesh shapes its exchanges to fit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LinkCapabilities {
    /// The largest frame the link carries; at least the protocol's packet size.
    pub mtu: usize,

    /// Whether the link sends and receives at once; a half-duplex link pauses before every transmission.
    pub full_duplex: bool,

    /// Whether one frame reaches every peer, which discovery relies on.
    pub broadcast: bool,

    /// Whether the link itself guarantees delivery; replay protection stays either way.
    pub reliable: bool,

    /// The share of time the link may transmit, in thousandths; 1000 for no limit.
    pub duty_cycle_permille: u16,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SendTiming {
    pub turnaround_ms: u32,

    pub preparation_ms: u32,

    pub transmit_ms: u32,
}

/// Carries mesh envelopes over a [`Link`]: encodes, decodes, and listens until a deadline.
pub struct Transceiver<L> {
    link: L,
    last_send_timing: SendTiming,
}

/* === Enums === */

/// How a link failed one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LinkError {
    #[error("no frame arrived before the deadline")]
    Timeout,

    #[error("the link failed")]
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("link failed")]
    Link,

    #[error("mesh packet encoding or decoding failed")]
    Packet,

    #[error("mesh receive window expired")]
    Timeout,
}

/* === Traits === */

/// A frame transport: `LoRa` today, simulated in tests, `WiFi` or `BLE` later.
pub trait Link {
    const CAPABILITIES: LinkCapabilities;

    /// Transmits one frame to every peer in range.
    fn send(&mut self, frame: &[u8]) -> impl Future<Output = Result<(), LinkError>>;

    /// Receives one frame into `buffer`, returning its length, or `Timeout` once `timeout` passes. A link may
    /// return `Timeout` early; the transceiver listens again until its own deadline.
    fn receive(&mut self, buffer: &mut [u8], timeout: Duration) -> impl Future<Output = Result<usize, LinkError>>;

    /// How long the last transmission took the hardware, when the link measures it.
    fn send_timing(&self) -> SendTiming {
        SendTiming::default()
    }
}

/* === Implementations === */

impl<L: Link> Transceiver<L> {
    pub const fn new(link: L) -> Self {
        const { assert!(L::CAPABILITIES.mtu >= MAX_PACKET_SIZE, "a link carries at least one protocol packet") };
        Self {
            link,
            last_send_timing: SendTiming {
                turnaround_ms: 0,
                preparation_ms: 0,
                transmit_ms: 0,
            },
        }
    }

    pub async fn send(&mut self, packet: &Envelope) -> Result<(), Error> {
        let mut buffer = [0_u8; MAX_PACKET_SIZE];
        let encoded = mesh::encode(packet, &mut buffer).map_err(|_| Error::Packet)?;
        // A peer that just transmitted on a half-duplex link still needs time to re-enter receive mode. Apply the
        // guard at the link boundary so replies, acknowledgements, and follow-up requests all obey it.
        let started = Instant::now();
        if !L::CAPABILITIES.full_duplex {
            Timer::after(HALF_DUPLEX_TURNAROUND).await;
        }
        let turnaround_ms = elapsed_ms(started, Instant::now());
        self.link.send(encoded).await.map_err(|_| Error::Link)?;
        self.last_send_timing = SendTiming { turnaround_ms, ..self.link.send_timing() };
        Ok(())
    }

    #[must_use]
    pub const fn last_send_timing(&self) -> SendTiming {
        self.last_send_timing
    }

    pub async fn receive_timeout(&mut self, duration: Duration) -> Result<Envelope, Error> {
        match self.receive_frame_timeout(duration).await? {
            Frame::Envelope(envelope) => Ok(envelope),
            // Only The Responder Answers Rejections; Every Other Listener Treats Them As A Bad Packet.
            Frame::Rejected { .. } => Err(Error::Packet),
        }
    }

    /// Receives envelopes and request rejections, so the responder can answer a frame it cannot serve.
    pub async fn receive_frame_timeout(&mut self, duration: Duration) -> Result<Frame, Error> {
        let deadline = Instant::now() + duration;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining == Duration::MIN {
                return Err(Error::Timeout);
            }
            let mut buffer = [0_u8; MAX_PACKET_SIZE];
            match self.link.receive(&mut buffer, remaining).await {
                // A Malformed Frame Costs One Packet, Not The Remaining Receive Budget.
                Ok(length) => {
                    if let Ok(frame) = mesh::decode_frame(&buffer[..length]) {
                        return Ok(frame);
                    }
                }
                Err(LinkError::Timeout) if Instant::now() < deadline => {}
                Err(LinkError::Timeout) => return Err(Error::Timeout),
                Err(LinkError::Failed) => return Err(Error::Link),
            }
        }
    }
}

/* === Public Functions === */

/* === Private Functions === */

pub(crate) fn elapsed_ms(started: Instant, completed: Instant) -> u32 {
    u32::try_from(completed.duration_since(started).as_millis()).unwrap_or(u32::MAX)
}

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turnaround_retains_guard() {
        assert!(HALF_DUPLEX_TURNAROUND >= Duration::from_millis(2));
    }
}
