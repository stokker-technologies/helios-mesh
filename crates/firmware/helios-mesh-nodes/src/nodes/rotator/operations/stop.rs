/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// `helios.motion.stop`: cancels a channel's queued work and stops its motor.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::future::{Future, ready};

// Third Party Imports

// Local Imports
use super::super::{Rotator, jobs::Stop};
use helios_mesh::{Accepted, Context, Handle, RequestError as Error, motion};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Handle<motion::Stop> for Rotator {
    fn call(&mut self, _cx: &mut Context<'_, Self>, request: motion::Stop) -> impl Future<Output = Result<Accepted, Error>> {
        ready(self.stop(request.channel))
    }
}

impl Rotator {
    fn stop(&self, channel: helios_mesh::ChannelId) -> Result<Accepted, Error> {
        let index = self.index(channel)?;
        self.channel(index).cancel_all();
        let invocation = self.channel(index).submit(Stop { active: false })?;
        Ok(Accepted::one(channel, invocation.id()))
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
