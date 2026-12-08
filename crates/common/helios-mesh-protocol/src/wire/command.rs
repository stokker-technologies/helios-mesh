/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Stable wire identifiers for commands, responses, events and errors.
//
// Every value that crosses the wire starts with a one-byte identifier that is never reused. A schema change to
// anything an command carries gives that command a new identifier, so unchanged commands keep working across
// firmware versions, and a receiver answers an identifier it does not know with `Error::UnknownCommand`.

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

macro_rules! commands {
    ($($group:ident($module:ident)::$variant:ident = $id:literal, $path:literal, usb: $usb:literal, mesh: $mesh:literal, write: $write:literal;)*) => {
        /// Every request command, in identifier order.
        pub const COMMANDS: &[Command] = &[$(Command { id: $id, path: $path, usb: $usb, mesh: $mesh, write: $write }),*];

        $(
            impl CommandBody for $module::$variant {
                const COMMAND: &'static Command = match Command::find($id) {
                    Some(command) => command,
                    None => panic!("every command body has a table entry"),
                };
            }
        )*

        impl Request {
            /// The stable command this request addresses.
            #[must_use]
            pub const fn command(&self) -> &'static Command {
                // Exhaustive, so a request variant without an identifier fails to compile.
                let id = match self {
                    $(Self::$group($module::Request::$variant(_)) => $id,)*
                };
                match Command::find(id) {
                    Some(command) => command,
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

        tagged_deserialize!(Request, "a request command", |id, seq| match id {
            $($id => Ok(Request::$group($module::Request::$variant(body(&mut seq)?))),)*
            _ => Err(de::Error::custom("unknown command")),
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

/// A request command: its frozen identifier, path and access rules.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Command {
    pub id: u8,

    pub path: &'static str,

    pub usb: bool,

    pub mesh: bool,

    pub write: bool,
}

/// The commands a node serves, one bit per identifier below [`CommandSet::LIMIT`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct CommandSet([u8; 16]);

/* === Enums === */

/* === Traits === */

/// A request body addressed by exactly one command.
pub trait CommandBody {
    const COMMAND: &'static Command;
}

/* === Implementations === */

impl Command {
    #[must_use]
    pub const fn find(id: u8) -> Option<&'static Self> {
        let mut index = 0;
        while index < COMMANDS.len() {
            if COMMANDS[index].id == id {
                return Some(&COMMANDS[index]);
            }
            index += 1;
        }
        None
    }
}

impl CommandSet {
    pub const EMPTY: Self = Self([0; 16]);

    /// Command identifiers stay below this so every command fits the set `node/describe` carries.
    pub const LIMIT: u8 = 0x80;

    #[must_use]
    pub const fn with(mut self, command: &Command) -> Self {
        assert!(command.id < Self::LIMIT, "command identifiers stay below CommandSet::LIMIT");
        self.0[(command.id / 8) as usize] |= 1 << (command.id % 8);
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
    pub const fn contains(&self, command: &Command) -> bool {
        command.id < Self::LIMIT && self.0[(command.id / 8) as usize] & (1 << (command.id % 8)) != 0
    }

    /// The known commands in this set; identifiers this build does not define are skipped.
    pub fn iter(&self) -> impl Iterator<Item = &'static Command> + '_ {
        COMMANDS.iter().filter(|command| self.contains(command))
    }
}

commands! {
    Node(node)::Describe = 0x01, "node/describe", usb: true, mesh: true, write: false;
    Node(node)::Status = 0x02, "node/status", usb: true, mesh: true, write: false;
    Node(node)::Identify = 0x03, "node/identify", usb: true, mesh: true, write: false;
    Node(node)::ReadDiagnostics = 0x04, "node/diagnostics", usb: true, mesh: true, write: false;
    Node(node)::ReadJournal = 0x05, "node/journal", usb: true, mesh: true, write: false;
    Node(node)::OperationStatus = 0x06, "node/operation-status", usb: true, mesh: true, write: false;
    Node(node)::CancelOperation = 0x07, "node/cancel-operation", usb: true, mesh: true, write: true;
    Node(node)::ConfigureAuxGpio = 0x08, "aux-gpio/configure", usb: true, mesh: true, write: true;
    Node(node)::PulseAuxGpio = 0x09, "aux-gpio/pulse", usb: true, mesh: true, write: true;
    Node(node)::Restart = 0x0A, "node/restart", usb: true, mesh: true, write: true;
    Node(node)::Poll = 0x0B, "node/poll", usb: true, mesh: true, write: false;
    Gateway(gateway)::Nodes = 0x20, "gateway/nodes", usb: true, mesh: false, write: false;
    Motion(motion)::MoveTo = 0x30, "motion/move-to", usb: true, mesh: true, write: true;
    Motion(motion)::MoveRelative = 0x31, "motion/move-relative", usb: true, mesh: true, write: true;
    Motion(motion)::MoveTogether = 0x32, "motion/move-together", usb: true, mesh: true, write: true;
    Motion(motion)::Stop = 0x33, "motion/stop", usb: true, mesh: true, write: true;
    Motion(motion)::SetHome = 0x34, "motion/set-home", usb: true, mesh: true, write: true;
    Motion(motion)::Configure = 0x35, "motion/configure", usb: true, mesh: true, write: true;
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
            Self::Node(N::OperationStatus(body)) => tagged(serializer, 0x06, body),
            Self::Node(N::OperationCancelled(body)) => tagged(serializer, 0x07, body),
            Self::Node(N::AuxGpioConfigured { gpio, mode }) => tagged(serializer, 0x08, &(gpio, mode)),
            Self::Node(N::AuxGpioPulseScheduled { operation, gpio, duration_ms }) => {
                tagged(serializer, 0x09, &(operation, gpio, duration_ms))
            }
            Self::Node(N::RestartScheduled { bootloader }) => tagged(serializer, 0x0A, bootloader),
            Self::Node(N::Polled) => tagged(serializer, 0x0B, &()),
            Self::Gateway(gateway::Response::Nodes(body)) => tagged(serializer, 0x20, body),
            Self::Motion(motion::Response::Accepted { operation }) => tagged(serializer, 0x30, operation),
            Self::Motion(motion::Response::AcceptedTogether { operations }) => tagged(serializer, 0x32, operations),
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
        0x06 => N::OperationStatus(body(&mut seq)?).into(),
        0x07 => N::OperationCancelled(body(&mut seq)?).into(),
        0x08 => {
            let (gpio, mode) = body(&mut seq)?;
            N::AuxGpioConfigured { gpio, mode }.into()
        }
        0x09 => {
            let (operation, gpio, duration_ms) = body(&mut seq)?;
            N::AuxGpioPulseScheduled { operation, gpio, duration_ms }.into()
        }
        0x0A => N::RestartScheduled { bootloader: body(&mut seq)? }.into(),
        0x0B => N::Polled.into(),
        0x20 => gateway::Response::Nodes(body(&mut seq)?).into(),
        0x30 => motion::Response::Accepted { operation: body(&mut seq)? }.into(),
        0x32 => motion::Response::AcceptedTogether { operations: body(&mut seq)? }.into(),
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
            Self::Motion(M::Homed { channel, operation }) => tagged(serializer, 0x30, &(channel, operation)),
            Self::Motion(M::PositionReached {
                channel,
                operation,
                requested,
                actual,
                timing,
            }) => tagged(serializer, 0x31, &(channel, operation, requested, actual, timing)),
            Self::Motion(M::Stopped { channel, operation }) => tagged(serializer, 0x32, &(channel, operation)),
            Self::Motion(M::Failed { channel, operation }) => tagged(serializer, 0x33, &(channel, operation)),
            Self::Unknown { kind } => tagged(serializer, *kind, &()),
        }
    }
}

tagged_deserialize!(EventPayload readable ReadableEvent, "an event", |kind, seq| {
    use motion::Event as M;
    Ok(match kind {
        0x30 => {
            let (channel, operation) = body(&mut seq)?;
            EventPayload::Motion(M::Homed { channel, operation })
        }
        0x31 => {
            let (channel, operation, requested, actual, timing) = body(&mut seq)?;
            EventPayload::Motion(M::PositionReached {
                channel,
                operation,
                requested,
                actual,
                timing,
            })
        }
        0x32 => {
            let (channel, operation) = body(&mut seq)?;
            EventPayload::Motion(M::Stopped { channel, operation })
        }
        0x33 => {
            let (channel, operation) = body(&mut seq)?;
            EventPayload::Motion(M::Failed { channel, operation })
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
            Self::UnknownCommand => tagged(serializer, 0x0C, &()),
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
        0x0C => Error::UnknownCommand,
        // An Error Closes Its Frame, So A Newer Code's Payload Is Left Unread.
        code => Error::Unknown { code },
    })
});

/* === Public Functions === */

/// Whether a request frame body starting with this byte names a known command.
#[must_use]
pub const fn is_known_command(id: u8) -> bool {
    Command::find(id).is_some()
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
        node::{AuxGpioId, NodeId, OperationId, RequestId},
        wire::{Event, PROTOCOL_VERSION, mesh},
    };

    fn encode<T: Serialize>(value: &T) -> std::vec::Vec<u8> {
        postcard::to_allocvec(value).unwrap()
    }

    #[test]
    fn command_table_frozen() {
        let ids: std::vec::Vec<_> = COMMANDS.iter().map(|command| (command.id, command.path)).collect();
        // Identifiers are never reused or renumbered; append new commands with fresh identifiers.
        assert_eq!(
            ids,
            [
                (0x01, "node/describe"),
                (0x02, "node/status"),
                (0x03, "node/identify"),
                (0x04, "node/diagnostics"),
                (0x05, "node/journal"),
                (0x06, "node/operation-status"),
                (0x07, "node/cancel-operation"),
                (0x08, "aux-gpio/configure"),
                (0x09, "aux-gpio/pulse"),
                (0x0A, "node/restart"),
                (0x0B, "node/poll"),
                (0x20, "gateway/nodes"),
                (0x30, "motion/move-to"),
                (0x31, "motion/move-relative"),
                (0x32, "motion/move-together"),
                (0x33, "motion/stop"),
                (0x34, "motion/set-home"),
                (0x35, "motion/configure"),
            ]
        );
        assert_eq!(COMMANDS.iter().map(|command| command.id).collect::<BTreeSet<_>>().len(), COMMANDS.len());
        assert!(COMMANDS.iter().all(|command| command.id < 0x80 && command.id != RESPONSE_ERROR));
    }

    #[test]
    fn requests_lead_with_command() {
        let describe: Request = node::Describe.into();
        assert_eq!(encode(&describe), [0x01]);
        assert_eq!(describe.command().path, "node/describe");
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
    fn unknown_command_keeps_request_id() {
        let mut frame = cobs_frame(&[PROTOCOL_VERSION, 0x09, 0x00, 0x7E, 0x01, 0x02]);
        let header = RequestHeader {
            version: PROTOCOL_VERSION,
            request_id: RequestId(9),
            destination: NodeId(0),
        };
        assert_eq!(decode_request_frame(&mut frame), Ok(RequestFrame::Rejected { header, error: Error::UnknownCommand }));

        let mut malformed = cobs_frame(&[PROTOCOL_VERSION, 0x09, 0x00, 0x08]);
        assert_eq!(decode_request_frame(&mut malformed), Ok(RequestFrame::Rejected { header, error: Error::InvalidInput }));

        let mut foreign = cobs_frame(&[14, 0x09, 0x00, 0x00, 0x00]);
        let header = RequestHeader { version: 14, ..header };
        assert_eq!(decode_request_frame(&mut foreign), Ok(RequestFrame::Rejected { header, error: Error::UnsupportedVersion }));
    }

    #[test]
    fn mesh_unknown_command_rejected() {
        // Header, `Message::Request`, acknowledgment fields, then command 0x7E.
        let packet = [PROTOCOL_VERSION, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00, 0x00, 0x7E];
        let header = mesh::Header {
            version: PROTOCOL_VERSION,
            source: NodeId(1),
            session: crate::node::SessionId(2),
            destination: NodeId(3),
            request_id: RequestId(4),
        };
        assert_eq!(mesh::decode_frame(&packet), Ok(mesh::Frame::Rejected { header, error: Error::UnknownCommand }));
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
            node::Response::OperationCancelled(node::OperationSnapshot {
                id: OperationId(5),
                channel: node::ChannelId(1),
                state: node::OperationState::Stopped,
                error: None,
                cleanup_error: None,
            })
            .into(),
            node::Response::AuxGpioPulseScheduled {
                operation: OperationId(1),
                gpio: AuxGpioId(2),
                duration_ms: 3,
            }
            .into(),
            node::Response::RestartScheduled { bootloader: Some(node::Bootloader::Usb) }.into(),
            motion::Response::Accepted { operation: OperationId(4) }.into(),
            motion::Response::Configured.into(),
        ];
        for response in responses {
            assert_eq!(postcard::from_bytes::<Response>(&encode(&response)).unwrap(), response);
        }
    }

    #[test]
    fn command_set_frozen() {
        let set = CommandSet::EMPTY.with(node::Describe::COMMAND).with(motion::MoveTo::COMMAND);
        // One Bit Per Identifier, Least Significant First, Always Sixteen Bytes.
        let mut expected = [0; 16];
        expected[0] = 0b10;
        expected[6] = 0b1;
        assert_eq!(encode(&set), expected);
        assert!(set.contains(node::Describe::COMMAND) && !set.contains(node::Status::COMMAND));
        assert_eq!(set.iter().map(|command| command.path).collect::<std::vec::Vec<_>>(), ["node/describe", "motion/move-to"]);
        assert!(COMMANDS.iter().all(|command| command.id < CommandSet::LIMIT));
    }

    fn cobs_frame(raw: &[u8]) -> std::vec::Vec<u8> {
        let mut frame = std::vec![0; raw.len() + 2];
        let length = cobs::encode(raw, &mut frame);
        frame.truncate(length);
        frame.push(0);
        frame
    }
}
