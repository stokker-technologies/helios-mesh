/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// `helios.motion.move_relative`: turns one channel by a delta.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::future::{Future, ready};

// Third Party Imports
use embassy_time::{Duration, Instant};

// Local Imports
use super::super::{Requested, Rotator};
use helios_mesh::{Accepted, Context, Handle, RequestError as Error, motion};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Handle<motion::MoveRelative> for Rotator {
    fn call(&mut self, cx: &mut Context<'_, Self>, request: motion::MoveRelative) -> impl Future<Output = Result<Accepted, Error>> {
        let motion::Delta::Rotational { microdegrees } = request.delta else {
            return ready(Err(Error::Unsupported));
        };
        ready(self.submit_turn(
            cx,
            request.channel,
            Requested::Relative(microdegrees),
            request.settings,
            Instant::now() + Duration::from_millis(20),
        ))
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
