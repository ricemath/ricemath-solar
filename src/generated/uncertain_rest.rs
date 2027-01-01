// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Forms with uncertainty generated from the plain functions.
use crate::Float;
use crate::numeric_slope::std_devs;
use crate::uncertain::UncertainError;
use crate::uncertain::{Measured, Uncertain};
pub use crate::uncertain_rest_hand::*;

/// [`disc_kn`](crate::decomposition::disc_kn) for independent measured inputs.
///
/// Checked central differences give the first-order standard deviation. The value has the
/// exact bits of the plain result. Units and valid ranges are those of the plain function.
///
/// Precision: slopes are evaluated in f64; the standard deviation is rounded to the caller's type.
///
/// # Errors
/// Those of the plain function, or no single finite slope at an uncertain input.
///
/// # Usage
/// Pass measured inputs with independent standard deviations.
///
/// # Examples
/// ```
/// use ricemath_solar::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_solar::uncertain_rest::disc_kn_u(m(0.55, 0.001), m(1.5, 0.003)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#disc_kn_u` (derived in this repository).
pub fn disc_kn_u<T: Float>(
    kt: Measured<T>,
    airmass: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::decomposition::disc_kn(kt.value(), airmass.value())?;
    let (spread, warning) = std_devs(
        |[kt, airmass]: &[f64; 2]| {
            crate::decomposition::disc_kn::<f64>(*kt, *airmass)
                .ok()
                .map(|r| [r])
        },
        &["kt", "airmass"],
        &[kt.value().to_f64(), airmass.value().to_f64()],
        &[kt.std_dev().to_f64(), airmass.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`disc`](crate::decomposition::disc) for independent measured inputs.
///
/// Checked central differences give the first-order standard deviation. The value has the
/// exact bits of the plain result. Units and valid ranges are those of the plain function.
///
/// Precision: slopes are evaluated in f64; the standard deviation is rounded to the caller's type.
///
/// # Errors
/// Those of the plain function, or no single finite slope at an uncertain input.
///
/// # Usage
/// Pass measured inputs with independent standard deviations.
///
/// # Examples
/// ```
/// use ricemath_solar::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_solar::uncertain_rest::disc_u(m(600.0, 1.2), m(40.0, 0.08), m(1361.0, 2.7), m(1.3, 0.0026)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#disc_u` (derived in this repository).
pub fn disc_u<T: Float>(
    ghi: Measured<T>,
    zenith: Measured<T>,
    i0_normal: Measured<T>,
    airmass_absolute: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::decomposition::disc(
        ghi.value(),
        zenith.value(),
        i0_normal.value(),
        airmass_absolute.value(),
    )?;
    let (spread, warning) = std_devs(
        |[ghi, zenith, i0_normal, airmass_absolute]: &[f64; 4]| {
            crate::decomposition::disc::<f64>(*ghi, *zenith, *i0_normal, *airmass_absolute)
                .ok()
                .map(|r| [r])
        },
        &["ghi", "zenith", "i0_normal", "airmass_absolute"],
        &[
            ghi.value().to_f64(),
            zenith.value().to_f64(),
            i0_normal.value().to_f64(),
            airmass_absolute.value().to_f64(),
        ],
        &[
            ghi.std_dev().to_f64(),
            zenith.std_dev().to_f64(),
            i0_normal.std_dev().to_f64(),
            airmass_absolute.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`current_at_voltage`](crate::single_diode::current_at_voltage) for independent measured inputs.
///
/// Checked central differences give the first-order standard deviation. The value has the
/// exact bits of the plain result. Units and valid ranges are those of the plain function.
///
/// Precision: slopes are evaluated in f64; the standard deviation is rounded to the caller's type.
///
/// # Errors
/// Those of the plain function, or no single finite slope at an uncertain input.
///
/// # Usage
/// Pass measured inputs with independent standard deviations.
///
/// # Examples
/// ```
/// use ricemath_solar::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_solar::uncertain_rest::current_at_voltage_u(m(20.0, 0.04), m(6.0, 0.012), m(1e-10, 2e-13), m(1.8, 0.0036), m(0.3, 0.0006), m(300.0, 0.6)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#current_at_voltage_u` (derived in this repository).
pub fn current_at_voltage_u<T: Float>(
    v: Measured<T>,
    il: Measured<T>,
    i0: Measured<T>,
    a: Measured<T>,
    rs: Measured<T>,
    rsh: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::single_diode::current_at_voltage(
        v.value(),
        il.value(),
        i0.value(),
        a.value(),
        rs.value(),
        rsh.value(),
    )?;
    let (spread, warning) = std_devs(
        |[v, il, i0, a, rs, rsh]: &[f64; 6]| {
            crate::single_diode::current_at_voltage::<f64>(*v, *il, *i0, *a, *rs, *rsh)
                .ok()
                .map(|r| [r])
        },
        &["v", "il", "i0", "a", "rs", "rsh"],
        &[
            v.value().to_f64(),
            il.value().to_f64(),
            i0.value().to_f64(),
            a.value().to_f64(),
            rs.value().to_f64(),
            rsh.value().to_f64(),
        ],
        &[
            v.std_dev().to_f64(),
            il.std_dev().to_f64(),
            i0.std_dev().to_f64(),
            a.std_dev().to_f64(),
            rs.std_dev().to_f64(),
            rsh.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`voltage_at_current`](crate::single_diode::voltage_at_current) for independent measured inputs.
///
/// Checked central differences give the first-order standard deviation. The value has the
/// exact bits of the plain result. Units and valid ranges are those of the plain function.
///
/// Precision: slopes are evaluated in f64; the standard deviation is rounded to the caller's type.
///
/// # Errors
/// Those of the plain function, or no single finite slope at an uncertain input.
///
/// # Usage
/// Pass measured inputs with independent standard deviations.
///
/// # Examples
/// ```
/// use ricemath_solar::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_solar::uncertain_rest::voltage_at_current_u(m(4.0, 0.008), m(6.0, 0.012), m(1e-10, 2e-13), m(1.8, 0.0036), m(0.3, 0.0006), m(300.0, 0.6)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#voltage_at_current_u` (derived in this repository).
pub fn voltage_at_current_u<T: Float>(
    i: Measured<T>,
    il: Measured<T>,
    i0: Measured<T>,
    a: Measured<T>,
    rs: Measured<T>,
    rsh: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::single_diode::voltage_at_current(
        i.value(),
        il.value(),
        i0.value(),
        a.value(),
        rs.value(),
        rsh.value(),
    )?;
    let (spread, warning) = std_devs(
        |[i, il, i0, a, rs, rsh]: &[f64; 6]| {
            crate::single_diode::voltage_at_current::<f64>(*i, *il, *i0, *a, *rs, *rsh)
                .ok()
                .map(|r| [r])
        },
        &["i", "il", "i0", "a", "rs", "rsh"],
        &[
            i.value().to_f64(),
            il.value().to_f64(),
            i0.value().to_f64(),
            a.value().to_f64(),
            rs.value().to_f64(),
            rsh.value().to_f64(),
        ],
        &[
            i.std_dev().to_f64(),
            il.std_dev().to_f64(),
            i0.std_dev().to_f64(),
            a.std_dev().to_f64(),
            rs.std_dev().to_f64(),
            rsh.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`open_circuit_voltage`](crate::single_diode::open_circuit_voltage) for independent measured inputs.
///
/// Checked central differences give the first-order standard deviation. The value has the
/// exact bits of the plain result. Units and valid ranges are those of the plain function.
///
/// Precision: slopes are evaluated in f64; the standard deviation is rounded to the caller's type.
///
/// # Errors
/// Those of the plain function, or no single finite slope at an uncertain input.
///
/// # Usage
/// Pass measured inputs with independent standard deviations.
///
/// # Examples
/// ```
/// use ricemath_solar::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_solar::uncertain_rest::open_circuit_voltage_u(m(6.0, 0.012), m(1e-10, 2e-13), m(1.8, 0.0036), m(0.3, 0.0006), m(300.0, 0.6)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#open_circuit_voltage_u` (derived in this repository).
pub fn open_circuit_voltage_u<T: Float>(
    il: Measured<T>,
    i0: Measured<T>,
    a: Measured<T>,
    rs: Measured<T>,
    rsh: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::single_diode::open_circuit_voltage(
        il.value(),
        i0.value(),
        a.value(),
        rs.value(),
        rsh.value(),
    )?;
    let (spread, warning) = std_devs(
        |[il, i0, a, rs, rsh]: &[f64; 5]| {
            crate::single_diode::open_circuit_voltage::<f64>(*il, *i0, *a, *rs, *rsh)
                .ok()
                .map(|r| [r])
        },
        &["il", "i0", "a", "rs", "rsh"],
        &[
            il.value().to_f64(),
            i0.value().to_f64(),
            a.value().to_f64(),
            rs.value().to_f64(),
            rsh.value().to_f64(),
        ],
        &[
            il.std_dev().to_f64(),
            i0.std_dev().to_f64(),
            a.std_dev().to_f64(),
            rs.std_dev().to_f64(),
            rsh.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`short_circuit_current`](crate::single_diode::short_circuit_current) for independent measured inputs.
///
/// Checked central differences give the first-order standard deviation. The value has the
/// exact bits of the plain result. Units and valid ranges are those of the plain function.
///
/// Precision: slopes are evaluated in f64; the standard deviation is rounded to the caller's type.
///
/// # Errors
/// Those of the plain function, or no single finite slope at an uncertain input.
///
/// # Usage
/// Pass measured inputs with independent standard deviations.
///
/// # Examples
/// ```
/// use ricemath_solar::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_solar::uncertain_rest::short_circuit_current_u(m(6.0, 0.012), m(1e-10, 2e-13), m(1.8, 0.0036), m(0.3, 0.0006), m(300.0, 0.6)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#short_circuit_current_u` (derived in this repository).
pub fn short_circuit_current_u<T: Float>(
    il: Measured<T>,
    i0: Measured<T>,
    a: Measured<T>,
    rs: Measured<T>,
    rsh: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::single_diode::short_circuit_current(
        il.value(),
        i0.value(),
        a.value(),
        rs.value(),
        rsh.value(),
    )?;
    let (spread, warning) = std_devs(
        |[il, i0, a, rs, rsh]: &[f64; 5]| {
            crate::single_diode::short_circuit_current::<f64>(*il, *i0, *a, *rs, *rsh)
                .ok()
                .map(|r| [r])
        },
        &["il", "i0", "a", "rs", "rsh"],
        &[
            il.value().to_f64(),
            i0.value().to_f64(),
            a.value().to_f64(),
            rs.value().to_f64(),
            rsh.value().to_f64(),
        ],
        &[
            il.std_dev().to_f64(),
            i0.std_dev().to_f64(),
            a.std_dev().to_f64(),
            rs.std_dev().to_f64(),
            rsh.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}
