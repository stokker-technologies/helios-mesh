/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// The sidecar: the `helios.gpio` operations over two independently owned pins.

/* === Modules === */

pub mod jobs;
mod operations;

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports
use embassy_executor::Spawner;

// Local Imports
use helios_mesh::{AuxGpioId, AuxiliaryPin, Board, Channel, ChannelRef, Metadata, Node, RequestError, gpio};
use jobs::Jobs;

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

#[helios_mesh::node]
pub struct Sidecar {
    channel_1: Channel<Jobs, AuxiliaryPin>,
    channel_2: Channel<Jobs, AuxiliaryPin>,
}

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Sidecar {
    pub fn initialize(board: &mut Board, spawner: Spawner) -> Self {
        Self::start(spawner, board.take_auxiliary(AuxGpioId(1)).ok(), board.take_auxiliary(AuxGpioId(2)).ok())
    }

    fn channel(&self, id: AuxGpioId) -> Result<&Channel<Jobs, AuxiliaryPin>, RequestError> {
        match id.0 {
            1 => Ok(&self.channel_1),
            2 => Ok(&self.channel_2),
            _ => Err(RequestError::NotFound),
        }
    }
}

impl Node for Sidecar {
    type Config = ();

    type Operations = (gpio::Configure, gpio::Pulse);

    type Events = ();

    const METADATA: Metadata = Metadata::new(helios_mesh::kinds::SIDECAR, "Sidecar").description("Two auxiliary GPIOs.");

    fn channels(&self) -> impl Iterator<Item = ChannelRef<'_>> {
        self.__helios_mesh_channels()
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
