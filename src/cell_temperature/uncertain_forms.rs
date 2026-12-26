//! The uncertain forms (`_u` and `_propagate`) of the cell temperature functions.

use super::{
    faiman_temperature, generic_linear_temperature, noct_simple_temperature, pvsyst_temperature,
    ross_temperature, sandia_cell_temperature, sandia_module_temperature,
};
use crate::Float;
use crate::uncertain::{
    Correlation, Measured, Propagated, Spec, Uncertain, UncertainError, assemble,
};

const SANDIA_MODULE_TEMPERATURE_SPEC: Spec<5> = Spec {
    names: ["poa_global", "temp_air", "wind_speed", "a", "b"],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(0.0), None),
        (None, None),
        (None, None),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn sandia_module_temperature_gradient<T: Float>(values: &[T; 5]) -> [f64; 5] {
    let v: [f64; 5] = core::array::from_fn(|i| values[i].to_f64());
    let e = (v[3] + v[4] * v[2]).exp();
    [e, 1.0, v[0] * e * v[4], v[0] * e, v[0] * e * v[2]]
}

/// Calculates `sandia_module_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`sandia_module_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{sandia_module_temperature, sandia_module_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = sandia_module_temperature(800.0, 25.0, 2.0, -3.56, -0.075)?;
/// let r = sandia_module_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(2.0, 0.0)?, Measured::new(-3.56, 0.0)?, Measured::new(-0.075, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`sandia_module_temperature`] is the plain call; [`sandia_module_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn sandia_module_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    wind_speed: Measured<T>,
    a: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value(),
        temp_air.value(),
        wind_speed.value(),
        a.value(),
        b.value(),
    ];
    let std_devs = [
        poa_global.std_dev(),
        temp_air.std_dev(),
        wind_speed.std_dev(),
        a.std_dev(),
        b.std_dev(),
    ];
    let v = &values;
    assemble(
        &SANDIA_MODULE_TEMPERATURE_SPEC,
        sandia_module_temperature(v[0], v[1], v[2], v[3], v[4]),
        &values,
        &std_devs,
        None,
        sandia_module_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `sandia_module_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`sandia_module_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::sandia_module_temperature_propagate;
/// let r = sandia_module_temperature_propagate(&[800.0, 25.0, 2.0, -3.56, -0.075], &[0.5, 0.5, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`sandia_module_temperature`] is the plain call; [`sandia_module_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn sandia_module_temperature_propagate<T: Float>(
    values: &[T; 5],
    std_devs: &[T; 5],
    correlation: Correlation<'_, T, 5>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = values;
    assemble(
        &SANDIA_MODULE_TEMPERATURE_SPEC,
        sandia_module_temperature(v[0], v[1], v[2], v[3], v[4]),
        values,
        std_devs,
        correlation,
        sandia_module_temperature_gradient(values),
        true,
    )
}

const SANDIA_CELL_TEMPERATURE_SPEC: Spec<6> = Spec {
    names: ["poa_global", "temp_air", "wind_speed", "a", "b", "delta_t"],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(0.0), None),
        (None, None),
        (None, None),
        (None, None),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn sandia_cell_temperature_gradient<T: Float>(values: &[T; 6]) -> [f64; 6] {
    let v: [f64; 6] = core::array::from_fn(|i| values[i].to_f64());
    let e = (v[3] + v[4] * v[2]).exp();
    [
        e + v[5] / 1000.0,
        1.0,
        v[0] * e * v[4],
        v[0] * e,
        v[0] * e * v[2],
        v[0] / 1000.0,
    ]
}

/// Calculates `sandia_cell_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`sandia_cell_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{sandia_cell_temperature, sandia_cell_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = sandia_cell_temperature(800.0, 25.0, 2.0, -3.56, -0.075, 3.0)?;
/// let r = sandia_cell_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(2.0, 0.0)?, Measured::new(-3.56, 0.0)?, Measured::new(-0.075, 0.0)?, Measured::new(3.0, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`sandia_cell_temperature`] is the plain call; [`sandia_cell_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn sandia_cell_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    wind_speed: Measured<T>,
    a: Measured<T>,
    b: Measured<T>,
    delta_t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value(),
        temp_air.value(),
        wind_speed.value(),
        a.value(),
        b.value(),
        delta_t.value(),
    ];
    let std_devs = [
        poa_global.std_dev(),
        temp_air.std_dev(),
        wind_speed.std_dev(),
        a.std_dev(),
        b.std_dev(),
        delta_t.std_dev(),
    ];
    let v = &values;
    assemble(
        &SANDIA_CELL_TEMPERATURE_SPEC,
        sandia_cell_temperature(v[0], v[1], v[2], v[3], v[4], v[5]),
        &values,
        &std_devs,
        None,
        sandia_cell_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `sandia_cell_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`sandia_cell_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::sandia_cell_temperature_propagate;
/// let r = sandia_cell_temperature_propagate(&[800.0, 25.0, 2.0, -3.56, -0.075, 3.0], &[0.5, 0.5, 0.0, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`sandia_cell_temperature`] is the plain call; [`sandia_cell_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn sandia_cell_temperature_propagate<T: Float>(
    values: &[T; 6],
    std_devs: &[T; 6],
    correlation: Correlation<'_, T, 6>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let v = values;
    assemble(
        &SANDIA_CELL_TEMPERATURE_SPEC,
        sandia_cell_temperature(v[0], v[1], v[2], v[3], v[4], v[5]),
        values,
        std_devs,
        correlation,
        sandia_cell_temperature_gradient(values),
        true,
    )
}

const FAIMAN_TEMPERATURE_SPEC: Spec<5> = Spec {
    names: ["poa_global", "temp_air", "wind_speed", "u0", "u1"],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), None),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn faiman_temperature_gradient<T: Float>(values: &[T; 5]) -> [f64; 5] {
    let v: [f64; 5] = core::array::from_fn(|i| values[i].to_f64());
    let d = v[3] + v[4] * v[2];
    let d2 = d * d;
    [
        1.0 / d,
        1.0,
        -v[0] * v[4] / d2,
        -v[0] / d2,
        -v[0] * v[2] / d2,
    ]
}

/// Calculates `faiman_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`faiman_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{faiman_temperature, faiman_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = faiman_temperature(800.0, 25.0, 2.0, 25.0, 6.84)?;
/// let r = faiman_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(2.0, 0.0)?, Measured::new(25.0, 0.0)?, Measured::new(6.84, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`faiman_temperature`] is the plain call; [`faiman_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn faiman_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    wind_speed: Measured<T>,
    u0: Measured<T>,
    u1: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value(),
        temp_air.value(),
        wind_speed.value(),
        u0.value(),
        u1.value(),
    ];
    let std_devs = [
        poa_global.std_dev(),
        temp_air.std_dev(),
        wind_speed.std_dev(),
        u0.std_dev(),
        u1.std_dev(),
    ];
    let v = &values;
    assemble(
        &FAIMAN_TEMPERATURE_SPEC,
        faiman_temperature(v[0], v[1], v[2], v[3], v[4]),
        &values,
        &std_devs,
        None,
        faiman_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `faiman_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`faiman_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::faiman_temperature_propagate;
/// let r = faiman_temperature_propagate(&[800.0, 25.0, 2.0, 25.0, 6.84], &[0.5, 0.5, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`faiman_temperature`] is the plain call; [`faiman_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn faiman_temperature_propagate<T: Float>(
    values: &[T; 5],
    std_devs: &[T; 5],
    correlation: Correlation<'_, T, 5>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = values;
    assemble(
        &FAIMAN_TEMPERATURE_SPEC,
        faiman_temperature(v[0], v[1], v[2], v[3], v[4]),
        values,
        std_devs,
        correlation,
        faiman_temperature_gradient(values),
        true,
    )
}

const PVSYST_TEMPERATURE_SPEC: Spec<7> = Spec {
    names: [
        "poa_global",
        "temp_air",
        "wind_speed",
        "u_c",
        "u_v",
        "module_efficiency",
        "alpha_absorption",
    ],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), Some(1.0)),
        (Some(0.0), Some(1.0)),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn pvsyst_temperature_gradient<T: Float>(values: &[T; 7]) -> [f64; 7] {
    let v: [f64; 7] = core::array::from_fn(|i| values[i].to_f64());
    let d = v[3] + v[4] * v[2];
    let d2 = d * d;
    let n = v[0] * v[6] * (1.0 - v[5]);
    [
        v[6] * (1.0 - v[5]) / d,
        1.0,
        -n * v[4] / d2,
        -n / d2,
        -n * v[2] / d2,
        -v[0] * v[6] / d,
        v[0] * (1.0 - v[5]) / d,
    ]
}

/// Calculates `pvsyst_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`pvsyst_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{pvsyst_temperature, pvsyst_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = pvsyst_temperature(800.0, 25.0, 2.0, 29.0, 0.0, 0.1, 0.9)?;
/// let r = pvsyst_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(2.0, 0.0)?, Measured::new(29.0, 0.0)?, Measured::new(0.0, 0.0)?, Measured::new(0.1, 0.0)?, Measured::new(0.9, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`pvsyst_temperature`] is the plain call; [`pvsyst_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn pvsyst_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    wind_speed: Measured<T>,
    u_c: Measured<T>,
    u_v: Measured<T>,
    module_efficiency: Measured<T>,
    alpha_absorption: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value(),
        temp_air.value(),
        wind_speed.value(),
        u_c.value(),
        u_v.value(),
        module_efficiency.value(),
        alpha_absorption.value(),
    ];
    let std_devs = [
        poa_global.std_dev(),
        temp_air.std_dev(),
        wind_speed.std_dev(),
        u_c.std_dev(),
        u_v.std_dev(),
        module_efficiency.std_dev(),
        alpha_absorption.std_dev(),
    ];
    let v = &values;
    assemble(
        &PVSYST_TEMPERATURE_SPEC,
        pvsyst_temperature(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
        &values,
        &std_devs,
        None,
        pvsyst_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `pvsyst_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`pvsyst_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::pvsyst_temperature_propagate;
/// let r = pvsyst_temperature_propagate(&[800.0, 25.0, 2.0, 29.0, 0.0, 0.1, 0.9], &[0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`pvsyst_temperature`] is the plain call; [`pvsyst_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn pvsyst_temperature_propagate<T: Float>(
    values: &[T; 7],
    std_devs: &[T; 7],
    correlation: Correlation<'_, T, 7>,
) -> Result<Propagated<T, 7>, UncertainError> {
    let v = values;
    assemble(
        &PVSYST_TEMPERATURE_SPEC,
        pvsyst_temperature(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
        values,
        std_devs,
        correlation,
        pvsyst_temperature_gradient(values),
        true,
    )
}

const ROSS_TEMPERATURE_SPEC: Spec<3> = Spec {
    names: ["poa_global", "temp_air", "noct"],
    ranges: [(Some(0.0), None), (None, None), (Some(20.0), None)],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn ross_temperature_gradient<T: Float>(values: &[T; 3]) -> [f64; 3] {
    let v: [f64; 3] = core::array::from_fn(|i| values[i].to_f64());
    [(v[2] - 20.0) / 800.0, 1.0, v[0] / 800.0]
}

/// Calculates `ross_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`ross_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{ross_temperature, ross_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = ross_temperature(800.0, 25.0, 45.0)?;
/// let r = ross_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(45.0, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`ross_temperature`] is the plain call; [`ross_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn ross_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    noct: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [poa_global.value(), temp_air.value(), noct.value()];
    let std_devs = [poa_global.std_dev(), temp_air.std_dev(), noct.std_dev()];
    let v = &values;
    assemble(
        &ROSS_TEMPERATURE_SPEC,
        ross_temperature(v[0], v[1], v[2]),
        &values,
        &std_devs,
        None,
        ross_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `ross_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`ross_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::ross_temperature_propagate;
/// let r = ross_temperature_propagate(&[800.0, 25.0, 45.0], &[0.5, 0.5, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`ross_temperature`] is the plain call; [`ross_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn ross_temperature_propagate<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Correlation<'_, T, 3>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let v = values;
    assemble(
        &ROSS_TEMPERATURE_SPEC,
        ross_temperature(v[0], v[1], v[2]),
        values,
        std_devs,
        correlation,
        ross_temperature_gradient(values),
        true,
    )
}

const NOCT_SIMPLE_TEMPERATURE_SPEC: Spec<5> = Spec {
    names: [
        "poa_global",
        "temp_air",
        "noct",
        "module_efficiency",
        "transmittance_absorptance",
    ],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(20.0), None),
        (Some(0.0), Some(1.0)),
        (Some(0.0), Some(1.0)),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn noct_simple_temperature_gradient<T: Float>(values: &[T; 5]) -> [f64; 5] {
    let v: [f64; 5] = core::array::from_fn(|i| values[i].to_f64());
    let f = 1.0 - v[3] / v[4];
    [
        (v[2] - 20.0) / 800.0 * f,
        1.0,
        v[0] / 800.0 * f,
        -v[0] / 800.0 * (v[2] - 20.0) / v[4],
        v[0] / 800.0 * (v[2] - 20.0) * v[3] / (v[4] * v[4]),
    ]
}

/// Calculates `noct_simple_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`noct_simple_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{noct_simple_temperature, noct_simple_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = noct_simple_temperature(800.0, 25.0, 45.0, 0.1, 0.9)?;
/// let r = noct_simple_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(45.0, 0.0)?, Measured::new(0.1, 0.0)?, Measured::new(0.9, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`noct_simple_temperature`] is the plain call; [`noct_simple_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn noct_simple_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    noct: Measured<T>,
    module_efficiency: Measured<T>,
    transmittance_absorptance: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value(),
        temp_air.value(),
        noct.value(),
        module_efficiency.value(),
        transmittance_absorptance.value(),
    ];
    let std_devs = [
        poa_global.std_dev(),
        temp_air.std_dev(),
        noct.std_dev(),
        module_efficiency.std_dev(),
        transmittance_absorptance.std_dev(),
    ];
    let v = &values;
    assemble(
        &NOCT_SIMPLE_TEMPERATURE_SPEC,
        noct_simple_temperature(v[0], v[1], v[2], v[3], v[4]),
        &values,
        &std_devs,
        None,
        noct_simple_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `noct_simple_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`noct_simple_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::noct_simple_temperature_propagate;
/// let r = noct_simple_temperature_propagate(&[800.0, 25.0, 45.0, 0.1, 0.9], &[0.5, 0.5, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`noct_simple_temperature`] is the plain call; [`noct_simple_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn noct_simple_temperature_propagate<T: Float>(
    values: &[T; 5],
    std_devs: &[T; 5],
    correlation: Correlation<'_, T, 5>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = values;
    assemble(
        &NOCT_SIMPLE_TEMPERATURE_SPEC,
        noct_simple_temperature(v[0], v[1], v[2], v[3], v[4]),
        values,
        std_devs,
        correlation,
        noct_simple_temperature_gradient(values),
        true,
    )
}

const GENERIC_LINEAR_TEMPERATURE_SPEC: Spec<7> = Spec {
    names: [
        "poa_global",
        "temp_air",
        "wind_speed",
        "u_const",
        "du_wind",
        "module_efficiency",
        "absorptance",
    ],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), Some(1.0)),
        (Some(0.0), Some(1.0)),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn generic_linear_temperature_gradient<T: Float>(values: &[T; 7]) -> [f64; 7] {
    let v: [f64; 7] = core::array::from_fn(|i| values[i].to_f64());
    let d = v[3] + v[4] * v[2];
    let d2 = d * d;
    let q = v[0] * (v[6] - v[5]);
    [
        (v[6] - v[5]) / d,
        1.0,
        -q * v[4] / d2,
        -q / d2,
        -q * v[2] / d2,
        -v[0] / d,
        v[0] / d,
    ]
}

/// Calculates `generic_linear_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`generic_linear_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{generic_linear_temperature, generic_linear_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = generic_linear_temperature(800.0, 25.0, 2.0, 25.0, 6.84, 0.1, 0.9)?;
/// let r = generic_linear_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(2.0, 0.0)?, Measured::new(25.0, 0.0)?, Measured::new(6.84, 0.0)?, Measured::new(0.1, 0.0)?, Measured::new(0.9, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`generic_linear_temperature`] is the plain call; [`generic_linear_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn generic_linear_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    wind_speed: Measured<T>,
    u_const: Measured<T>,
    du_wind: Measured<T>,
    module_efficiency: Measured<T>,
    absorptance: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value(),
        temp_air.value(),
        wind_speed.value(),
        u_const.value(),
        du_wind.value(),
        module_efficiency.value(),
        absorptance.value(),
    ];
    let std_devs = [
        poa_global.std_dev(),
        temp_air.std_dev(),
        wind_speed.std_dev(),
        u_const.std_dev(),
        du_wind.std_dev(),
        module_efficiency.std_dev(),
        absorptance.std_dev(),
    ];
    let v = &values;
    assemble(
        &GENERIC_LINEAR_TEMPERATURE_SPEC,
        generic_linear_temperature(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
        &values,
        &std_devs,
        None,
        generic_linear_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `generic_linear_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`generic_linear_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::generic_linear_temperature_propagate;
/// let r = generic_linear_temperature_propagate(&[800.0, 25.0, 2.0, 25.0, 6.84, 0.1, 0.9], &[0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`generic_linear_temperature`] is the plain call; [`generic_linear_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn generic_linear_temperature_propagate<T: Float>(
    values: &[T; 7],
    std_devs: &[T; 7],
    correlation: Correlation<'_, T, 7>,
) -> Result<Propagated<T, 7>, UncertainError> {
    let v = values;
    assemble(
        &GENERIC_LINEAR_TEMPERATURE_SPEC,
        generic_linear_temperature(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
        values,
        std_devs,
        correlation,
        generic_linear_temperature_gradient(values),
        true,
    )
}
