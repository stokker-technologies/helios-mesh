/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Transport-independent request and response messages.

/* === Modules === */

#[macro_use]
mod conversion;
pub mod gateway;
pub mod mesh;
pub mod motion;
pub mod node;
pub mod operation;

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports
use serde::{Deserialize, Serialize};

// Local Imports
use crate::{
    error::Error,
    module::{ModuleEvent, ModuleRequest},
    node::{Accepted, ChannelId, EventId, InvocationId, InvocationState, NodeId, RequestId},
};

/* === Constants === */

pub const PROTOCOL_VERSION: u8 = 16;

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RequestEnvelope {
    pub version: u8,

    pub request_id: RequestId,

    pub destination: NodeId,

    pub request: Request,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ResponseEnvelope {
    pub version: u8,

    pub request_id: RequestId,

    pub response: Response,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub id: EventId,

    pub payload: EventPayload,
}

/// A terminal invocation state the node runtime reports, readable by gateways without any module.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InvocationEvent {
    pub invocation: InvocationId,

    pub channel: ChannelId,

    pub state: InvocationState,
}

/* === Enums === */

// Requests, Responses And Event Payloads Encode As A Stable One-Byte Identifier And A Body; See `operation`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Request {
    Node(node::Request),

    Gateway(gateway::Request),

    /// A module operation, opaque to every node but the one whose catalog assigned its identifier.
    Module(ModuleRequest),
}

#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Response {
    Node(node::Response),

    Gateway(gateway::Response),

    /// The invocations a module operation started.
    Accepted(Accepted),

    /// A module response body, decoded by the caller that knows which module it addressed.
    Module(crate::module::Payload),

    Error(Error),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventPayload {
    Invocation(InvocationEvent),

    Module(ModuleEvent),

    // An Event Kind From Newer Firmware; It Is Still Acknowledged So The Event Cursor Advances.
    Unknown { kind: u8 },
}

/* === Traits === */

/* === Implementations === */

impl EventPayload {
    /// The kind byte journals keep: `0x01` for invocations, the module's base slot for module events.
    #[must_use]
    pub const fn kind(&self) -> u8 {
        match self {
            Self::Invocation(_) => 0x01,
            Self::Module(event) => event.module,
            Self::Unknown { kind } => *kind,
        }
    }
}

impl Response {
    #[must_use]
    pub const fn is_success(&self) -> bool {
        !matches!(self, Self::Error(_))
    }

    /// A module response; a body too large for one packet is a firmware defect answered as `Unavailable`.
    pub fn module<T: Serialize + ?Sized>(response: &T) -> Self {
        crate::module::encode_payload(response).map_or_else(Self::Error, Self::Module)
    }
}

impl From<node::Request> for Request {
    fn from(request: node::Request) -> Self {
        Self::Node(request)
    }
}

impl From<gateway::Request> for Request {
    fn from(request: gateway::Request) -> Self {
        Self::Gateway(request)
    }
}

impl From<ModuleRequest> for Request {
    fn from(request: ModuleRequest) -> Self {
        Self::Module(request)
    }
}

impl From<node::Response> for Response {
    fn from(response: node::Response) -> Self {
        Self::Node(response)
    }
}

impl From<gateway::Response> for Response {
    fn from(response: gateway::Response) -> Self {
        Self::Gateway(response)
    }
}

impl From<Error> for Response {
    fn from(error: Error) -> Self {
        Self::Error(error)
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
