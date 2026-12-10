/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// The LoRa `Link` adapter: an SX127x radio through `lora-phy`, one single-receive window at a time.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports
use embassy_time::{Duration, Instant};
use lora_phy::{
    DelayNs, LoRa, RxMode,
    mod_params::{Bandwidth, CodingRate, ModulationParams, PacketParams, RadioError, SpreadingFactor},
    mod_traits::RadioKind,
};

// Local Imports
use super::link::{Link, LinkCapabilities, LinkError, SendTiming, elapsed_ms};
use helios_mesh_protocol::wire::mesh::MAX_PACKET_SIZE;

/* === Constants === */

pub const FREQUENCY_HZ: u32 = 869_525_000;
const PREAMBLE_SYMBOLS: u16 = 8;
const OUTPUT_POWER_DBM: i32 = 10;
const SPREADING_FACTOR: SpreadingFactor = SpreadingFactor::_7;
const IMPLICIT_HEADER: bool = false;
const SYMBOL_DURATION_US: u64 = 512;
const MIN_RECEIVE_SYMBOLS: u16 = 4;
const MAX_RECEIVE_SYMBOLS: u16 = 1_023;

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

pub struct LoraLink<RK, DLY>
where
    RK: RadioKind,
    DLY: DelayNs,
{
    lora: LoRa<RK, DLY>,
    modulation: ModulationParams,
    tx: PacketParams,
    rx: PacketParams,
    send_timing: SendTiming,
}

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl<RK, DLY> LoraLink<RK, DLY>
where
    RK: RadioKind,
    DLY: DelayNs,
{
    pub fn new(mut lora: LoRa<RK, DLY>) -> Result<Self, RadioError> {
        let modulation = lora.create_modulation_params(SPREADING_FACTOR, Bandwidth::_250KHz, CodingRate::_4_5, FREQUENCY_HZ)?;
        let tx = lora.create_tx_packet_params(PREAMBLE_SYMBOLS, IMPLICIT_HEADER, true, false, &modulation)?;
        let max_packet_size = u8::try_from(MAX_PACKET_SIZE).map_err(|_| RadioError::PayloadSizeMismatch(MAX_PACKET_SIZE, 255))?;
        let rx = lora.create_rx_packet_params(PREAMBLE_SYMBOLS, IMPLICIT_HEADER, max_packet_size, true, false, &modulation)?;
        Ok(Self {
            lora,
            modulation,
            tx,
            rx,
            send_timing: SendTiming::default(),
        })
    }
}

impl<RK, DLY> Link for LoraLink<RK, DLY>
where
    RK: RadioKind,
    DLY: DelayNs,
{
    // One SX127x packet at most; half duplex; 10% duty cycle in the 869.4-869.65 MHz band.
    const CAPABILITIES: LinkCapabilities = LinkCapabilities {
        mtu: 255,
        full_duplex: false,
        broadcast: true,
        reliable: false,
        duty_cycle_permille: 100,
    };

    async fn send(&mut self, frame: &[u8]) -> Result<(), LinkError> {
        let prepared_at = Instant::now();
        self.lora.prepare_for_tx(&self.modulation, &mut self.tx, OUTPUT_POWER_DBM, frame).await.map_err(|error| failed(&error))?;
        let transmitted_at = Instant::now();
        self.lora.tx().await.map_err(|error| failed(&error))?;
        self.send_timing = SendTiming {
            turnaround_ms: 0,
            preparation_ms: elapsed_ms(prepared_at, transmitted_at),
            transmit_ms: elapsed_ms(transmitted_at, Instant::now()),
        };
        Ok(())
    }

    async fn receive(&mut self, buffer: &mut [u8], timeout: Duration) -> Result<usize, LinkError> {
        self.lora
            .prepare_for_rx(RxMode::Single(receive_symbols(timeout)), &self.modulation, &self.rx)
            .await
            .map_err(|error| failed(&error))?;
        match self.lora.rx(&self.rx, buffer).await {
            Ok((length, _)) => Ok(usize::from(length)),
            Err(RadioError::ReceiveTimeout) => Err(LinkError::Timeout),
            Err(error) => Err(failed(&error)),
        }
    }

    fn send_timing(&self) -> SendTiming {
        self.send_timing
    }
}

/* === Public Functions === */

/* === Private Functions === */

fn failed(error: &RadioError) -> LinkError {
    defmt::warn!("radio failed: {}", error);
    LinkError::Failed
}

fn receive_symbols(duration: Duration) -> u16 {
    let symbols = duration.as_micros().saturating_add(SYMBOL_DURATION_US - 1) / SYMBOL_DURATION_US;
    u16::try_from(symbols).unwrap_or(u16::MAX).clamp(MIN_RECEIVE_SYMBOLS, MAX_RECEIVE_SYMBOLS)
}

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receive_window_minimum() {
        assert_eq!(receive_symbols(Duration::from_micros(1)), 4);
    }

    #[test]
    fn receive_window_symbol() {
        assert_eq!(receive_symbols(Duration::from_millis(250)), 489);
        assert_eq!(receive_symbols(Duration::from_millis(600)), 1_023);
    }

    #[test]
    fn receive_window_limit() {
        assert_eq!(receive_symbols(Duration::from_secs(2)), 1_023);
    }

    #[test]
    fn variable_length_sf6() {
        assert!(SPREADING_FACTOR != SpreadingFactor::_6 || IMPLICIT_HEADER);
    }
}
