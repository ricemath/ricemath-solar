//! Fixed-size adapters for the remaining uncertainty forms.
use crate::Float;
use crate::numeric_slope::std_devs;
use crate::uncertain::{Measured, Uncertain, UncertainError, Warning};

fn results<T: Float, const M: usize>(
    values: [T; M],
    spread: [f64; M],
    warning: Option<Warning>,
) -> [Uncertain<T>; M] {
    let mut out = values.map(|value| Uncertain {
        value,
        std_dev: T::ZERO,
        warning,
    });
    for (o, s) in out.iter_mut().zip(spread) {
        o.std_dev = T::from_f64(s);
    }
    out
}

/// Julian day with an uncertain fractional day and exact calendar year and month.
///
/// Precision: the day derivative is exactly one. At the Gregorian reform seam there is
/// no derivative for an uncertain day. The value has exactly the bits of `julian_day`.
///
/// # Errors
/// The plain calendar errors, or no derivative at the reform seam.
///
/// # Usage
/// Pass measured inputs in the same units as the plain function.
///
/// # Examples
/// ```
/// use `ricemath_solar`::{uncertain::Measured, `uncertain_rest`::`julian_day_u`};
/// let r = julian_day_u(2026, 6, Measured::new(12.5, 0.02).unwrap()).unwrap();
/// `assert_eq`!(r.`std_dev`, 0.02);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#julian_day_u` (derived in this repository).
///
/// # See also
/// [`crate::uncertain_rest`]: scalar forms using the same independent-input rule.
pub fn julian_day_u(
    year: i32,
    month: u32,
    day: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let value = crate::time::julian_day(year, month, day.value())?;
    if year == 1582
        && month == 10
        && day.value().to_bits() == 15.0_f64.to_bits()
        && day.std_dev() > 0.0
    {
        return Err(UncertainError::Unavailable {
            reason: "calendar reform seam",
        });
    }
    let near_seam = year == 1582
        && month == 10
        && day.std_dev() > 0.0
        && (day.value() - 15.0).abs() <= 2.0 * day.std_dev();
    let warning = (day.std_dev() > 0.0
        && (day.value() - 2.0 * day.std_dev() < 1.0
            || day.value() + 2.0 * day.std_dev() >= 32.0
            || near_seam))
        .then_some(Warning::NearLimit { input: "day" });
    Ok(Uncertain {
        value,
        std_dev: day.std_dev(),
        warning,
    })
}

/// SAPM modifier with independently measured angle and six polynomial coefficients.
///
/// Precision: checked f64 slopes, rounded once for the standard deviation. Plain value bits
/// are preserved, including the clipped branches. A seam with unequal slopes is unavailable.
///
/// # Errors
/// Plain SAPM errors or no single finite slope.
///
/// # Usage
/// Pass measured inputs in the same units as the plain function.
///
/// # Examples
/// ```
/// use `ricemath_solar`::{uncertain::Measured, `uncertain_rest`::`sapm_iam_u`};
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = sapm_iam_u(m(30.0_f64, 0.06), &[m(1.0, 0.002), m(-0.001, 0.000002), m(0.0, 0.0), m(0.0, 0.0), m(0.0, 0.0), m(0.0, 0.0)]).unwrap();
/// assert!(r.`std_dev` > 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#sapm_iam_u` (derived in this repository).
///
/// # See also
/// [`crate::uncertain_rest`]: scalar forms using the same independent-input rule.
pub fn sapm_iam_u<T: Float>(
    aoi: Measured<T>,
    b: &[Measured<T>; 6],
) -> Result<Uncertain<T>, UncertainError> {
    let [b0, b1, b2, b3, b4, b5] = *b;
    let inputs = [aoi, b0, b1, b2, b3, b4, b5];
    let value = crate::iam::sapm_iam(aoi.value(), &b.map(|m| m.value()))?;
    let ([s], warning) = std_devs(
        |[a, b0, b1, b2, b3, b4, b5]| {
            crate::iam::sapm_iam(*a, &[*b0, *b1, *b2, *b3, *b4, *b5])
                .ok()
                .map(|r| [r])
        },
        &["aoi", "b0", "b1", "b2", "b3", "b4", "b5"],
        &inputs.map(|m| m.value().to_f64()),
        &inputs.map(|m| m.std_dev().to_f64()),
    )?;
    Ok(Uncertain {
        value,
        std_dev: T::from_f64(s),
        warning,
    })
}

/// `desoto_parameters` with independent measured inputs; output order: il, i0, a, rs, rsh.
///
/// Units and ranges are those of the plain function. Plain value bits are preserved.
/// Precision: checked f64 differences; standard deviations are rounded to the caller's type.
///
/// # Errors
/// Plain function errors or no single finite slope for an uncertain input.
///
/// # Usage
/// Pass measured inputs in the same units as the plain function.
///
/// # Examples
/// ```
/// use `ricemath_solar`::{uncertain::Measured, `uncertain_rest`::`desoto_parameters_u`};
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = desoto_parameters_u([m(800.0, 1.6), m(35.0, 0.07), m(0.003, 0.000006), m(1.8, 0.0036), m(6.0, 0.012), m(1e-10, 2e-13), m(300.0, 0.6), m(0.3, 0.0006), m(1.121, 0.002), m(-0.0002677, 0.0000005)]).unwrap();
/// assert!(r[0].`std_dev` >= 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#desoto_parameters_u` (derived in this repository).
///
/// # See also
/// [`crate::uncertain_rest`]: scalar forms using the same independent-input rule.
pub fn desoto_parameters_u<T: Float>(
    inputs: [Measured<T>; 10],
) -> Result<[Uncertain<T>; 5], UncertainError> {
    let [
        s,
        t_cell,
        alpha_sc,
        a_ref,
        il_ref,
        saturation_ref,
        rsh_ref,
        rs,
        eg_ref,
        deg_dt,
    ] = inputs;
    let plain = crate::single_diode::desoto_parameters(
        s.value(),
        t_cell.value(),
        alpha_sc.value(),
        a_ref.value(),
        il_ref.value(),
        saturation_ref.value(),
        rsh_ref.value(),
        rs.value(),
        eg_ref.value(),
        deg_dt.value(),
    )?;
    let inputs = [
        s,
        t_cell,
        alpha_sc,
        a_ref,
        il_ref,
        saturation_ref,
        rsh_ref,
        rs,
        eg_ref,
        deg_dt,
    ];
    let (spread, warning) = std_devs(
        |[
            s,
            t_cell,
            alpha_sc,
            a_ref,
            il_ref,
            saturation_ref,
            rsh_ref,
            rs,
            eg_ref,
            deg_dt,
        ]: &[f64; 10]| {
            crate::single_diode::desoto_parameters(
                *s,
                *t_cell,
                *alpha_sc,
                *a_ref,
                *il_ref,
                *saturation_ref,
                *rsh_ref,
                *rs,
                *eg_ref,
                *deg_dt,
            )
            .ok()
            .map(|r| [r.il, r.i0, r.a, r.rs, r.rsh])
        },
        &[
            "s",
            "t_cell",
            "alpha_sc",
            "a_ref",
            "il_ref",
            "saturation_ref",
            "rsh_ref",
            "rs",
            "eg_ref",
            "deg_dt",
        ],
        &inputs.map(|m| m.value().to_f64()),
        &inputs.map(|m| m.std_dev().to_f64()),
    )?;
    Ok(results(
        [plain.il, plain.i0, plain.a, plain.rs, plain.rsh],
        spread,
        warning,
    ))
}

/// `max_power_point` with independent measured inputs; output order: `v_mp`, `i_mp`, `p_mp`, `i_sc`, `v_oc`, `fill_factor`.
///
/// Units and ranges are those of the plain function. Plain value bits are preserved.
/// Precision: checked f64 differences; standard deviations are rounded to the caller's type.
///
/// # Errors
/// Plain function errors or no single finite slope for an uncertain input.
///
/// # Usage
/// Pass measured inputs in the same units as the plain function.
///
/// # Examples
/// ```
/// use `ricemath_solar`::{uncertain::Measured, `uncertain_rest`::`max_power_point_u`};
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = max_power_point_u(m(6.0, 0.012), m(1e-10, 2e-13), m(1.8, 0.0036), m(0.3, 0.0006), m(300.0, 0.6)).unwrap();
/// assert!(r[0].`std_dev` >= 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#max_power_point_u` (derived in this repository).
///
/// # See also
/// [`crate::uncertain_rest`]: scalar forms using the same independent-input rule.
pub fn max_power_point_u<T: Float>(
    il: Measured<T>,
    i0: Measured<T>,
    a: Measured<T>,
    rs: Measured<T>,
    rsh: Measured<T>,
) -> Result<[Uncertain<T>; 6], UncertainError> {
    let plain = crate::single_diode::max_power_point(
        il.value(),
        i0.value(),
        a.value(),
        rs.value(),
        rsh.value(),
    )?;
    let inputs = [il, i0, a, rs, rsh];
    let (spread, warning) = std_devs(
        |[il, i0, a, rs, rsh]: &[f64; 5]| {
            crate::single_diode::max_power_point(*il, *i0, *a, *rs, *rsh)
                .ok()
                .map(|r| [r.v_mp, r.i_mp, r.p_mp, r.i_sc, r.v_oc, r.fill_factor])
        },
        &["il", "i0", "a", "rs", "rsh"],
        &inputs.map(|m| m.value().to_f64()),
        &inputs.map(|m| m.std_dev().to_f64()),
    )?;
    Ok(results(
        [
            plain.v_mp,
            plain.i_mp,
            plain.p_mp,
            plain.i_sc,
            plain.v_oc,
            plain.fill_factor,
        ],
        spread,
        warning,
    ))
}

/// Daily panel energy with independent measured fields and exact date and step count.
///
/// Arrays follow the public field order of `Site`, `Panel` and `ClearSky` respectively.
/// Results are beam, `sky_diffuse`, `ground_reflected`, `plane_energy`, `horizontal_energy`,
/// `peak_irradiance` and `output_kwh`, in the units of the plain call. `peak_hour` and
/// `sun_hours` are discrete step selections and have no first-order uncertainty here.
///
/// Precision: checked f64 slopes, preserving each plain result bit for bit. Shared inputs
/// are varied for the entire day, preserving their effect across all integration steps.
/// A change of the selected peak or sun-up steps can make a slope unavailable.
///
/// # Errors
/// Plain daily-energy errors or no single finite slope for an uncertain input.
///
/// # Usage
/// Pass measured inputs in the same units as the plain function.
///
/// # Examples
/// ```
/// use `ricemath_solar`::{uncertain::Measured, `uncertain_rest`::`panel_energy_day_u`};
/// let exact = |v| Measured::new(v, 0.0).unwrap();
/// let site = [48.0, 11.0, 500.0, 954.6, 12.0, 0.5667].map(exact);
/// let panel = [30.0, 180.0, 10.0, 0.2].map(exact);
/// let sky = [3.0, 0.2, 1361.0, 69.0].map(exact);
/// let r = panel_energy_day_u(2026, 6, 21, exact(1.0), &site, &panel, &sky, 24).unwrap();
/// `assert_eq`!(r[6].`std_dev`, 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain-rest.md#panel_energy_day_u` (derived in this repository).
///
/// # See also
/// [`crate::uncertain_rest`]: scalar forms using the same independent-input rule.
pub fn panel_energy_day_u(
    year: i32,
    month: u32,
    day: u32,
    utc_offset_hours: Measured<f64>,
    site: &[Measured<f64>; 6],
    panel: &[Measured<f64>; 4],
    sky: &[Measured<f64>; 4],
    steps: u32,
) -> Result<[Uncertain<f64>; 7], UncertainError> {
    let [
        latitude,
        longitude,
        elevation,
        pressure,
        temperature,
        atmospheric_refraction,
    ] = *site;
    let [tilt, azimuth, area_m2, efficiency] = *panel;
    let [linke_turbidity, albedo, solar_constant, delta_t] = *sky;
    let inputs = [
        utc_offset_hours,
        latitude,
        longitude,
        elevation,
        pressure,
        temperature,
        atmospheric_refraction,
        tilt,
        azimuth,
        area_m2,
        efficiency,
        linke_turbidity,
        albedo,
        solar_constant,
        delta_t,
    ];
    let evaluate = |x: &[f64; 15]| panel_values((year, month, day, steps), x);
    let x = inputs.map(|m| m.value());
    let plain = evaluate(&x)?;
    let (spread, warning) = std_devs(
        |x| evaluate(x).ok(),
        &[
            "utc_offset_hours",
            "latitude",
            "longitude",
            "elevation",
            "pressure",
            "temperature",
            "atmospheric_refraction",
            "tilt",
            "azimuth",
            "area_m2",
            "efficiency",
            "linke_turbidity",
            "albedo",
            "solar_constant",
            "delta_t",
        ],
        &x,
        &inputs.map(|m| m.std_dev()),
    )?;
    Ok(results(plain, spread, warning))
}

fn panel_values(date: (i32, u32, u32, u32), x: &[f64; 15]) -> Result<[f64; 7], crate::Error> {
    let (year, month, day, steps) = date;
    let [
        utc_offset_hours,
        latitude,
        longitude,
        elevation,
        pressure,
        temperature,
        atmospheric_refraction,
        tilt,
        azimuth,
        area_m2,
        efficiency,
        linke_turbidity,
        albedo,
        solar_constant,
        delta_t,
    ] = x;
    {
        crate::whole_task::panel_energy_day(
            year,
            month,
            day,
            *utc_offset_hours,
            &crate::Site {
                latitude: *latitude,
                longitude: *longitude,
                elevation: *elevation,
                pressure: *pressure,
                temperature: *temperature,
                atmospheric_refraction: *atmospheric_refraction,
            },
            &crate::whole_task::Panel {
                tilt: *tilt,
                azimuth: *azimuth,
                area_m2: *area_m2,
                efficiency: *efficiency,
            },
            &crate::whole_task::ClearSky {
                linke_turbidity: *linke_turbidity,
                albedo: *albedo,
                solar_constant: *solar_constant,
                delta_t: *delta_t,
            },
            steps,
        )
        .map(|r| {
            [
                r.beam,
                r.sky_diffuse,
                r.ground_reflected,
                r.plane_energy,
                r.horizontal_energy,
                r.peak_irradiance,
                r.output_kwh,
            ]
        })
    }
}
