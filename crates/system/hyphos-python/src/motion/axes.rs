/* ***
 *
 * Hyphos
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Python motion axes bindings.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use std::sync::Arc;

// Third Party Imports
use pyo3::prelude::*;

// Local Imports
use super::PyAxis;
use crate::node::PyInvocation;
use crate::runtime::awaitable;

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

#[pyclass(name = "AxesGuard", module = "hyphos.motion", frozen, skip_from_py_object)]
#[derive(Clone)]
pub(crate) struct PyAxesGuard {
    inner: Arc<hyphos::AxesGuard>,
}

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl PyAxesGuard {
    pub(crate) fn wrap(inner: hyphos::AxesGuard) -> Self {
        Self { inner: Arc::new(inner) }
    }
}

#[pymethods]
impl PyAxesGuard {
    #[getter]
    fn axes(&self) -> Vec<PyAxis> {
        self.inner.axes().iter().cloned().map(PyAxis::wrap).collect()
    }

    fn turn_together<'py>(&self, py: Python<'py>, degrees: Vec<f64>) -> PyResult<Bound<'py, PyAny>> {
        let guard = self.inner.clone();
        awaitable(py, async move { guard.turn_together(&degrees).await.map(crate::node::PyInvocationSnapshot::wrap) })
    }

    fn start_turn_together<'py>(&self, py: Python<'py>, degrees: Vec<f64>) -> PyResult<Bound<'py, PyAny>> {
        let guard = self.inner.clone();
        awaitable(py, async move { guard.start_turn_together(&degrees).await.map(PyInvocation::wrap) })
    }

    fn __aenter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let axes = self.axes();
        awaitable(py, async move { Ok::<_, hyphos::Error>(axes) })
    }

    fn __aexit__<'py>(
        &self, py: Python<'py>, exc_type: &Bound<'py, PyAny>, exc_value: &Bound<'py, PyAny>, traceback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let _ = (self, exc_type, exc_value, traceback);
        awaitable(py, async move { Ok::<_, hyphos::Error>(false) })
    }

    fn __repr__(&self) -> String {
        format!("AxesGuard(axes={})", self.inner.axes().len())
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */
