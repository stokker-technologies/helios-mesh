/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Typed host-side request dispatch.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::fmt;

// Third Party Imports

// Local Imports
use crate::{
    diagnostics::{JournalPage, NodeDiagnostics},
    error::Error,
    gateway::{self, NodePage},
    motion,
    node::{self, InvocationId, InvocationSnapshot, MAX_CHANNELS, NodeDescription, NodeStatus},
    wire,
};

/* === Constants === */

/* === Macros === */

macro_rules! call {
    ($request:ty => $output:ty, $pattern:pat => $extract:expr) => {
        impl Call for $request {
            type Output = $output;

            fn decode(response: wire::Response) -> Result<Self::Output, CallError> {
                match response {
                    $pattern => Ok($extract),
                    wire::Response::Error(error) => Err(CallError::Rejected(error)),
                    _ => Err(CallError::UnexpectedResponse),
                }
            }
        }
    };
}

call!(node::Describe => NodeDescription,
    wire::Response::Node(node::Response::Description(description)) => description);

call!(node::Status => NodeStatus,
    wire::Response::Node(node::Response::Status(status)) => status);

call!(node::Identify => (),
    wire::Response::Node(node::Response::Identified) => ());

call!(node::ReadDiagnostics => NodeDiagnostics,
    wire::Response::Node(node::Response::Diagnostics(diagnostics)) => diagnostics);

call!(node::ReadJournal => JournalPage,
    wire::Response::Node(node::Response::Journal(page)) => page);

call!(node::CancelInvocation => InvocationSnapshot,
    wire::Response::Node(node::Response::InvocationCancelled(snapshot)) => snapshot);

call!(node::InvocationStatus => InvocationSnapshot,
    wire::Response::Node(node::Response::InvocationStatus(snapshot)) => snapshot);

call!(node::ConfigureAuxGpio => (),
    wire::Response::Node(node::Response::AuxGpioConfigured { .. }) => ());

call!(node::PulseAuxGpio => node::InvocationId,
    wire::Response::Node(node::Response::AuxGpioPulseScheduled { invocation, .. }) => invocation);

call!(node::Restart => (),
    wire::Response::Node(node::Response::RestartScheduled { .. }) => ());

call!(node::Poll => (),
    wire::Response::Node(node::Response::Polled) => ());

call!(gateway::Nodes => NodePage,
    wire::Response::Gateway(gateway::Response::Nodes(page)) => page);

call!(motion::MoveTo => InvocationId,
    wire::Response::Motion(motion::Response::Accepted { invocation }) => invocation);

call!(motion::MoveRelative => InvocationId,
    wire::Response::Motion(motion::Response::Accepted { invocation }) => invocation);

call!(motion::MoveTogether => heapless::Vec<InvocationId, MAX_CHANNELS>,
    wire::Response::Motion(motion::Response::AcceptedTogether { invocations }) => invocations);

call!(motion::Stop => InvocationId,
    wire::Response::Motion(motion::Response::Accepted { invocation }) => invocation);

call!(motion::SetHome => InvocationId,
    wire::Response::Motion(motion::Response::Accepted { invocation }) => invocation);

call!(motion::Configure => (),
    wire::Response::Motion(motion::Response::Configured) => ());

/* === Type Aliases === */

/* === Structs === */

/* === Enums === */

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CallError {
    Rejected(Error),

    UnexpectedResponse,
}

/* === Traits === */

pub trait Call: Into<wire::Request> {
    type Output;

    fn decode(response: wire::Response) -> Result<Self::Output, CallError>;
}

/* === Implementations === */

impl fmt::Display for CallError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rejected(error) => write!(formatter, "request rejected: {error:?}"),
            Self::UnexpectedResponse => formatter.write_str("response payload does not match the request"),
        }
    }
}

impl std::error::Error for CallError {}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulse_decodes_invocation() {
        let response = node::Response::AuxGpioPulseScheduled {
            invocation: crate::node::InvocationId(1),
            gpio: node::AuxGpioId(2),
            duration_ms: 60_000,
        }
        .into();
        assert_eq!(node::PulseAuxGpio::decode(response), Ok(node::InvocationId(1)));
    }

    #[test]
    fn decode_extracts_output() {
        let response = wire::Response::Motion(motion::Response::Accepted { invocation: InvocationId(7) });
        assert_eq!(motion::MoveTo::decode(response), Ok(InvocationId(7)));
    }

    #[test]
    fn decode_maps_errors() {
        let response = wire::Response::Error(Error::Busy);
        assert_eq!(node::Describe::decode(response), Err(CallError::Rejected(Error::Busy)));
    }

    #[test]
    fn decode_rejects_shapes() {
        let response = wire::Response::Node(node::Response::Identified);
        assert_eq!(node::Describe::decode(response), Err(CallError::UnexpectedResponse));
    }
}
