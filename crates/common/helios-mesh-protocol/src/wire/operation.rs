/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Stable wire identifiers for operations, responses, events and errors.
//
// Every value that crosses the wire starts with a one-byte identifier that is never reused. A schema change to
// anything an operation carries gives that operation a new identifier, so unchanged operations keep working across
// firmware versions, and a receiver answers an identifier it does not know with `Error::UnknownOperation`.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::fmt;

// Third Party Imports
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, SeqAccess, Visitor},
    ser::SerializeTuple,
};

// Local Imports
use super::{EventPayload, Request, Response, gateway, motion, node};
use crate::error::Error;

/* === Constants === */

const RESPONSE_ERROR: u8 = 0x7F;

/* === Macros === */

macro_rules! operations {
    ($($group:ident($module:ident)::$variant:ident = $id:literal, $name:literal, usb: $usb:literal, mesh: $mesh:literal, write: $write:literal;)*) => {
        /// Every request operation, in identifier order.
        pub const OPERATIONS: &[Operation] = &[$(Operation { id: $id, name: $name, usb: $usb, mesh: $mesh, write: $write }),*];

        $(
            impl OperationRequest for $module::$variant {
                const OPERATION: &'static Operation = match Operation::find($id) {
                    Some(operation) => operation,
                    None => panic!("every operation body has a table entry"),
                };
            }
        )*

        impl Request {
            /// The stable operation this request addresses.
            #[must_use]
            pub const fn operation(&self) -> &'static Operation {
                // Exhaustive, so a request variant without an identifier fails to compile.
                let id = match self {
                    $(Self::$group($module::Request::$variant(_)) => $id,)*
                };
                match Operation::find(id) {
                    Some(operation) => operation,
                    None => panic!("every request variant has a table entry"),
                }
            }
        }

        impl Serialize for Request {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                match self {
                    $(Self::$group($module::Request::$variant(body)) => tagged(serializer, $id, body),)*
                }
            }
        }

        tagged_deserialize!(Request, "a request operation", |id, seq| match id {
            $($id => Ok(Request::$group($module::Request::$variant(body(&mut seq)?))),)*
            _ => Err(de::Error::custom("unknown operation")),
        });
    };
}

macro_rules! tagged_deserialize {
    ($type:ident $(readable $mirror:ident)?, $expecting:literal, |$id:ident, $seq:ident| $decode:expr) => {
        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                struct Tagged;

                impl<'de> Visitor<'de> for Tagged {
                    type Value = $type;

                    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                        formatter.write_str($expecting)
                    }

                    fn visit_seq<A: SeqAccess<'de>>(self, mut $seq: A) -> Result<$type, A::Error> {
                        let $id: u8 = body(&mut $seq)?;
                        $decode
                    }
                }

                $(
                    if deserializer.is_human_readable() {
                        return $mirror::deserialize(deserializer).map(Into::into);
                    }
                )?
                deserializer.deserialize_tuple(2, Tagged)
            }
        }
    };
}

/* === Type Aliases === */

/* === Structs === */

/// A request operation: its frozen identifier, name and access rules.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Operation {
    pub id: u8,

    pub name: &'static str,

    pub usb: bool,

    pub mesh: bool,

    pub write: bool,
}

/// The operations a node serves, one bit per identifier below [`OperationSet::LIMIT`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct OperationSet([u8; 16]);

/* === Enums === */

/* === Traits === */

/// A request body addressed by exactly one operation.
pub trait OperationRequest {
    const OPERATION: &'static Operation;
}

/* === Implementations === */

impl Operation {
    #[must_use]
    pub const fn find(id: u8) -> Option<&'static Self> {
        let mut index = 0;
        while index < OPERATIONS.len() {
            if OPERATIONS[index].id == id {
                return Some(&OPERATIONS[index]);
            }
            index += 1;
        }
        None
    }
}

impl OperationSet {
    pub const EMPTY: Self = Self([0; 16]);

    /// Operation identifiers stay below this so every operation fits the set `node/describe` carries.
    pub const LIMIT: u8 = 0x80;

    #[must_use]
    pub const fn with(mut self, operation: &Operation) -> Self {
        assert!(operation.id < Self::LIMIT, "operation identifiers stay below OperationSet::LIMIT");
        self.0[(operation.id / 8) as usize] |= 1 << (operation.id % 8);
        self
    }

    #[must_use]
    pub const fn union(mut self, other: Self) -> Self {
        let mut index = 0;
        while index < self.0.len() {
            self.0[index] |= other.0[index];
            index += 1;
        }
        self
    }

    #[must_use]
    pub const fn contains(&self, operation: &Operation) -> bool {
        operation.id < Self::LIMIT && self.0[(operation.id / 8) as usize] & (1 << (operation.id % 8)) != 0
    }

    /// The known operations in this set; identifiers this build does not define are skipped.
    pub fn iter(&self) -> impl Iterator<Item = &'static Operation> + '_ {
        OPERATIONS.iter().filter(|operation| self.contains(operation))
    }
}

operations! {
    Node(node)::Describe = 0x01, "node.describe", usb: true, mesh: true, write: false;
    Node(node)::Status = 0x02, "node.status", usb: true, mesh: true, write: false;
    Node(node)::Identify = 0x03, "node.identify", usb: true, mesh: true, write: false;
    Node(node)::ReadDiagnostics = 0x04, "node.diagnostics", usb: true, mesh: true, write: false;
    Node(node)::ReadJournal = 0x05, "node.journal", usb: true, mesh: true, write: false;
    Node(node)::InvocationStatus = 0x06, "node.invocation_status", usb: true, mesh: true, write: false;
    Node(node)::CancelInvocation = 0x07, "node.cancel_invocation", usb: true, mesh: true, write: true;
    Node(node)::ConfigureAuxGpio = 0x08, "aux_gpio.configure", usb: true, mesh: true, write: true;
    Node(node)::PulseAuxGpio = 0x09, "aux_gpio.pulse", usb: true, mesh: true, write: true;
    Node(node)::Restart = 0x0A, "node.restart", usb: true, mesh: true, write: true;
    Node(node)::Poll = 0x0B, "node.poll", usb: true, mesh: true, write: false;
    Gateway(gateway)::Nodes = 0x20, "gateway.nodes", usb: true, mesh: false, write: false;
    Motion(motion)::MoveTo = 0x30, "motion.move_to", usb: true, mesh: true, write: true;
    Motion(motion)::MoveRelative = 0x31, "motion.move_relative", usb: true, mesh: true, write: true;
    Motion(motion)::MoveTogether = 0x32, "motion.move_together", usb: true, mesh: true, write: true;
    Motion(motion)::Stop = 0x33, "motion.stop", usb: true, mesh: true, write: true;
    Motion(motion)::SetHome = 0x34, "motion.set_home", usb: true, mesh: true, write: true;
    Motion(motion)::Configure = 0x35, "motion.configure", usb: true, mesh: true, write: true;
}

impl Serialize for Response {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use node::Response as N;
        match self {
            Self::Node(N::Description(body)) => tagged(serializer, 0x01, body),
            Self::Node(N::Status(body)) => tagged(serializer, 0x02, body),
            Self::Node(N::Identified) => tagged(serializer, 0x03, &()),
            Self::Node(N::Diagnostics(body)) => tagged(serializer, 0x04, body),
            Self::Node(N::Journal(body)) => tagged(serializer, 0x05, body),
            Self::Node(N::InvocationStatus(body)) => tagged(serializer, 0x06, body),
            Self::Node(N::InvocationCancelled(body)) => tagged(serializer, 0x07, body),
            Self::Node(N::AuxGpioConfigured { gpio, mode }) => tagged(serializer, 0x08, &(gpio, mode)),
            Self::Node(N::AuxGpioPulseScheduled { invocation, gpio, duration_ms }) => {
                tagged(serializer, 0x09, &(invocation, gpio, duration_ms))
            }
            Self::Node(N::RestartScheduled { bootloader }) => tagged(serializer, 0x0A, bootloader),
            Self::Node(N::Polled) => tagged(serializer, 0x0B, &()),
            Self::Gateway(gateway::Response::Nodes(body)) => tagged(serializer, 0x20, body),
            Self::Motion(motion::Response::Accepted { invocation }) => tagged(serializer, 0x30, invocation),
            Self::Motion(motion::Response::AcceptedTogether { invocations }) => tagged(serializer, 0x32, invocations),
            Self::Motion(motion::Response::Configured) => tagged(serializer, 0x35, &()),
            Self::Error(error) => tagged(serializer, RESPONSE_ERROR, error),
        }
    }
}

tagged_deserialize!(Response, "a response", |id, seq| {
    use node::Response as N;
    Ok(match id {
        0x01 => N::Description(body(&mut seq)?).into(),
        0x02 => N::Status(body(&mut seq)?).into(),
        0x03 => N::Identified.into(),
        0x04 => N::Diagnostics(body(&mut seq)?).into(),
        0x05 => N::Journal(body(&mut seq)?).into(),
        0x06 => N::InvocationStatus(body(&mut seq)?).into(),
        0x07 => N::InvocationCancelled(body(&mut seq)?).into(),
        0x08 => {
            let (gpio, mode) = body(&mut seq)?;
            N::AuxGpioConfigured { gpio, mode }.into()
        }
        0x09 => {
            let (invocation, gpio, duration_ms) = body(&mut seq)?;
            N::AuxGpioPulseScheduled { invocation, gpio, duration_ms }.into()
        }
        0x0A => N::RestartScheduled { bootloader: body(&mut seq)? }.into(),
        0x0B => N::Polled.into(),
        0x20 => gateway::Response::Nodes(body(&mut seq)?).into(),
        0x30 => motion::Response::Accepted { invocation: body(&mut seq)? }.into(),
        0x32 => motion::Response::AcceptedTogether { invocations: body(&mut seq)? }.into(),
        0x35 => motion::Response::Configured.into(),
        RESPONSE_ERROR => Response::Error(body(&mut seq)?),
        _ => return Err(de::Error::custom("unknown response")),
    })
});

/// The derived, self-describing shape journals keep in JSON; only compact binary encodings use identifiers.
#[derive(Serialize, Deserialize)]
#[serde(rename = "EventPayload")]
enum ReadableEvent {
    Motion(motion::Event),

    Unknown { kind: u8 },
}

impl From<ReadableEvent> for EventPayload {
    fn from(event: ReadableEvent) -> Self {
        match event {
            ReadableEvent::Motion(event) => Self::Motion(event),
            ReadableEvent::Unknown { kind } => Self::Unknown { kind },
        }
    }
}

impl Serialize for EventPayload {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use motion::Event as M;
        if serializer.is_human_readable() {
            return match *self {
                Self::Motion(event) => ReadableEvent::Motion(event),
                Self::Unknown { kind } => ReadableEvent::Unknown { kind },
            }
            .serialize(serializer);
        }
        match self {
            Self::Motion(M::Homed { channel, invocation }) => tagged(serializer, 0x30, &(channel, invocation)),
            Self::Motion(M::PositionReached {
                channel,
                invocation,
                requested,
                actual,
                timing,
            }) => tagged(serializer, 0x31, &(channel, invocation, requested, actual, timing)),
            Self::Motion(M::Stopped { channel, invocation }) => tagged(serializer, 0x32, &(channel, invocation)),
            Self::Motion(M::Failed { channel, invocation }) => tagged(serializer, 0x33, &(channel, invocation)),
            Self::Unknown { kind } => tagged(serializer, *kind, &()),
        }
    }
}

tagged_deserialize!(EventPayload readable ReadableEvent, "an event", |kind, seq| {
    use motion::Event as M;
    Ok(match kind {
        0x30 => {
            let (channel, invocation) = body(&mut seq)?;
            EventPayload::Motion(M::Homed { channel, invocation })
        }
        0x31 => {
            let (channel, invocation, requested, actual, timing) = body(&mut seq)?;
            EventPayload::Motion(M::PositionReached {
                channel,
                invocation,
                requested,
                actual,
                timing,
            })
        }
        0x32 => {
            let (channel, invocation) = body(&mut seq)?;
            EventPayload::Motion(M::Stopped { channel, invocation })
        }
        0x33 => {
            let (channel, invocation) = body(&mut seq)?;
            EventPayload::Motion(M::Failed { channel, invocation })
        }
        kind => EventPayload::Unknown { kind },
    })
});

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::InvalidInput => tagged(serializer, 0x01, &()),
            Self::AuxGpio { gpio, reason } => tagged(serializer, 0x02, &(gpio, reason)),
            Self::Unsupported => tagged(serializer, 0x03, &()),
            Self::Unauthorized => tagged(serializer, 0x04, &()),
            Self::NotFound => tagged(serializer, 0x05, &()),
            Self::Busy => tagged(serializer, 0x06, &()),
            Self::Conflict => tagged(serializer, 0x07, &()),
            Self::BoundElsewhere { gateway } => tagged(serializer, 0x08, gateway),
            Self::Unavailable => tagged(serializer, 0x09, &()),
            Self::UnsupportedVersion => tagged(serializer, 0x0A, &()),
            Self::DuplicateRequestConflict => tagged(serializer, 0x0B, &()),
            Self::UnknownOperation => tagged(serializer, 0x0C, &()),
            Self::Unknown { code } => tagged(serializer, *code, &()),
        }
    }
}

tagged_deserialize!(Error, "an error", |code, seq| {
    Ok(match code {
        0x01 => Error::InvalidInput,
        0x02 => {
            let (gpio, reason) = body(&mut seq)?;
            Error::AuxGpio { gpio, reason }
        }
        0x03 => Error::Unsupported,
        0x04 => Error::Unauthorized,
        0x05 => Error::NotFound,
        0x06 => Error::Busy,
        0x07 => Error::Conflict,
        0x08 => Error::BoundElsewhere { gateway: body(&mut seq)? },
        0x09 => Error::Unavailable,
        0x0A => Error::UnsupportedVersion,
        0x0B => Error::DuplicateRequestConflict,
        0x0C => Error::UnknownOperation,
        // An Error Closes Its Frame, So A Newer Code's Payload Is Left Unread.
        code => Error::Unknown { code },
    })
});

/* === Public Functions === */

/// Whether a request frame body starting with this byte names a known operation.
#[must_use]
pub const fn is_known_operation(id: u8) -> bool {
    Operation::find(id).is_some()
}

/* === Private Functions === */

fn tagged<S: Serializer, T: Serialize + ?Sized>(serializer: S, id: u8, body: &T) -> Result<S::Ok, S::Error> {
    let mut tuple = serializer.serialize_tuple(2)?;
    tuple.serialize_element(&id)?;
    tuple.serialize_element(body)?;
    tuple.end()
}

fn body<'de, A: SeqAccess<'de>, T: Deserialize<'de>>(seq: &mut A) -> Result<T, A::Error> {
    seq.next_element()?.ok_or_else(|| de::Error::custom("missing tagged body"))
}

/* === Tests === */

#[cfg(test)]
mod tests {
    extern crate std;

    use std::collections::BTreeSet;

    use super::*;
    use crate::{
        codec::{RequestFrame, RequestHeader, decode_request_frame},
        node::{AuxGpioId, InvocationId, NodeId, RequestId},
        wire::{Event, PROTOCOL_VERSION, mesh},
    };

    fn encode<T: Serialize>(value: &T) -> std::vec::Vec<u8> {
        postcard::to_allocvec(value).unwrap()
    }

    #[test]
    fn operation_table_frozen() {
        let ids: std::vec::Vec<_> = OPERATIONS.iter().map(|operation| (operation.id, operation.name)).collect();
        // Identifiers are never reused or renumbered; append new operations with fresh identifiers.
        assert_eq!(
            ids,
            [
                (0x01, "node.describe"),
                (0x02, "node.status"),
                (0x03, "node.identify"),
                (0x04, "node.diagnostics"),
                (0x05, "node.journal"),
                (0x06, "node.invocation_status"),
                (0x07, "node.cancel_invocation"),
                (0x08, "aux_gpio.configure"),
                (0x09, "aux_gpio.pulse"),
                (0x0A, "node.restart"),
                (0x0B, "node.poll"),
                (0x20, "gateway.nodes"),
                (0x30, "motion.move_to"),
                (0x31, "motion.move_relative"),
                (0x32, "motion.move_together"),
                (0x33, "motion.stop"),
                (0x34, "motion.set_home"),
                (0x35, "motion.configure"),
            ]
        );
        assert_eq!(OPERATIONS.iter().map(|operation| operation.id).collect::<BTreeSet<_>>().len(), OPERATIONS.len());
        assert!(OPERATIONS.iter().all(|operation| operation.id < 0x80 && operation.id != RESPONSE_ERROR));
        // Names Follow The Harmos Operation Grammar: Dotted `[a-z][a-z0-9_]*` Segments.
        let segment = |part: &str| {
            part.starts_with(|c: char| c.is_ascii_lowercase())
                && part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        };
        assert!(OPERATIONS.iter().all(|operation| operation.name.split('.').all(segment)));
    }

    #[test]
    fn requests_lead_with_operation() {
        let describe: Request = node::Describe.into();
        assert_eq!(encode(&describe), [0x01]);
        assert_eq!(describe.operation().name, "node.describe");
        let read: Request = node::ReadJournal { after_sequence: 5 }.into();
        assert_eq!(encode(&read)[0], 0x05);
        assert_eq!(postcard::from_bytes::<Request>(&encode(&read)).unwrap(), read);
        assert!(postcard::from_bytes::<Request>(&[0x7E]).is_err());
    }

    #[test]
    fn header_bytes_frozen() {
        // Version, request ID and destination open every request frame, exactly as in wire version 14.
        let envelope = crate::wire::RequestEnvelope {
            version: PROTOCOL_VERSION,
            request_id: RequestId(300),
            destination: NodeId(7),
            request: node::Poll.into(),
        };
        assert_eq!(encode(&envelope), [PROTOCOL_VERSION, 0xAC, 0x02, 0x07, 0x0B]);
    }

    #[test]
    fn unknown_operation_keeps_request_id() {
        let mut frame = cobs_frame(&[PROTOCOL_VERSION, 0x09, 0x00, 0x7E, 0x01, 0x02]);
        let header = RequestHeader {
            version: PROTOCOL_VERSION,
            request_id: RequestId(9),
            destination: NodeId(0),
        };
        assert_eq!(decode_request_frame(&mut frame), Ok(RequestFrame::Rejected { header, error: Error::UnknownOperation }));

        let mut malformed = cobs_frame(&[PROTOCOL_VERSION, 0x09, 0x00, 0x08]);
        assert_eq!(decode_request_frame(&mut malformed), Ok(RequestFrame::Rejected { header, error: Error::InvalidInput }));

        let mut foreign = cobs_frame(&[14, 0x09, 0x00, 0x00, 0x00]);
        let header = RequestHeader { version: 14, ..header };
        assert_eq!(decode_request_frame(&mut foreign), Ok(RequestFrame::Rejected { header, error: Error::UnsupportedVersion }));
    }

    #[test]
    fn mesh_unknown_operation_rejected() {
        // Header, `Message::Request`, acknowledgment fields, then operation 0x7E.
        let packet = [PROTOCOL_VERSION, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00, 0x00, 0x7E];
        let header = mesh::Header {
            version: PROTOCOL_VERSION,
            source: NodeId(1),
            session: crate::node::SessionId(2),
            destination: NodeId(3),
            request_id: RequestId(4),
        };
        assert_eq!(mesh::decode_frame(&packet), Ok(mesh::Frame::Rejected { header, error: Error::UnknownOperation }));
    }

    #[test]
    fn newer_codes_decode_as_unknown() {
        assert_eq!(postcard::from_bytes::<Error>(&[0x60]).unwrap(), Error::Unknown { code: 0x60 });
        assert_eq!(postcard::from_bytes::<EventPayload>(&[0x60, 0x01]).unwrap(), EventPayload::Unknown { kind: 0x60 });
        let response = Response::Error(Error::BoundElsewhere { gateway: NodeId(5) });
        assert_eq!(encode(&response), [RESPONSE_ERROR, 0x08, 0x05]);
        assert_eq!(postcard::from_bytes::<Response>(&encode(&response)).unwrap(), response);
    }

    #[test]
    fn unknown_event_keeps_response() {
        // The event closes the mesh response, so an unknown kind never hides the response before it.
        let event = Event {
            id: crate::node::EventId(3),
            payload: EventPayload::Unknown { kind: 0x60 },
        };
        let message = mesh::Message::Response {
            response: node::Response::Polled.into(),
            event: Some(event),
        };
        assert_eq!(postcard::from_bytes::<mesh::Message>(&encode(&message)).unwrap(), message);
    }

    #[test]
    fn responses_roundtrip() {
        let responses: [Response; 5] = [
            node::Response::InvocationCancelled(node::InvocationSnapshot {
                id: InvocationId(5),
                channel: node::ChannelId(1),
                state: node::InvocationState::Stopped,
                error: None,
                cleanup_error: None,
            })
            .into(),
            node::Response::AuxGpioPulseScheduled {
                invocation: InvocationId(1),
                gpio: AuxGpioId(2),
                duration_ms: 3,
            }
            .into(),
            node::Response::RestartScheduled { bootloader: Some(node::Bootloader::Usb) }.into(),
            motion::Response::Accepted { invocation: InvocationId(4) }.into(),
            motion::Response::Configured.into(),
        ];
        for response in responses {
            assert_eq!(postcard::from_bytes::<Response>(&encode(&response)).unwrap(), response);
        }
    }

    #[test]
    fn operation_set_frozen() {
        let set = OperationSet::EMPTY.with(node::Describe::OPERATION).with(motion::MoveTo::OPERATION);
        // One Bit Per Identifier, Least Significant First, Always Sixteen Bytes.
        let mut expected = [0; 16];
        expected[0] = 0b10;
        expected[6] = 0b1;
        assert_eq!(encode(&set), expected);
        assert!(set.contains(node::Describe::OPERATION) && !set.contains(node::Status::OPERATION));
        assert_eq!(set.iter().map(|operation| operation.name).collect::<std::vec::Vec<_>>(), ["node.describe", "motion.move_to"]);
        assert!(OPERATIONS.iter().all(|operation| operation.id < OperationSet::LIMIT));
    }

    fn cobs_frame(raw: &[u8]) -> std::vec::Vec<u8> {
        let mut frame = std::vec![0; raw.len() + 2];
        let length = cobs::encode(raw, &mut frame);
        frame.truncate(length);
        frame.push(0);
        frame
    }
}
