/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// `helios.motion.set_home`: homes one configured channel.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::future::{Future, ready};

// Third Party Imports

// Local Imports
use super::super::{Rotator, jobs::Home};
use helios_mesh::{Accepted, Context, Handle, RequestError as Error, motion};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Handle<motion::SetHome> for Rotator {
    fn call(&mut self, _cx: &mut Context<'_, Self>, request: motion::SetHome) -> impl Future<Output = Result<Accepted, Error>> {
        ready(self.home(request.channel))
    }
}

impl Rotator {
    fn home(&self, channel: helios_mesh::ChannelId) -> Result<Accepted, Error> {
        let index = self.index(channel)?;
        if self.channel(index).try_resources()?.configuration.is_none() {
            return Err(Error::Conflict);
        }
        let invocation = self.channel(index).submit(Home { active: false })?;
        Ok(Accepted::one(channel, invocation.id()))
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
