/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Typed USB discovery and node handles.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports

// Local Imports
use crate::{AxesGuard, DeviceSelector, Error, GatewayNode, NodeHandle, Result, kinds};
use helios_mesh_protocol::node::{AuxGpioId, AuxGpioMode, LaneId, NodeId, NodeInfo};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiscoveredNode {
    pub info: NodeInfo,

    pub port: String,
}

#[derive(Clone)]
pub struct SidecarNode {
    inner: NodeHandle,
}

#[derive(Clone)]
pub struct RotatorNode {
    inner: NodeHandle,
}

/* === Enums === */

#[derive(Clone)]
pub enum ConnectedNode {
    Sidecar(SidecarNode),

    Gateway(GatewayNode),

    Rotator(RotatorNode),

    /// Any other node kind, driven through its reported modules.
    Generic(NodeHandle),
}

/* === Traits === */

/* === Implementations === */

impl DiscoveredNode {
    #[must_use]
    pub fn kind(&self) -> &str {
        self.info.identifier()
    }

    pub async fn connect(&self) -> Result<ConnectedNode> {
        let node = NodeHandle::connect(DeviceSelector::Port(self.port.clone())).await?;
        let info = node.describe().await?.info;
        if info.id != self.info.id || info.identifier != self.info.identifier {
            return Err(Error::InvalidArgument("the selected USB node changed"));
        }
        Ok(ConnectedNode::from_verified(node, info.identifier()))
    }
}

impl ConnectedNode {
    pub(crate) fn from_verified(node: NodeHandle, kind: &str) -> Self {
        match kind {
            kinds::SIDECAR => Self::Sidecar(SidecarNode { inner: node }),
            kinds::GATEWAY => Self::Gateway(GatewayNode::new(node)),
            kinds::ROTATOR => Self::Rotator(RotatorNode { inner: node }),
            _ => Self::Generic(node),
        }
    }

    #[must_use]
    pub const fn node(&self) -> &NodeHandle {
        match self {
            Self::Sidecar(node) => &node.inner,
            Self::Gateway(node) => node.node(),
            Self::Rotator(node) => &node.inner,
            Self::Generic(node) => node,
        }
    }
}

impl SidecarNode {
    pub async fn from_handle(node: NodeHandle) -> Result<Self> {
        if node.describe().await?.info.identifier() != kinds::SIDECAR {
            return Err(Error::Unsupported);
        }
        Ok(Self { inner: node })
    }

    pub async fn connect(selector: DeviceSelector) -> Result<Self> {
        Ok(Self {
            inner: connect_kind(selector, kinds::SIDECAR).await?,
        })
    }

    #[must_use]
    pub const fn id(&self) -> NodeId {
        self.inner.id()
    }

    #[must_use]
    pub const fn node(&self) -> &NodeHandle {
        &self.inner
    }

    pub async fn set_gpio(&self, gpio: AuxGpioId, mode: AuxGpioMode) -> Result<()> {
        self.inner.configure_aux_gpio(gpio, mode).await
    }

    pub async fn pulse_gpio(&self, gpio: AuxGpioId, duration: std::time::Duration) -> Result<crate::Invocation> {
        self.inner.pulse_aux_gpio(gpio, duration).await
    }
}

impl RotatorNode {
    pub async fn configure(&self, steppers: &[crate::StepperConfig]) -> Result<()> {
        self.inner.configure(steppers).await
    }
    pub async fn lanes(&self) -> Result<Vec<crate::motion::Description>> {
        NodeHandle::lanes().await
    }

    pub async fn from_handle(node: NodeHandle) -> Result<Self> {
        if node.describe().await?.info.identifier() != kinds::ROTATOR {
            return Err(Error::Unsupported);
        }
        Ok(Self { inner: node })
    }

    pub async fn connect(selector: DeviceSelector) -> Result<Self> {
        Ok(Self {
            inner: connect_kind(selector, kinds::ROTATOR).await?,
        })
    }

    #[must_use]
    pub const fn id(&self) -> NodeId {
        self.inner.id()
    }

    #[must_use]
    pub const fn node(&self) -> &NodeHandle {
        &self.inner
    }

    pub async fn axes(&self, lanes: Option<&[LaneId]>) -> Result<AxesGuard> {
        self.inner.axes(lanes).await
    }
}

/* === Public Functions === */

pub async fn discover() -> Result<Vec<DiscoveredNode>> {
    let mut nodes = Vec::new();
    for device in crate::usb_devices()? {
        let node = NodeHandle::connect(DeviceSelector::Port(device.port.clone())).await?;
        let description = node.describe().await;
        node.close().await;
        let info = description?.info;
        nodes.push(DiscoveredNode { info, port: device.port });
    }
    Ok(nodes)
}

/// The connected nodes whose metadata identifier, such as `helios.rotator`, is `identifier`.
pub async fn discover_identifier(identifier: &str) -> Result<Vec<DiscoveredNode>> {
    Ok(discover().await?.into_iter().filter(|node| node.kind() == identifier).collect())
}

/* === Private Functions === */

async fn connect_kind(selector: DeviceSelector, kind: &str) -> Result<NodeHandle> {
    let selector = if selector == DeviceSelector::Only {
        let devices = discover_identifier(kind).await?;
        match devices.as_slice() {
            [] => return Err(Error::DeviceNotFound),
            [device] => DeviceSelector::Port(device.port.clone()),
            _ => {
                return Err(Error::AmbiguousDevices(
                    devices
                        .iter()
                        .map(|device| crate::Candidate {
                            id: device.info.id,
                            label: device.kind().to_owned(),
                        })
                        .collect(),
                ));
            }
        }
    } else {
        selector
    };
    let node = NodeHandle::connect(selector).await?;
    let info = node.describe().await?.info;
    if info.identifier() != kind {
        tracing::warn!(node = node.id().0, actual = info.identifier(), expected = kind, "typed connection selected another node kind");
        return Err(Error::InvalidArgument("the selected node has a different kind"));
    }
    Ok(node)
}

/* === Tests === */
