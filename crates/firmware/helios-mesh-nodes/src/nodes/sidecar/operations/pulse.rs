/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// `helios.gpio.pulse`: drives an owned auxiliary GPIO high for a while, as one invocation on its channel.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::future::{Future, ready};

// Third Party Imports

// Local Imports
use super::super::{Sidecar, jobs::Pulse};
use helios_mesh::{Accepted, ChannelId, Context, Handle, RequestError, gpio};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Handle<gpio::Pulse> for Sidecar {
    fn call(&mut self, _cx: &mut Context<'_, Self>, request: gpio::Pulse) -> impl Future<Output = Result<Accepted, RequestError>> {
        ready(self.pulse(request))
    }
}

impl Sidecar {
    fn pulse(&self, request: gpio::Pulse) -> Result<Accepted, RequestError> {
        let invocation = self.channel(request.gpio)?.submit(Pulse::new(request.duration_ms)?)?;
        // Each auxiliary GPIO owns the channel with its number.
        Ok(Accepted::one(ChannelId(request.gpio.0), invocation.id()))
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
