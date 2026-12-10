/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// `helios.gpio.configure`: sets an owned auxiliary GPIO's mode.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::future::{Future, ready};

// Third Party Imports

// Local Imports
use super::super::Sidecar;
use helios_mesh::{Context, Handle, RequestError, gpio};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Handle<gpio::Configure> for Sidecar {
    fn call(
        &mut self, _cx: &mut Context<'_, Self>, request: gpio::Configure,
    ) -> impl Future<Output = Result<gpio::Configure, RequestError>> {
        ready(self.channel(request.gpio).and_then(|channel| channel.try_resources()?.set(request.mode)).map(|()| request))
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
