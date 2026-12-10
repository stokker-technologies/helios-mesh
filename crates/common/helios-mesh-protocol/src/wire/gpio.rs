/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Auxiliary GPIO operations: `helios.gpio.configure` and `helios.gpio.pulse`.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports
use postcard_schema::Schema;
use serde::{Deserialize, Serialize};

// Local Imports
use crate::{
    contract::{Metadata, Operation, OperationDefinition},
    node::{Accepted, AuxGpioId, AuxGpioMode},
};

/* === Constants === */

/// The GPIO operations in the order the sidecar serves them.
pub const OPERATIONS: &[OperationDefinition] = &[Configure::DEFINITION, Pulse::DEFINITION];

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/// Sets an auxiliary GPIO's mode; the response echoes the mode now applied.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Schema)]
pub struct Configure {
    pub gpio: AuxGpioId,

    pub mode: AuxGpioMode,
}

/// Drives an auxiliary GPIO high for `duration_ms`, then low again; one invocation on the GPIO's channel.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Schema)]
pub struct Pulse {
    pub gpio: AuxGpioId,

    pub duration_ms: u32,
}

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Operation for Configure {
    type Request = Self;

    type Response = Self;

    const METADATA: Metadata = Metadata::new("helios.gpio.configure", "Configure GPIO").description("Sets an auxiliary GPIO's mode.");

    const WRITE: bool = true;
}

impl Operation for Pulse {
    type Request = Self;

    type Response = Accepted;

    const METADATA: Metadata = Metadata::new("helios.gpio.pulse", "Pulse GPIO").description("Drives an auxiliary GPIO high, then low.");

    const WRITE: bool = true;

    const INVOCATIONS: u8 = 1;
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
