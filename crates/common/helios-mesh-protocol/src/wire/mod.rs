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
pub mod gpio;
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
    contract::{NodeEvent, OperationCall, Payload},
    error::Error,
    node::{ChannelId, EventId, InvocationId, InvocationState, NodeId, RequestId},
};

/* === Constants === */

pub const PROTOCOL_VERSION: u8 = 17;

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

/// A terminal invocation state the node runtime reports, readable by gateways without any node contract.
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

    /// A node operation, opaque to every node but the one whose catalog assigned its identifier.
    Operation(OperationCall),
}

#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Response {
    Node(node::Response),

    Gateway(gateway::Response),

    /// A node operation's response body, decoded by the caller that knows which operation it called.
    Operation(Payload),

    Error(Error),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventPayload {
    Invocation(InvocationEvent),

    Node(NodeEvent),

    // An Event Kind From Newer Firmware; It Is Still Acknowledged So The Event Cursor Advances.
    Unknown { kind: u8 },
}

/* === Traits === */

/* === Implementations === */

impl EventPayload {
    /// The kind byte journals keep: `0x01` for invocations, the node's event kind for node events.
    #[must_use]
    pub const fn kind(&self) -> u8 {
        match self {
            Self::Invocation(_) => 0x01,
            Self::Node(event) => event.kind,
            Self::Unknown { kind } => *kind,
        }
    }
}

impl Response {
    #[must_use]
    pub const fn is_success(&self) -> bool {
        !matches!(self, Self::Error(_))
    }

    /// An operation response; a body too large for one packet is a firmware defect answered as `Unavailable`.
    pub fn operation<T: Serialize + ?Sized>(response: &T) -> Self {
        crate::contract::encode_payload(response).map_or_else(Self::Error, Self::Operation)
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

impl From<OperationCall> for Request {
    fn from(request: OperationCall) -> Self {
        Self::Operation(request)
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
