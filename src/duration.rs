//! Convert [`jiff::SignedDuration`] to Python `datetime.timedelta`.
//!
//! PyO3 0.30's `jiff-02` feature implements this conversion only for jiff 0.2.
//! This crate depends on jiff 1.x, whose `SignedDuration` is a different type,
//! so the conversion lives here. It follows the same day/second/microsecond
//! split PyO3 uses for jiff 0.2.

use jiff::SignedDuration;
use pyo3::exceptions::PyOverflowError;
use pyo3::prelude::*;
use pyo3::types::{PyDelta, PyDeltaAccess};

const SECS_PER_DAY: i64 = 24 * 60 * 60;

/// jiff 1.x duration stored on expression nodes and exposed to Python as `timedelta`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PyDuration(pub(crate) SignedDuration);

impl From<SignedDuration> for PyDuration {
    fn from(duration: SignedDuration) -> Self {
        Self(duration)
    }
}

fn signed_to_py_delta<'py>(
    py: Python<'py>,
    duration: SignedDuration,
) -> PyResult<Bound<'py, PyDelta>> {
    let total_seconds = duration.as_secs();
    let days = i32::try_from(total_seconds / SECS_PER_DAY)
        .map_err(|err| PyOverflowError::new_err(err.to_string()))?;
    let seconds = i32::try_from(total_seconds % SECS_PER_DAY)
        .map_err(|err| PyOverflowError::new_err(err.to_string()))?;
    PyDelta::new(py, days, seconds, duration.subsec_micros(), true)
}

fn signed_from_py_delta(delta: &Bound<'_, PyDelta>) -> SignedDuration {
    let days = i64::from(delta.get_days());
    let seconds = i64::from(delta.get_seconds());
    let microseconds = delta.get_microseconds();
    SignedDuration::new(days * SECS_PER_DAY + seconds, microseconds * 1000)
}

impl<'py> IntoPyObject<'py> for PyDuration {
    type Target = PyDelta;
    type Output = Bound<'py, Self::Target>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        signed_to_py_delta(py, self.0)
    }
}

impl<'py> IntoPyObject<'py> for &PyDuration {
    type Target = PyDelta;
    type Output = Bound<'py, Self::Target>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        (*self).into_pyobject(py)
    }
}

impl<'py> FromPyObject<'_, 'py> for PyDuration {
    type Error = PyErr;

    fn extract(ob: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        let delta = ob.cast::<PyDelta>()?;
        Ok(Self(signed_from_py_delta(&delta)))
    }
}
