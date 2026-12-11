/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// The gateway role: mesh brokerage with no role-owned request handling.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports

// Local Imports
use helios_mesh::{FirmwareVersion, Metadata, Node};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

pub struct Gateway;

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Node for Gateway {
    type Config = ();

    type Operations = ();

    type Events = ();

    const METADATA: Metadata = Metadata::new(helios_mesh::kinds::GATEWAY, "Gateway").description("Brokers mesh traffic for a USB host.");

    const VERSION: FirmwareVersion = FirmwareVersion::parse(env!("CARGO_PKG_VERSION"));
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
