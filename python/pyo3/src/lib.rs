//! The compiled module `pyrmathsolar._native_pyo3`.
//!
//! This row gives the module its exception classes. They have the names, the base classes, the
//! fields and the status numbers of `python/pyrmathsolar/_errors.py` (the ctypes layer), so code that
//! catches an error of one layer also catches the error of the other. The module `functions`
//! gives every public function of the ctypes layer.

mod functions;
mod keep;

use core::ffi::CStr;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::PyDict;
use ricemath_solar::Error;

/// The status of an invalid argument (`RM_SOLAR_INVALID_INPUT` of the C library).
const INVALID_INPUT: i32 = 1;
/// The status of a quantity with no finite value (`RM_SOLAR_NO_VALUE`).
const NO_VALUE: i32 = 2;
/// The status of an unrecognized core error (`RM_SOLAR_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 5;

/// The exception classes. Python code, so that the multiple bases (`ValueError`,
/// `ArithmeticError`) are the same as in the ctypes layer.
const CLASSES: &CStr = cr#"
from enum import IntEnum


class ErrorKind(IntEnum):
    """The stable C error kinds."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


_KIND_NAMES = ("ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error")


class SolarError(Exception):
    """A failed call, with absent numeric details represented by None."""

    def __init__(self, status, name="", reason="", expected=None, found=None, index=None,
                 expected_value=None, found_value=None):
        """Store the status and the details, as the ctypes layer does."""
        self.status = status
        self.kind = ErrorKind(status & 255)
        self.kind_name = _KIND_NAMES[status & 255]
        self.name, self.reason = name, reason
        self.position = (status >> 8) - 1 if status >= 256 else None
        self.expected, self.found, self.index = expected, found, index
        self.expected_value, self.found_value = expected_value, found_value
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(SolarError, ValueError):
    """An argument is invalid."""


class NoValueError(SolarError, ArithmeticError):
    """No finite numeric value exists."""


class NullPointerError(SolarError):
    """A required C pointer was null."""


class PanicError(SolarError):
    """The core panicked."""


class UnknownError(SolarError):
    """The core returned an unrecognized error."""


class LibraryNotFoundError(OSError):
    """The requested library or the repository build could not be found."""


from dataclasses import make_dataclass

Components = make_dataclass("Components", [(n, float) for n in ("ghi", "dni", "dhi")], frozen=True)
<<<<<<< HEAD
DesotoParameters = make_dataclass(
    "DesotoParameters", [(n, float) for n in ("il", "i0", "a", "rs", "rsh")], frozen=True
)
MaxPowerPoint = make_dataclass(
    "MaxPowerPoint",
    [(n, float) for n in ("v_mp", "i_mp", "p_mp", "i_sc", "v_oc", "fill_factor")],
    frozen=True,
=======
PerezComponents = make_dataclass(
    "PerezComponents", [(n, float) for n in ("isotropic", "circumsolar", "horizon")], frozen=True
>>>>>>> origin/dev-001
)
TrackerSurface = make_dataclass(
    "TrackerSurface", [(n, float) for n in ("surface_tilt", "surface_azimuth")], frozen=True
)
Site = make_dataclass("Site", [(n, float) for n in (
    "latitude longitude elevation pressure temperature atmospheric_refraction").split()], frozen=True)
Geocentric = make_dataclass("Geocentric", [(n, float) for n in (
    "heliocentric_longitude heliocentric_latitude radius_vector nutation_longitude "
    "nutation_obliquity true_obliquity apparent_longitude apparent_sidereal_time "
    "right_ascension declination equation_of_time").split()], frozen=True)
Topocentric = make_dataclass("Topocentric", [(n, float) for n in (
    "hour_angle right_ascension declination elevation_uncorrected elevation zenith "
    "azimuth").split()], frozen=True)
SunTimes = make_dataclass(
    "SunTimes", [(n, float) for n in ("transit", "sunrise", "sunset")], frozen=True
)
AnalyticPosition = make_dataclass(
    "AnalyticPosition", [(n, float) for n in ("zenith", "azimuth")], frozen=True
)


BY_STATUS = {
    1: InvalidInputError,
    2: NoValueError,
    3: NullPointerError,
    4: PanicError,
    5: UnknownError,
}
"#;

/// The names that [`CLASSES`] defines and the module exports.
<<<<<<< HEAD
const EXPORTS: [&str; 18] = [
=======
const EXPORTS: [&str; 17] = [
>>>>>>> origin/dev-001
    "LibraryNotFoundError",
    "Components",
    "PerezComponents",
    "TrackerSurface",
    "DesotoParameters",
    "MaxPowerPoint",
    "Site",
    "Geocentric",
    "Topocentric",
    "SunTimes",
    "AnalyticPosition",
    "ErrorKind",
    "SolarError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "BY_STATUS",
];

/// The namespace of [`CLASSES`], made once per interpreter.
static NAMESPACE: PyOnceLock<Py<PyDict>> = PyOnceLock::new();

/// Run [`CLASSES`] once and return its namespace.
fn namespace(py: Python<'_>) -> PyResult<&Bound<'_, PyDict>> {
    let ns = NAMESPACE.get_or_try_init(py, || -> PyResult<Py<PyDict>> {
        let globals = PyDict::new(py);
        globals.set_item("__name__", "pyrmathsolar._native_pyo3")?;
        globals.set_item("__builtins__", py.import("builtins")?)?;
        py.run(CLASSES, Some(&globals), None)?;
        Ok(globals.unbind())
    })?;
    Ok(ns.bind(py))
}

/// The C status of a core error: the status that the C library gives for it, without the
/// argument position.
fn status_of(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => INVALID_INPUT,
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN_ERROR,
    }
}

/// The Python exception of a status, with the argument name and the reason.
fn status_error(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyErr {
    let make = || -> PyResult<PyErr> {
        let by_status = namespace(py)?
            .get_item("BY_STATUS")?
            .ok_or_else(|| PyValueError::new_err("BY_STATUS is missing"))?;
        let class = by_status
            .get_item(status & 255)
            .map_err(|_| PyValueError::new_err(format!("status {status} has no exception")))?;
        Ok(PyErr::from_value(class.call1((status, name, reason))?))
    };
    make().unwrap_or_else(|e| e)
}

/// Make an instance of a class of [`CLASSES`] from its field values in order.
pub(crate) fn make(py: Python<'_>, class: &str, values: &[f64]) -> PyResult<Py<PyAny>> {
    let cls = namespace(py)?
        .get_item(class)?
        .ok_or_else(|| PyValueError::new_err(format!("{class} is missing")))?;
    let args = pyo3::types::PyTuple::new(py, values)?;
    Ok(cls.call1(args)?.unbind())
}

/// The Python exception of a core error at the argument `position` (the status of the C
/// library: the kind, plus 256 times the position plus one for an invalid input).
pub(crate) fn error_at(py: Python<'_>, e: &Error, position: Option<usize>) -> PyErr {
    let (name, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    let kind = status_of(e);
    let status = position
        .and_then(|k| i32::try_from(k).ok())
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .and_then(|k| k.checked_add(kind))
        .unwrap_or(kind);
    status_error(py, status, name, reason)
}

/// The Python exception of a core error: the class that the ctypes layer raises for the same C
/// status.
pub(crate) fn core_error(py: Python<'_>, e: &Error) -> PyErr {
    let (name, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    status_error(py, status_of(e), name, reason)
}

/// Raise the exception of a C status (test hook: checks the status table).
#[pyfunction]
#[pyo3(signature = (status, name = "", reason = ""))]
fn _raise_status(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<()> {
    Err(status_error(py, status, name, reason))
}

/// Raise the exception of a core error kind, `"invalid_input"` or `"no_value"` (test hook:
/// checks the map from Rust errors to classes).
#[pyfunction]
fn _raise_core_error(py: Python<'_>, kind: &str) -> PyResult<()> {
    let e = match kind {
        "invalid_input" => Error::InvalidInput {
            name: "latitude",
            reason: "test",
        },
        "no_value" => Error::NoValue { reason: "test" },
        _ => return Err(PyValueError::new_err(format!("unknown kind {kind}"))),
    };
    Err(core_error(py, &e))
}

/// The module `pyrmathsolar._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
fn _native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let ns = namespace(m.py())?;
    for name in EXPORTS {
        let item = ns
            .get_item(name)?
            .ok_or_else(|| PyValueError::new_err(format!("{name} is missing")))?;
        m.add(name, item)?;
    }
    m.add_function(wrap_pyfunction!(_raise_status, m)?)?;
    m.add_function(wrap_pyfunction!(_raise_core_error, m)?)?;
    m.add("__version__", ricemath_solar::VERSION)?;
    functions::register(m)
}
