//! Bulk calls: one call for a whole table of rows.
//!
//! [`FUNCTIONS`] lists the public functions whose inputs and result are all real numbers. Each
//! entry has a number (`id`), a name, the input names and the result names. [`call_batch`]
//! (f64) and [`call_batch_f32`] run one of them on many rows and allocate nothing.
//!
//! # Function numbers
//!
//! The `id` of an entry is its place in [`FUNCTIONS`] counted from 1. The numbers never change
//! and new functions get the next free number. The C and Python bindings use the same numbers.
//!
//! # Status codes
//!
//! Each row has a code in `row_status`:
//!
//! | Code | Name | Meaning |
//! |---|---|---|
//! | 0 | [`STATUS_OK`] | the row has a value |
//! | 1 | [`STATUS_INVALID_INPUT`] | an input of the row is not valid ([`Error::InvalidInput`]) |
//! | 2 | [`STATUS_NO_VALUE`] | the inputs are valid but there is no value ([`Error::NoValue`]) |
//! | 3 | [`STATUS_OTHER`] | any other kind of error |
//!
//! A row with a code that is not 0 has `NaN` in each result. An error of the call itself is a
//! [`BulkError`]; it is found before a value is written.
//!
//! # Rows
//!
//! An input of length 1 is used for every row. All other inputs, the results and `row_status`
//! have one value for each row. A caller can cut the rows into parts and call each part on its
//! own thread: each row depends only on its own inputs.
//!
//! # References
//!
//! A bulk call has no formula of its own: each row is the plain function of the same name.
//! The sources of the method are in the `# References` part of that function and in the
//! "Sources" line of the function in `docs/pages/functions.md`. The spec is `spec/bulk.yaml`.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// Code of a row that has a value.
pub const STATUS_OK: i32 = 0;
/// Code of a row with an input that is not valid.
pub const STATUS_INVALID_INPUT: i32 = 1;
/// Code of a row whose inputs are valid but that has no value.
pub const STATUS_NO_VALUE: i32 = 2;
/// Code that is kept for a kind of error that a later version adds; no row has it today.
pub const STATUS_OTHER: i32 = 3;

/// The most inputs of one function of the table.
const MAX_ARGS: usize = 8;

/// One function of the table.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct Function {
    /// The number of the function, from 1.
    pub id: u32,
    /// The name of the plain function.
    pub name: &'static str,
    /// The names of the inputs, in order.
    pub inputs: &'static [&'static str],
    /// The names of the results, in order.
    pub outputs: &'static [&'static str],
    f64_fn: fn(&[f64; MAX_ARGS]) -> Result<f64, Error>,
    f32_fn: fn(&[f32; MAX_ARGS]) -> Result<f32, Error>,
}

impl fmt::Debug for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Function")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("inputs", &self.inputs)
            .field("outputs", &self.outputs)
            .finish_non_exhaustive()
    }
}

/// Why a bulk call did not run. Nothing is written when it is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BulkError {
    /// No function has this number.
    UnknownFunction(u32),
    /// The number of input arrays is not the number of inputs of the function.
    InputCount {
        /// The number of inputs of the function.
        expected: usize,
        /// The number of arrays given.
        found: usize,
    },
    /// The number of result arrays is not the number of results of the function.
    OutputCount {
        /// The number of results of the function.
        expected: usize,
        /// The number of arrays given.
        found: usize,
    },
    /// An array has a length that is not the number of rows (an input may have length 1).
    LengthMismatch {
        /// The number of rows, the length of `row_status`.
        rows: usize,
        /// The length of the array.
        found: usize,
    },
}

impl fmt::Display for BulkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownFunction(id) => write!(f, "unknown function {id}"),
            Self::InputCount { expected, found } => {
                write!(f, "{found} input arrays, expected {expected}")
            }
            Self::OutputCount { expected, found } => {
                write!(f, "{found} result arrays, expected {expected}")
            }
            Self::LengthMismatch { rows, found } => {
                write!(f, "array of length {found}, expected {rows} rows")
            }
        }
    }
}

impl core::error::Error for BulkError {}

macro_rules! row {
    ($id:expr, $m:ident, $f:ident, [$($n:literal),*], [$($i:literal),*]) => {
        Function {
            id: $id,
            name: stringify!($f),
            inputs: &[$($n),*],
            outputs: &[stringify!($f)],
            f64_fn: |x: &[f64; MAX_ARGS]| crate::$m::$f::<f64>($(x[$i]),*),
            f32_fn: |x: &[f32; MAX_ARGS]| crate::$m::$f::<f32>($(x[$i]),*),
        }
    };
}

/// The table of the functions that a bulk call runs.
pub static FUNCTIONS: &[Function] = &[
    row!(
        1,
        cell_temperature,
        sandia_module_temperature,
        ["poa_global", "temp_air", "wind_speed", "a", "b"],
        [0, 1, 2, 3, 4]
    ),
    row!(
        2,
        cell_temperature,
        sandia_cell_temperature,
        ["poa_global", "temp_air", "wind_speed", "a", "b", "delta_t"],
        [0, 1, 2, 3, 4, 5]
    ),
    row!(
        3,
        cell_temperature,
        faiman_temperature,
        ["poa_global", "temp_air", "wind_speed", "u0", "u1"],
        [0, 1, 2, 3, 4]
    ),
    row!(
        4,
        cell_temperature,
        pvsyst_temperature,
        [
            "poa_global",
            "temp_air",
            "wind_speed",
            "u_c",
            "u_v",
            "module_efficiency",
            "alpha_absorption"
        ],
        [0, 1, 2, 3, 4, 5, 6]
    ),
    row!(
        5,
        cell_temperature,
        ross_temperature,
        ["poa_global", "temp_air", "noct"],
        [0, 1, 2]
    ),
    row!(
        6,
        cell_temperature,
        noct_simple_temperature,
        [
            "poa_global",
            "temp_air",
            "noct",
            "module_efficiency",
            "transmittance_absorptance"
        ],
        [0, 1, 2, 3, 4]
    ),
    row!(
        7,
        cell_temperature,
        generic_linear_temperature,
        [
            "poa_global",
            "temp_air",
            "wind_speed",
            "u_const",
            "du_wind",
            "module_efficiency",
            "absorptance"
        ],
        [0, 1, 2, 3, 4, 5, 6]
    ),
    row!(8, clearsky, haurwitz_ghi, ["zenith"], [0]),
    row!(
        9,
        decomposition,
        clearness_index,
        ["ghi", "zenith", "dni_extra"],
        [0, 1, 2]
    ),
    row!(
        10,
        decomposition,
        erbs_diffuse_fraction,
        ["clearness_index"],
        [0]
    ),
    row!(
        11,
        decomposition,
        boland_diffuse_fraction,
        ["clearness_index", "a", "b"],
        [0, 1, 2]
    ),
    row!(
        12,
        decomposition,
        orgill_hollands_diffuse_fraction,
        ["clearness_index"],
        [0]
    ),
    row!(
        13,
        decomposition,
        closure_dni,
        ["ghi", "dhi", "zenith"],
        [0, 1, 2]
    ),
    row!(
        14,
        decomposition,
        closure_ghi,
        ["dni", "dhi", "zenith"],
        [0, 1, 2]
    ),
    row!(
        15,
        decomposition,
        closure_dhi,
        ["ghi", "dni", "zenith"],
        [0, 1, 2]
    ),
    row!(
        16,
        decomposition,
        clearsky_index,
        ["ghi", "clearsky_ghi", "max_index"],
        [0, 1, 2]
    ),
    row!(17, decomposition, airmass_kasten1966, ["zenith"], [0]),
    row!(18, decomposition, disc_kn, ["kt", "airmass"], [0, 1]),
    row!(
        19,
        decomposition,
        disc,
        ["ghi", "zenith", "i0_normal", "airmass_absolute"],
        [0, 1, 2, 3]
    ),
    row!(20, delta_t, delta_t, ["year"], [0]),
    row!(
        21,
        geometry,
        cos_angle_of_incidence,
        [
            "surface_tilt",
            "surface_azimuth",
            "solar_zenith",
            "solar_azimuth"
        ],
        [0, 1, 2, 3]
    ),
    row!(22, geometry, relative_air_mass, ["zenith"], [0]),
    row!(
        23,
        geometry,
        absolute_air_mass,
        ["relative_air_mass", "pressure"],
        [0, 1]
    ),
    row!(
        24,
        geometry,
        extraterrestrial_irradiance,
        ["day_of_year", "solar_constant"],
        [0, 1]
    ),
    row!(
        25,
        geometry,
        tracker_ideal_rotation,
        ["solar_zenith", "solar_azimuth", "axis_tilt", "axis_azimuth"],
        [0, 1, 2, 3]
    ),
    row!(
        26,
        geometry,
        profile_angle,
        ["solar_zenith", "solar_azimuth", "surface_azimuth"],
        [0, 1, 2]
    ),
    row!(
        27,
        geometry,
        masking_angle,
        ["surface_tilt", "gcr", "slant_height"],
        [0, 1, 2]
    ),
    row!(
        28,
        geometry,
        row_shaded_fraction,
        ["profile_angle", "surface_tilt", "gcr"],
        [0, 1, 2]
    ),
    row!(
        29,
        geometry,
        masked_sky_view_factor,
        ["surface_tilt", "masking_angle"],
        [0, 1]
    ),
    row!(30, iam, ashrae_iam, ["aoi", "b0"], [0, 1]),
    row!(31, iam, martin_ruiz_iam, ["aoi", "a_r"], [0, 1]),
    row!(
        32,
        iam,
        physical_iam,
        ["aoi", "n", "extinction", "thickness"],
        [0, 1, 2, 3]
    ),
    row!(33, iam, schlick_iam, ["aoi"], [0]),
    row!(
        34,
        position,
        hour_angle,
        ["hours_ut", "longitude", "equation_of_time"],
        [0, 1, 2]
    ),
    row!(
        35,
        position,
        sunset_hour_angle,
        ["latitude", "declination"],
        [0, 1]
    ),
    row!(
        36,
        position,
        daily_extraterrestrial_horizontal,
        ["latitude", "declination", "dni_extra"],
        [0, 1, 2]
    ),
    row!(
        37,
        single_diode,
        current_at_voltage,
        ["v", "il", "i0", "a", "rs", "rsh"],
        [0, 1, 2, 3, 4, 5]
    ),
    row!(
        38,
        single_diode,
        voltage_at_current,
        ["i", "il", "i0", "a", "rs", "rsh"],
        [0, 1, 2, 3, 4, 5]
    ),
    row!(
        39,
        single_diode,
        open_circuit_voltage,
        ["il", "i0", "a", "rs", "rsh"],
        [0, 1, 2, 3, 4]
    ),
    row!(
        40,
        single_diode,
        short_circuit_current,
        ["il", "i0", "a", "rs", "rsh"],
        [0, 1, 2, 3, 4]
    ),
    row!(
        41,
        transposition,
        isotropic_sky_diffuse,
        ["surface_tilt", "dhi"],
        [0, 1]
    ),
    row!(
        42,
        transposition,
        ground_diffuse,
        ["surface_tilt", "ghi", "albedo"],
        [0, 1, 2]
    ),
    row!(
        43,
        transposition,
        beam_component,
        [
            "surface_tilt",
            "surface_azimuth",
            "solar_zenith",
            "solar_azimuth",
            "dni"
        ],
        [0, 1, 2, 3, 4]
    ),
    row!(
        44,
        transposition,
        hay_davies_sky_diffuse,
        [
            "surface_tilt",
            "surface_azimuth",
            "solar_zenith",
            "solar_azimuth",
            "dni",
            "dhi",
            "dni_extra"
        ],
        [0, 1, 2, 3, 4, 5, 6]
    ),
    row!(
        45,
        transposition,
        reindl_sky_diffuse,
        [
            "surface_tilt",
            "surface_azimuth",
            "solar_zenith",
            "solar_azimuth",
            "dni",
            "ghi",
            "dhi",
            "dni_extra"
        ],
        [0, 1, 2, 3, 4, 5, 6, 7]
    ),
    row!(
        46,
        transposition,
        klucher_sky_diffuse,
        [
            "surface_tilt",
            "surface_azimuth",
            "solar_zenith",
            "solar_azimuth",
            "ghi",
            "dhi"
        ],
        [0, 1, 2, 3, 4, 5]
    ),
    row!(
        47,
        transposition,
        king_sky_diffuse,
        ["surface_tilt", "solar_zenith", "ghi", "dhi"],
        [0, 1, 2, 3]
    ),
    row!(
        48,
        transposition,
        perez_sky_diffuse,
        [
            "surface_tilt",
            "surface_azimuth",
            "solar_zenith",
            "solar_azimuth",
            "dni",
            "dhi",
            "dni_extra",
            "airmass_absolute"
        ],
        [0, 1, 2, 3, 4, 5, 6, 7]
    ),
];

/// Finds a function of the table by its number. Use it to read the names of its inputs.
///
/// # Usage
///
/// Use it when a binding has a number and needs the function.
///
/// # Examples
///
/// ```
/// let f = ricemath_solar::bulk::function_by_id(1).unwrap();
/// assert_eq!(f.id, 1);
/// ```
///
/// # References
///
/// Method: `docs/methods/bulk.md#function_by_id`.
///
/// # See also
///
/// [`function_by_name`] finds it by name.
///
/// Optional reading: [lookup table](https://en.wikipedia.org/wiki/Lookup_table). This article
/// explains the idea; it is not a scientific citation for this implementation.
#[must_use]
pub fn function_by_id(id: u32) -> Option<&'static Function> {
    FUNCTIONS.iter().find(|f| f.id == id)
}

/// Finds a function of the table by its name. Use it to get the number for a call.
///
/// # Usage
///
/// Use it when a caller has a name such as `"faiman_temperature"` and needs the function.
///
/// # Examples
///
/// ```
/// let f = ricemath_solar::bulk::function_by_name("faiman_temperature").unwrap();
/// assert_eq!(f.inputs.len(), 5);
/// ```
///
/// # References
///
/// Method: `docs/methods/bulk.md#function_by_name`.
///
/// # See also
///
/// [`function_by_id`] finds it by number.
///
/// Optional reading: [lookup table](https://en.wikipedia.org/wiki/Lookup_table). This article
/// explains the idea; it is not a scientific citation for this implementation.
#[must_use]
pub fn function_by_name(name: &str) -> Option<&'static Function> {
    FUNCTIONS.iter().find(|f| f.name == name)
}

fn status_of(e: Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => STATUS_INVALID_INPUT,
        Error::NoValue { .. } => STATUS_NO_VALUE,
    }
}

fn check_call<T>(
    f: &Function,
    inputs: &[&[T]],
    outputs: &[&mut [T]],
    rows: usize,
) -> Result<(), BulkError> {
    if inputs.len() != f.inputs.len() {
        return Err(BulkError::InputCount {
            expected: f.inputs.len(),
            found: inputs.len(),
        });
    }
    if outputs.len() != f.outputs.len() {
        return Err(BulkError::OutputCount {
            expected: f.outputs.len(),
            found: outputs.len(),
        });
    }
    for a in inputs {
        if a.len() != rows && a.len() != 1 {
            return Err(BulkError::LengthMismatch {
                rows,
                found: a.len(),
            });
        }
    }
    for a in outputs {
        if a.len() != rows {
            return Err(BulkError::LengthMismatch {
                rows,
                found: a.len(),
            });
        }
    }
    Ok(())
}

fn run<T: Float>(
    f: fn(&[T; MAX_ARGS]) -> Result<T, Error>,
    inputs: &[&[T]],
    out: &mut [T],
    row_status: &mut [i32],
) {
    let nan = T::from_f64(f64::NAN);
    for (r, (o, s)) in out.iter_mut().zip(row_status.iter_mut()).enumerate() {
        let mut x = [nan; MAX_ARGS];
        for (slot, col) in x.iter_mut().zip(inputs) {
            *slot = col.get(r).or_else(|| col.first()).copied().unwrap_or(nan);
        }
        match f(&x) {
            Ok(v) => {
                *o = v;
                *s = STATUS_OK;
            }
            Err(e) => {
                *o = nan;
                *s = status_of(e);
            }
        }
    }
}

/// Runs one function of the table on many rows in f64. Use it to compute a whole column
/// with one call instead of one call for each row.
///
/// Each row has the bits of the plain function. A bad row has `NaN` in its result and a code
/// that is not 0 in `row_status` (see the module doc); the other rows are still computed.
/// An input of length 1 is used for every row.
///
/// # Usage
///
/// Use it with `function` from [`function_by_name`], one input array for each input, one result
/// array, and a `row_status` array. The number of rows is the length of `row_status`.
///
/// # Errors
///
/// Returns a [`BulkError`] for an unknown function or arrays with wrong lengths or counts;
/// nothing is written then.
///
/// # Examples
///
/// ```
/// use ricemath_solar::bulk::{call_batch, function_by_name};
/// let id = function_by_name("ross_temperature").unwrap().id;
/// let mut out = [0.0; 2];
/// let mut status = [0; 2];
/// call_batch(
///     id,
///     &[&[800.0, -1.0], &[20.0], &[45.0]],
///     &mut [&mut out],
///     &mut status,
/// )
/// .unwrap();
/// assert_eq!(status, [0, 1]);
/// assert!(out[1].is_nan());
/// ```
///
/// # References
///
/// Method: `docs/methods/bulk.md#call_batch`.
///
/// # See also
///
/// [`call_batch_f32`] is the f32 form; [`FUNCTIONS`] is the table.
///
/// Optional reading: [batch processing](https://en.wikipedia.org/wiki/Batch_processing). This
/// article explains the idea; it is not a scientific citation for this implementation.
pub fn call_batch(
    function: u32,
    inputs: &[&[f64]],
    outputs: &mut [&mut [f64]],
    row_status: &mut [i32],
) -> Result<(), BulkError> {
    let f = function_by_id(function).ok_or(BulkError::UnknownFunction(function))?;
    check_call(f, inputs, outputs, row_status.len())?;
    if let Some(out) = outputs.first_mut() {
        run(f.f64_fn, inputs, out, row_status);
    }
    Ok(())
}

/// Runs one function of the table on many rows in f32. Use it as [`call_batch`] when the data
/// is single precision.
///
/// Each row has the bits of the plain function with `f32`. The codes and the rules of
/// [`call_batch`] apply.
///
/// # Usage
///
/// Use it with the same arguments as [`call_batch`], in `f32`.
///
/// # Errors
///
/// Returns a [`BulkError`] as [`call_batch`] does; nothing is written then.
///
/// # Examples
///
/// ```
/// use ricemath_solar::bulk::{call_batch_f32, function_by_name};
/// let id = function_by_name("ross_temperature").unwrap().id;
/// let mut out = [0.0_f32; 1];
/// let mut status = [0; 1];
/// call_batch_f32(id, &[&[800.0], &[20.0], &[45.0]], &mut [&mut out], &mut status).unwrap();
/// assert_eq!(status, [0]);
/// ```
///
/// # References
///
/// Method: `docs/methods/bulk.md#call_batch_f32`.
///
/// # See also
///
/// [`call_batch`] is the f64 form.
///
/// Optional reading: [single precision](https://en.wikipedia.org/wiki/Single-precision_floating-point_format).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn call_batch_f32(
    function: u32,
    inputs: &[&[f32]],
    outputs: &mut [&mut [f32]],
    row_status: &mut [i32],
) -> Result<(), BulkError> {
    let f = function_by_id(function).ok_or(BulkError::UnknownFunction(function))?;
    check_call(f, inputs, outputs, row_status.len())?;
    if let Some(out) = outputs.first_mut() {
        run(f.f32_fn, inputs, out, row_status);
    }
    Ok(())
}
