/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Convenient imports for Helios Mesh host applications and firmware.

/* === Modules === */

/* === Re-Exports === */

pub use crate::{
    Accepted, AuxGpioAccess, AuxGpioConfigured, AuxGpioError, AuxGpioId, AuxGpioMode, AuxGpioPulseScheduled, Bootloader, CancelInvocation,
    ChannelId, ConfigureAuxGpio, ConfigureMotion, Describe, Error, Fingerprint, FirmwareVersion, Identify, InvocationId, InvocationRef,
    InvocationSnapshot, InvocationState, InvocationStatus, JournalEntry, JournalEvent, JournalPage, JournalSummary, Limits, Mechanics,
    Microsteps, Module, ModuleCatalog, ModuleDefinition, ModuleKey, ModuleOperation, ModuleSlot, Modules, Motion, MotionConfiguration,
    MotionDelta, MotionDescription, MotionKind, MotionResponse, MotionSettings, MotionTarget, MotionTiming, MoveRelative, MoveTo,
    MoveTogether, NodeDescription, NodeDiagnostics, NodeId, NodeInfo, NodeKind, NodeLabel, NodeResponse, NodeStatus, NodeSummary,
    OperationDefinition, Poll, Power, PulseAuxGpio, ReadDiagnostics, ReadJournal, Request, RequestDiagnostics, RequestError, RequestId,
    Response, Restart, Result, Route, RouteRequest, SatelliteName, SatelliteReport, SatelliteState, SessionId, SetHome, Status,
    StepperConfiguration, Stop, jobs, kinds, node, route,
};

#[cfg(feature = "host")]
pub use crate::{
    AxesGuard, Axis, Call, CallError, Candidate, ConnectedNode, DeviceSelector, DiscoveredNode, GatewayNode, Invocation, NodeHandle,
    NodePage, NodeTarget, RotatorNode, SidecarNode, StepperConfig, UsbDevice, discover, discover_kind, timing_of, usb_devices,
};

#[cfg(feature = "firmware")]
pub use crate::{
    BootReport, Channel, ChannelRef, Context, Diagnostics, Duration, Job, JobContext, JobError, JobInvocation, JobOutcome, JobStatus,
    MotorCompletions, MotorConfig, MotorHandle, MotorMove, MotorOutcome, Node, Origin, Outcome, ResourceGuard, Routed, StatusRow,
    StatusRows, StatusValue, motor, nearest_heading_target,
};

#[cfg(all(feature = "firmware", target_arch = "arm"))]
pub use crate::{Auxiliary, AuxiliaryPin, Board, Drive, Hardware, HardwareError, Motor, Oled, TftV2, ValidatedHardware, Wing};

/* === Imports === */

// Standard Library Imports

// Third Party Imports

// Local Imports

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/* === Enums === */

/* === Traits === */

/* === Implementations === */

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_identity() {
        let id: crate::NodeId = NodeId(42);
        assert_eq!(id, NodeId(42));
    }

    #[cfg(feature = "host")]
    #[test]
    fn host_identity() {
        let _: Option<GatewayNode> = None::<crate::GatewayNode>;
        let _: Option<DeviceSelector> = None::<crate::DeviceSelector>;
    }

    #[cfg(feature = "firmware")]
    #[test]
    fn firmware_identity() {
        let _: Option<MotorHandle> = None::<crate::MotorHandle>;
        let _: Option<JobStatus> = None::<crate::JobStatus>;
    }
}
