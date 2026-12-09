/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Node chassis shared by every Helios Mesh firmware binary.

#![cfg_attr(not(feature = "std"), no_std)]

/* === Modules === */

pub mod boot;
pub mod diagnostics;
pub mod error;
pub mod identity;
pub mod jobs;
pub mod journal;
pub mod mesh;
pub mod node;
pub mod platform;
pub mod transport;
pub mod ui;

/* === Re-Exports === */

pub use error::{Error, Result};

/* === Imports === */

// Standard Library Imports

// Third Party Imports

// Local Imports

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/* === Enums === */

/* === Traits === */

/* === Implementations === */

/* === Public Functions === */

/* === Private Functions === */

#[cfg(test)]
mod testing {
    use helios_mesh_protocol::{
        module::{MODULE_BASE, Module, ModuleOperation, ModuleRequest},
        motion::Motion,
        wire::Request,
    };

    /// A motion operation addressed to the first module slot, as on the rotator.
    #[expect(clippy::needless_pass_by_value, reason = "Tests build operations inline.")]
    pub(crate) fn motion_request<O: ModuleOperation>(operation: O) -> Request {
        Request::Module(ModuleRequest::new(&Motion::DEFINITION.slot(MODULE_BASE), &operation).unwrap())
    }
}

/* === Tests === */
