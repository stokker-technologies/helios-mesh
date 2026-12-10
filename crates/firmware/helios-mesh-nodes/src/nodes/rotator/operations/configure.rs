/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// `helios.motion.configure`: applies a stepper configuration to both channels while they are idle.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::future::{Future, ready};

// Third Party Imports

// Local Imports
use super::super::{CHANNELS, Config, Rotator};
use helios_mesh::{Context, Handle, Node, RequestError as Error, motion};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Handle<motion::Configure> for Rotator {
    fn call(&mut self, _cx: &mut Context<'_, Self>, request: motion::Configure) -> impl Future<Output = Result<motion::Response, Error>> {
        ready(self.configure(&request))
    }
}

impl Rotator {
    fn configure(&self, request: &motion::Configure) -> Result<motion::Response, Error> {
        self.index(CHANNELS[0])?;
        let config = Config::try_from(&request.configuration).map_err(|_| Error::InvalidInput)?;
        if self.channels().any(|channel| !channel.is_idle()) {
            return Err(Error::Busy);
        }
        let mut first = self.channel_1.try_resources()?;
        let mut second = self.channel_2.try_resources()?;
        if first.faulted || second.faulted {
            return Err(Error::Unavailable);
        }
        // Both locks exclude other producers; the driver can only free space.
        if !first.motor.can_accept() || !second.motor.can_accept() {
            return Err(Error::Busy);
        }
        for (index, channel) in [&mut *first, &mut *second].into_iter().enumerate() {
            channel.motor.try_reconfigure(config.motor(index)).map_err(|_| Error::Busy)?;
            channel.configuration = Some(config.steppers[index]);
            channel.homed = false;
            channel.position = 0;
        }
        Ok(motion::Response::Configured)
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
