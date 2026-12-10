/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Python node status bindings.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports
use pyo3::prelude::*;

// Local Imports
use super::{PyAuxGpioAccess, PyAuxGpioMode, PyInvocationId, PyInvocationState, PyLaneId, PyNodeInfo, PySatelliteName, PySatelliteState};
use helios_mesh::node::{InvocationSnapshot, NodeStatus, SatelliteReport};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

#[pyclass(name = "SatelliteReport", module = "helios_mesh.node", frozen, skip_from_py_object)]
#[derive(Clone)]
pub(crate) struct PySatelliteReport {
    pub(super) inner: SatelliteReport,
}

#[pyclass(name = "NodeStatus", module = "helios_mesh.node", frozen, skip_from_py_object)]
#[derive(Clone)]
pub(crate) struct PyNodeStatus {
    inner: NodeStatus,
}

#[pyclass(name = "InvocationSnapshot", module = "helios_mesh.node", frozen, skip_from_py_object)]
#[derive(Clone)]
pub(crate) struct PyInvocationSnapshot {
    inner: InvocationSnapshot,
}

/* === Enums === */

/* === Traits === */

/* === Implementations === */

#[pymethods]
impl PySatelliteReport {
    #[getter]
    const fn name(&self) -> PySatelliteName {
        PySatelliteName::wrap(self.inner.name)
    }

    #[getter]
    const fn state(&self) -> PySatelliteState {
        PySatelliteState::wrap(self.inner.state)
    }

    fn __repr__(&self) -> String {
        format!("{:?}", self.inner)
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl PyNodeStatus {
    pub(crate) const fn wrap(inner: NodeStatus) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl PyNodeStatus {
    #[getter]
    fn info(&self) -> PyNodeInfo {
        PyNodeInfo::wrap(self.inner.info.clone())
    }

    #[getter]
    fn auxiliary_gpio_access(&self) -> Vec<PyAuxGpioAccess> {
        self.inner.auxiliary_gpio_access.into_iter().map(|inner| PyAuxGpioAccess { inner }).collect()
    }

    #[getter]
    fn auxiliary_gpio(&self) -> Vec<PyAuxGpioMode> {
        self.inner.auxiliary_gpio.iter().map(|mode| PyAuxGpioMode::wrap(*mode)).collect()
    }

    fn __repr__(&self) -> String {
        format!("NodeStatus(id=NodeId({}))", self.inner.info.id.0)
    }
}

impl PyInvocationSnapshot {
    pub(crate) const fn wrap(inner: InvocationSnapshot) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl PyInvocationSnapshot {
    #[getter]
    fn error(&self) -> Option<String> {
        self.inner.error.map(|error| error.to_string())
    }
    #[getter]
    fn cleanup_error(&self) -> Option<String> {
        self.inner.cleanup_error.map(|error| error.to_string())
    }
    #[getter]
    const fn id(&self) -> PyInvocationId {
        PyInvocationId::wrap(self.inner.id)
    }

    /// The catalog index of the operation this invocation runs.
    #[getter]
    const fn operation(&self) -> u8 {
        self.inner.operation
    }

    /// The lanes the invocation holds while it runs.
    #[getter]
    fn lanes(&self) -> Vec<PyLaneId> {
        self.inner.lanes.iter().map(PyLaneId::wrap).collect()
    }

    /// The encoded response, once the invocation has completed.
    #[getter]
    fn response(&self) -> Option<std::borrow::Cow<'_, [u8]>> {
        self.inner.response.as_ref().map(|payload| std::borrow::Cow::Borrowed(&payload[..]))
    }

    #[getter]
    const fn state(&self) -> PyInvocationState {
        PyInvocationState::wrap(self.inner.state)
    }

    fn __repr__(&self) -> String {
        format!(
            "InvocationSnapshot(id=InvocationId({}), operation={}, state={:?})",
            self.inner.id.0, self.inner.operation, self.inner.state
        )
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
