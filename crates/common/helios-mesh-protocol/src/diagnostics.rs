/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Transportable diagnostic journal entries.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports
use serde::{Deserialize, Serialize};

// Local Imports
use crate::{
    motion::{Target, Timing},
    node::{ChannelId, EventId, InvocationId, NodeId, RequestId},
    satellite::{SatelliteName, SatelliteState},
};

/* === Constants === */

pub const JOURNAL_PAGE_SIZE: usize = 2;

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RequestDiagnostics {
    pub received: u32,

    pub succeeded: u32,

    pub failed: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct JournalSummary {
    pub retained: u8,

    pub oldest_sequence: u32,

    pub latest_sequence: u32,

    pub overwritten: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NodeDiagnostics {
    pub node: NodeId,

    pub uptime_ms: u64,

    pub requests: RequestDiagnostics,

    pub journal: JournalSummary,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub sequence: u32,

    pub timestamp_ms: u64,

    pub event: JournalEvent,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct JournalPage {
    pub entries: heapless::Vec<JournalEntry, JOURNAL_PAGE_SIZE>,

    pub latest_sequence: u32,
}

/* === Enums === */

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum JournalEvent {
    MotionAccepted {
        peer: NodeId,
        request_id: RequestId,
        channel: ChannelId,
        invocation: InvocationId,
        target: Target,
    },

    /// An event queued for a peer: its identifier and its kind byte (`0x01` invocation, the node's event kind otherwise).
    EventQueued {
        peer: NodeId,
        event: EventId,
        kind: u8,
    },

    EventReturned {
        peer: NodeId,
        request_id: RequestId,
        event: EventId,
        kind: u8,
    },

    RequestRetried {
        peer: NodeId,
        request_id: RequestId,
        retry: u8,
    },

    MeshRoundTrip {
        peer: NodeId,
        request_id: RequestId,
        duration_ms: u32,
    },

    MeshRequestReceived {
        peer: NodeId,
        request_id: RequestId,
    },

    MeshResponseSent {
        peer: NodeId,
        request_id: RequestId,
    },

    MeshTransmit {
        peer: NodeId,
        request_id: RequestId,
        turnaround_ms: u32,
        preparation_ms: u32,
        transmit_ms: u32,
    },

    NodeEvicted {
        node: NodeId,
    },

    SatelliteState {
        name: SatelliteName,
        state: SatelliteState,
    },

    InvocationCacheSaturated {
        node: NodeId,
        invocation: InvocationId,
    },

    MotionStopped {
        channel: ChannelId,
        invocation: InvocationId,
        interrupted: Option<InvocationId>,
    },

    MotionCompleted {
        channel: ChannelId,
        invocation: InvocationId,
        requested: Target,
        actual: Target,
        timing: Timing,
    },

    I2cBaudApplied {
        frequency_hz: u32,
        hcnt: u16,
        lcnt: u16,
        spklen: u8,
    },
}

/* === Traits === */

/* === Implementations === */

impl JournalEvent {
    #[must_use]
    pub const fn involves(self, node: NodeId) -> bool {
        match self {
            Self::MotionAccepted { peer, .. }
            | Self::EventQueued { peer, .. }
            | Self::EventReturned { peer, .. }
            | Self::RequestRetried { peer, .. }
            | Self::MeshRoundTrip { peer, .. }
            | Self::MeshRequestReceived { peer, .. }
            | Self::MeshResponseSent { peer, .. }
            | Self::MeshTransmit { peer, .. } => peer.0 == node.0,
            Self::NodeEvicted { node: evicted } | Self::InvocationCacheSaturated { node: evicted, .. } => evicted.0 == node.0,
            Self::SatelliteState { .. } | Self::MotionStopped { .. } | Self::MotionCompleted { .. } | Self::I2cBaudApplied { .. } => false,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::MotionAccepted { .. } => "helios_mesh.motion.accepted",
            Self::EventQueued { .. } => "helios_mesh.event.queued",
            Self::EventReturned { .. } => "helios_mesh.event.returned",
            Self::RequestRetried { .. } => "helios_mesh.request.retried",
            Self::MeshRoundTrip { .. } => "helios_mesh.mesh.round-trip",
            Self::MeshRequestReceived { .. } => "helios_mesh.mesh.request-received",
            Self::MeshResponseSent { .. } => "helios_mesh.mesh.response-sent",
            Self::MeshTransmit { .. } => "helios_mesh.mesh.transmit",
            Self::NodeEvicted { .. } => "helios_mesh.node.evicted",
            Self::SatelliteState { .. } => "helios_mesh.satellite.state",
            Self::InvocationCacheSaturated { .. } => "helios_mesh.invocation-cache.saturated",
            Self::MotionStopped { .. } => "helios_mesh.motion.stopped",
            Self::MotionCompleted { .. } => "helios_mesh.motion.completed",
            Self::I2cBaudApplied { .. } => "helios_mesh.i2c.baud-applied",
        }
    }

    #[must_use]
    pub const fn peer(&self) -> Option<NodeId> {
        match self {
            Self::MotionAccepted { peer, .. }
            | Self::EventQueued { peer, .. }
            | Self::EventReturned { peer, .. }
            | Self::RequestRetried { peer, .. }
            | Self::MeshRoundTrip { peer, .. }
            | Self::MeshRequestReceived { peer, .. }
            | Self::MeshResponseSent { peer, .. }
            | Self::MeshTransmit { peer, .. } => Some(*peer),
            Self::NodeEvicted { node } | Self::InvocationCacheSaturated { node, .. } => Some(*node),
            Self::SatelliteState { .. } | Self::MotionStopped { .. } | Self::MotionCompleted { .. } | Self::I2cBaudApplied { .. } => None,
        }
    }

    #[must_use]
    pub const fn request_id(&self) -> Option<RequestId> {
        match self {
            Self::MotionAccepted { request_id, .. }
            | Self::EventReturned { request_id, .. }
            | Self::RequestRetried { request_id, .. }
            | Self::MeshRoundTrip { request_id, .. }
            | Self::MeshRequestReceived { request_id, .. }
            | Self::MeshResponseSent { request_id, .. }
            | Self::MeshTransmit { request_id, .. } => Some(*request_id),
            Self::EventQueued { .. }
            | Self::NodeEvicted { .. }
            | Self::SatelliteState { .. }
            | Self::InvocationCacheSaturated { .. }
            | Self::MotionStopped { .. }
            | Self::MotionCompleted { .. }
            | Self::I2cBaudApplied { .. } => None,
        }
    }

    #[must_use]
    pub const fn channel(&self) -> Option<ChannelId> {
        match self {
            Self::MotionAccepted { channel, .. } | Self::MotionStopped { channel, .. } | Self::MotionCompleted { channel, .. } => {
                Some(*channel)
            }
            _ => None,
        }
    }

    #[must_use]
    pub const fn invocation(&self) -> Option<InvocationId> {
        match self {
            Self::MotionAccepted { invocation, .. }
            | Self::InvocationCacheSaturated { invocation, .. }
            | Self::MotionStopped { invocation, .. }
            | Self::MotionCompleted { invocation, .. } => Some(*invocation),
            _ => None,
        }
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessors_agree_involves() {
        let event = JournalEvent::RequestRetried {
            peer: NodeId(42),
            request_id: RequestId(9),
            retry: 1,
        };
        assert_eq!(event.name(), "helios_mesh.request.retried");
        assert_eq!(event.peer(), Some(NodeId(42)));
        assert_eq!(event.request_id(), Some(RequestId(9)));
        assert_eq!(event.channel(), None);
        assert_eq!(event.invocation(), None);
        assert!(event.involves(NodeId(42)));

        let event = JournalEvent::MotionStopped {
            channel: ChannelId(2),
            invocation: InvocationId(7),
            interrupted: None,
        };
        assert_eq!(event.name(), "helios_mesh.motion.stopped");
        assert_eq!(event.peer(), None);
        assert_eq!(event.request_id(), None);
        assert_eq!(event.channel(), Some(ChannelId(2)));
        assert_eq!(event.invocation(), Some(InvocationId(7)));

        let event = JournalEvent::SatelliteState {
            name: SatelliteName::Radio,
            state: SatelliteState::Ready,
        };
        assert_eq!(event.name(), "helios_mesh.satellite.state");
        assert_eq!(event.peer(), None);

        let event = JournalEvent::I2cBaudApplied {
            frequency_hz: 400_000,
            hcnt: 126,
            lcnt: 187,
            spklen: 11,
        };
        assert_eq!(event.name(), "helios_mesh.i2c.baud-applied");
        assert_eq!(event.peer(), None);
        assert_eq!(event.request_id(), None);
        assert_eq!(event.channel(), None);
        assert_eq!(event.invocation(), None);
        assert!(!event.involves(NodeId(42)));
    }
}
