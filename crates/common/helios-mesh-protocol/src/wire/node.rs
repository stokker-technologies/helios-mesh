/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Shared identity, status, GPIO payloads, and invocation lifecycle requests.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::fmt;

// Third Party Imports
use postcard_schema::Schema;
use serde::{Deserialize, Serialize};

// Local Imports
use crate::{
    diagnostics::{JournalPage, NodeDiagnostics},
    module::ModuleCatalog,
    nodes::NodeKind,
    satellite::{MAX_SATELLITES, SatelliteReport},
};

/* === Constants === */

pub const MAX_CHANNELS: usize = 4;
pub const MAX_NODE_LABEL: usize = 24;
pub const AUX_GPIO_COUNT: usize = 4;
const AUX_GPIO_MAX_ID: u8 = 4;
pub const MAX_AUX_GPIO_PULSE_MS: u32 = 60_000;

/* === Macros === */

include!(concat!(env!("OUT_DIR"), "/firmware-version.rs"));

wrap_requests!(
    Node: Describe,
    Status,
    Identify,
    ReadDiagnostics,
    ReadJournal,
    InvocationStatus,
    CancelInvocation,
    ConfigureAuxGpio,
    PulseAuxGpio,
    Restart,
    Poll,
    Modules,
);

/* === Type Aliases === */

pub type NodeLabel = heapless::String<MAX_NODE_LABEL>;

/* === Structs === */

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuxGpioConfigured {
    pub gpio: AuxGpioId,

    pub mode: AuxGpioMode,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuxGpioPulseScheduled {
    pub invocation: InvocationId,

    pub gpio: AuxGpioId,

    pub duration_ms: u32,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[repr(transparent)]
pub struct NodeId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[repr(transparent)]
pub struct SessionId(pub u16);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize, Schema)]
#[repr(transparent)]
pub struct ChannelId(pub u8);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[repr(transparent)]
pub struct AuxGpioId(pub u8);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[repr(transparent)]
pub struct RequestId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize, Schema)]
#[repr(transparent)]
pub struct InvocationId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[repr(transparent)]
pub struct EventId(pub u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FirmwareVersion {
    pub major: u8,

    pub minor: u8,

    pub patch: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NodeInfo {
    /// A dotted label such as `helios.rotator`; capabilities come from operations and modules, never from the kind.
    pub kind: NodeKind,

    pub id: NodeId,

    pub firmware: FirmwareVersion,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NodeSummary {
    pub info: NodeInfo,

    pub silent_for_s: u16,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NodeDescription {
    pub info: NodeInfo,

    pub satellites: heapless::Vec<SatelliteReport, MAX_SATELLITES>,

    /// The runtime operations this node serves; `node.modules` lists the modules it composes.
    pub operations: super::operation::OperationSet,
}

/// One invocation an operation started, named with the channel it runs on.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct InvocationRef {
    pub channel: ChannelId,

    pub invocation: InvocationId,
}

/// The invocations a module operation started; gateways track them without decoding the module.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Accepted {
    pub invocations: heapless::Vec<InvocationRef, MAX_CHANNELS>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NodeStatus {
    pub info: NodeInfo,

    pub auxiliary_gpio: [AuxGpioMode; AUX_GPIO_COUNT],

    pub auxiliary_gpio_access: [AuxGpioAccess; AUX_GPIO_COUNT],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InvocationSnapshot {
    pub id: InvocationId,

    pub channel: ChannelId,

    pub state: InvocationState,

    pub error: Option<crate::error::Error>,

    pub cleanup_error: Option<crate::error::Error>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CancelInvocation {
    pub invocation: InvocationId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Describe;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Status;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Identify;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReadDiagnostics;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReadJournal {
    pub after_sequence: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InvocationStatus {
    pub invocation: InvocationId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConfigureAuxGpio {
    pub gpio: AuxGpioId,

    pub mode: AuxGpioMode,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PulseAuxGpio {
    pub gpio: AuxGpioId,

    pub duration_ms: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Restart {
    pub bootloader: Option<Bootloader>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Poll;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Modules;

/* === Enums === */

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AuxGpioMode {
    HighImpedance,

    DriveHigh,

    DriveLow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AuxGpioAccess {
    NotAllocated,

    Reserved,

    InputOnly,

    PushPull,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AuxGpioError {
    InvalidId,

    NotAllocated,

    Reserved,

    ModeNotAllowed,

    InvalidDuration,

    Busy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum InvocationState {
    Active,

    Completed,

    Stopped,

    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Bootloader {
    Usb,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Request {
    Describe(Describe),

    Status(Status),

    Identify(Identify),

    ReadDiagnostics(ReadDiagnostics),

    ReadJournal(ReadJournal),

    InvocationStatus(InvocationStatus),

    CancelInvocation(CancelInvocation),

    ConfigureAuxGpio(ConfigureAuxGpio),

    PulseAuxGpio(PulseAuxGpio),

    Restart(Restart),

    Poll(Poll),

    Modules(Modules),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Response {
    Description(NodeDescription),

    Status(NodeStatus),

    Identified,

    Diagnostics(NodeDiagnostics),

    Journal(JournalPage),

    InvocationStatus(InvocationSnapshot),

    /// The invocation as cancellation left it: terminal, or still `Active` while its cleanup runs.
    InvocationCancelled(InvocationSnapshot),

    AuxGpioConfigured {
        gpio: AuxGpioId,
        mode: AuxGpioMode,
    },

    AuxGpioPulseScheduled {
        invocation: InvocationId,
        gpio: AuxGpioId,
        duration_ms: u32,
    },

    RestartScheduled {
        bootloader: Option<Bootloader>,
    },

    Polled,
    Modules(ModuleCatalog),
}

/* === Traits === */

/* === Implementations === */

impl From<AuxGpioConfigured> for crate::wire::Response {
    fn from(value: AuxGpioConfigured) -> Self {
        Response::AuxGpioConfigured { gpio: value.gpio, mode: value.mode }.into()
    }
}

impl From<AuxGpioPulseScheduled> for crate::wire::Response {
    fn from(value: AuxGpioPulseScheduled) -> Self {
        Response::AuxGpioPulseScheduled {
            invocation: value.invocation,
            gpio: value.gpio,
            duration_ms: value.duration_ms,
        }
        .into()
    }
}

impl NodeInfo {
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }
}

impl Accepted {
    #[must_use]
    pub fn one(channel: ChannelId, invocation: InvocationId) -> Self {
        let mut invocations = heapless::Vec::new();
        let _ = invocations.push(InvocationRef { channel, invocation });
        Self { invocations }
    }

    /// The single invocation a one-channel operation started.
    #[must_use]
    pub fn invocation(&self) -> Option<InvocationId> {
        match self.invocations.as_slice() {
            [single] => Some(single.invocation),
            _ => None,
        }
    }
}

impl From<Accepted> for crate::wire::Response {
    fn from(accepted: Accepted) -> Self {
        Self::Accepted(accepted)
    }
}

impl fmt::Display for FirmwareVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl NodeId {
    pub const BROADCAST: Self = Self(0);
    pub const MIN_DEVICE: u32 = 100_000;
    pub const MAX_DEVICE: u32 = 999_999;

    #[must_use]
    pub const fn is_device(self) -> bool {
        self.0 >= Self::MIN_DEVICE && self.0 <= Self::MAX_DEVICE
    }
}

impl SessionId {
    pub const UNKNOWN: Self = Self(0);
}

impl AuxGpioId {
    #[must_use]
    pub const fn is_valid(self) -> bool {
        self.0 >= 1 && self.0 <= AUX_GPIO_MAX_ID
    }
}

impl InvocationState {
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        !matches!(self, Self::Active)
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_gpio_variants() {
        let configured: crate::wire::Response = AuxGpioConfigured {
            gpio: AuxGpioId(1),
            mode: AuxGpioMode::DriveHigh,
        }
        .into();
        assert_eq!(
            configured,
            Response::AuxGpioConfigured {
                gpio: AuxGpioId(1),
                mode: AuxGpioMode::DriveHigh
            }
            .into()
        );
        let scheduled: crate::wire::Response = AuxGpioPulseScheduled {
            gpio: AuxGpioId(2),
            duration_ms: 100,
            invocation: InvocationId(514),
        }
        .into();
        assert_eq!(
            scheduled,
            Response::AuxGpioPulseScheduled {
                gpio: AuxGpioId(2),
                duration_ms: 100,
                invocation: InvocationId(514)
            }
            .into()
        );
    }

    #[test]
    fn firmware_version_display() {
        use core::fmt::Write;

        let mut text = heapless::String::<8>::new();
        write!(text, "{}", FirmwareVersion { major: 1, minor: 4, patch: 2 }).unwrap();
        assert_eq!(text, "1.4.2");
    }

    #[test]
    fn only_active_terminal() {
        assert!(!InvocationState::Active.is_terminal());
        assert!(InvocationState::Completed.is_terminal());
        assert!(InvocationState::Stopped.is_terminal());
        assert!(InvocationState::Failed.is_terminal());
    }
}
