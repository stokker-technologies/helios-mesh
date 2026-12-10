/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// `helios.motion.move_together`: starts absolute turns on both channels at one instant, or none.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::future::{Future, ready};

// Third Party Imports
use embassy_time::{Duration, Instant};

// Local Imports
use super::super::{Requested, Rotator, jobs::Turn, record_admission};
use helios_mesh::{Accepted, Context, Handle, RequestError as Error, motion};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Handle<motion::MoveTogether> for Rotator {
    fn call(&mut self, cx: &mut Context<'_, Self>, request: motion::MoveTogether) -> impl Future<Output = Result<Accepted, Error>> {
        ready(self.together(cx, &request))
    }
}

impl Rotator {
    fn together(&self, cx: &Context<'_, Self>, request: &motion::MoveTogether) -> Result<Accepted, Error> {
        if request.moves.len() != 2 {
            return Err(Error::InvalidInput);
        }
        let start = Instant::now() + Duration::from_millis(20);
        for (index, movement) in request.moves.iter().enumerate() {
            if self.index(movement.channel)? != index || !self.channel(index).is_idle() {
                return Err(Error::Busy);
            }
            let motion::Target::Rotational { microdegrees } = movement.target else {
                return Err(Error::Unsupported);
            };
            self.channel(index).try_resources()?.validate(Requested::Absolute(microdegrees), movement.settings)?;
            self.channel(index).can_submit()?;
        }
        let mut accepted = Accepted::default();
        for (index, movement) in request.moves.iter().enumerate() {
            let motion::Target::Rotational { microdegrees } = movement.target else { unreachable!() };
            let target = self.channel(index).try_resources()?.validate(Requested::Absolute(microdegrees), movement.settings)?;
            let invocation = self.channel(index).submit(Turn {
                requested: Requested::Absolute(microdegrees),
                settings: movement.settings,
                start,
                active: None,
            })?;
            record_admission(cx, movement.channel, invocation.id(), target);
            let _ = accepted.invocations.push(helios_mesh::InvocationRef {
                channel: movement.channel,
                invocation: invocation.id(),
            });
        }
        Ok(accepted)
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
