//! The public functions of `pyrmathsolar._native_pyo3`, grouped by source module.
//!
//! Each function has the name, the parameter names and the order of the function of the ctypes
//! layer (`python/pyrmathsolar/_functions.py`), and it raises the same exception class with the same
//! status (kind and argument position). The pure math runs with the GIL released. Slice inputs
//! are read through the buffer protocol, else as a sequence of numbers.

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyModule};
use ricemath_solar as solar;
use solar::position::SunTimes;
use solar::transposition::PerezComponents;
use solar::{Components, Error, Geocentric, Site, Topocentric};

use crate::{error_at, make};

/// The fields of a site, in C order.
const SITE_FIELDS: [&str; 6] = [
    "latitude",
    "longitude",
    "elevation",
    "pressure",
    "temperature",
    "atmospheric_refraction",
];

/// The fields of a geocentric result, in C order.
const GEOCENTRIC_FIELDS: [&str; 11] = [
    "heliocentric_longitude",
    "heliocentric_latitude",
    "radius_vector",
    "nutation_longitude",
    "nutation_obliquity",
    "true_obliquity",
    "apparent_longitude",
    "apparent_sidereal_time",
    "right_ascension",
    "declination",
    "equation_of_time",
];

/// Read the attribute values of `fields` from a Python object.
fn read_fields<const N: usize>(obj: &Bound<'_, PyAny>, fields: [&str; N]) -> PyResult<[f64; N]> {
    let mut out = [0.0; N];
    for (slot, name) in out.iter_mut().zip(fields) {
        *slot = obj.getattr(name)?.extract()?;
    }
    Ok(out)
}

/// A core site from a Python object with the site fields.
fn site_of(obj: &Bound<'_, PyAny>) -> PyResult<Site> {
    let [
        latitude,
        longitude,
        elevation,
        pressure,
        temperature,
        atmospheric_refraction,
    ] = read_fields(obj, SITE_FIELDS)?;
    Ok(Site {
        latitude,
        longitude,
        elevation,
        pressure,
        temperature,
        atmospheric_refraction,
    })
}

/// A core geocentric result from a Python object with the geocentric fields.
fn geocentric_of(obj: &Bound<'_, PyAny>) -> PyResult<Geocentric> {
    let [
        heliocentric_longitude,
        heliocentric_latitude,
        radius_vector,
        nutation_longitude,
        nutation_obliquity,
        true_obliquity,
        apparent_longitude,
        apparent_sidereal_time,
        right_ascension,
        declination,
        equation_of_time,
    ] = read_fields(obj, GEOCENTRIC_FIELDS)?;
    Ok(Geocentric {
        heliocentric_longitude,
        heliocentric_latitude,
        radius_vector,
        nutation_longitude,
        nutation_obliquity,
        true_obliquity,
        apparent_longitude,
        apparent_sidereal_time,
        right_ascension,
        declination,
        equation_of_time,
    })
}

/// The values of a slice input of f64: a buffer of format `d`, else a sequence of numbers.
fn vec_f64(py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    match PyBuffer::<f64>::get(obj) {
        Ok(buffer) => buffer.to_vec(py),
        Err(_) => obj.extract(),
    }
}

/// The values of a slice input of f32: a buffer of format `f`, else a sequence of numbers.
fn vec_f32(py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<Vec<f32>> {
    match PyBuffer::<f32>::get(obj) {
        Ok(buffer) => buffer.to_vec(py),
        Err(_) => obj.extract(),
    }
}

/// The Python exception of a core error, with the argument position of the C library.
fn fail(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let position = match e {
        Error::InvalidInput { name, .. } => inputs.iter().position(|input| {
            input == name
                || (*input == "site" && SITE_FIELDS.contains(name))
                || (*input == "geocentric" && GEOCENTRIC_FIELDS.contains(name))
        }),
        _ => None,
    };
    error_at(py, e, position)
}

/// A float result.
fn float_out<T: Into<f64>>(py: Python<'_>, v: T) -> PyResult<Py<PyAny>> {
    Ok(PyFloat::new(py, v.into()).into_any().unbind())
}

/// A `Components` result.
fn components_out<T: Into<f64>>(py: Python<'_>, v: Components<T>) -> PyResult<Py<PyAny>> {
    make(
        py,
        "Components",
        &[v.ghi.into(), v.dni.into(), v.dhi.into()],
    )
}

/// A `DesotoParameters` result.
fn desoto_out<T: Into<f64>>(
    py: Python<'_>,
    v: solar::single_diode::DesotoParameters<T>,
) -> PyResult<Py<PyAny>> {
    make(
        py,
        "DesotoParameters",
        &[
            v.il.into(),
            v.i0.into(),
            v.a.into(),
            v.rs.into(),
            v.rsh.into(),
        ],
    )
}

/// A `MaxPowerPoint` result.
fn mpp_out<T: Into<f64>>(
    py: Python<'_>,
    v: solar::single_diode::MaxPowerPoint<T>,
) -> PyResult<Py<PyAny>> {
    make(
        py,
        "MaxPowerPoint",
        &[
            v.v_mp.into(),
            v.i_mp.into(),
            v.p_mp.into(),
            v.i_sc.into(),
            v.v_oc.into(),
            v.fill_factor.into(),
        ],
    )
}

/// A `PerezComponents` result.
fn perez_out<T: Into<f64>>(py: Python<'_>, v: PerezComponents<T>) -> PyResult<Py<PyAny>> {
    make(
        py,
        "PerezComponents",
        &[v.isotropic.into(), v.circumsolar.into(), v.horizon.into()],
    )
}

/// A `TrackerSurface` result.
fn surface_out<T: Into<f64>>(py: Python<'_>, v: (T, T)) -> PyResult<Py<PyAny>> {
    make(py, "TrackerSurface", &[v.0.into(), v.1.into()])
}

/// An `AnalyticPosition` result.
fn analytic_out<T: Into<f64>>(py: Python<'_>, v: (T, T)) -> PyResult<Py<PyAny>> {
    make(py, "AnalyticPosition", &[v.0.into(), v.1.into()])
}

/// A `SunTimes` result.
fn sun_times_out(py: Python<'_>, v: SunTimes) -> PyResult<Py<PyAny>> {
    make(py, "SunTimes", &[v.transit, v.sunrise, v.sunset])
}

/// A `Geocentric` result.
fn geocentric_out(py: Python<'_>, v: Geocentric) -> PyResult<Py<PyAny>> {
    let values = [
        v.heliocentric_longitude,
        v.heliocentric_latitude,
        v.radius_vector,
        v.nutation_longitude,
        v.nutation_obliquity,
        v.true_obliquity,
        v.apparent_longitude,
        v.apparent_sidereal_time,
        v.right_ascension,
        v.declination,
        v.equation_of_time,
    ];
    make(py, "Geocentric", &values)
}

/// A `Topocentric` result.
fn topocentric_out(py: Python<'_>, v: Topocentric) -> PyResult<Py<PyAny>> {
    let values = [
        v.hour_angle,
        v.right_ascension,
        v.declination,
        v.elevation_uncorrected,
        v.elevation,
        v.zenith,
        v.azimuth,
    ];
    make(py, "Topocentric", &values)
}

/// One function with float arguments of type `$t`: the call runs with the GIL released.
macro_rules! one {
    ($name:ident, $t:ty, $core:path, $out:ident, $($arg:ident),+) => {
        #[doc = concat!("The Python form of `", stringify!($core), "`.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        pub(crate) fn $name(py: Python<'_>, $($arg: $t),+) -> PyResult<Py<PyAny>> {
            match py.detach(|| $core($($arg),+)) {
                Ok(v) => $out(py, v),
                Err(e) => Err(fail(py, &e, &[$(stringify!($arg)),+])),
            }
        }
    };
}

/// The f64 and f32 forms of one function.
macro_rules! both {
    ($f64:ident, $f32:ident, $core:path, $out:ident, $($arg:ident),+) => {
        one!($f64, f64, $core, $out, $($arg),+);
        one!($f32, f32, $core, $out, $($arg),+);
    };
}

// geometry
#[rustfmt::skip]
both!(cos_angle_of_incidence, cos_angle_of_incidence_f32, solar::geometry::cos_angle_of_incidence, float_out, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth);
#[rustfmt::skip]
both!(relative_air_mass, relative_air_mass_f32, solar::geometry::relative_air_mass, float_out, zenith);
#[rustfmt::skip]
both!(absolute_air_mass, absolute_air_mass_f32, solar::geometry::absolute_air_mass, float_out, relative_air_mass, pressure);
#[rustfmt::skip]
both!(extraterrestrial_irradiance, extraterrestrial_irradiance_f32, solar::geometry::extraterrestrial_irradiance, float_out, day_of_year, solar_constant);
#[rustfmt::skip]
both!(tracker_ideal_rotation, tracker_ideal_rotation_f32, solar::geometry::tracker_ideal_rotation, float_out, solar_zenith, solar_azimuth, axis_tilt, axis_azimuth);
#[rustfmt::skip]
both!(profile_angle, profile_angle_f32, solar::geometry::profile_angle, float_out, solar_zenith, solar_azimuth, surface_azimuth);
#[rustfmt::skip]
both!(masking_angle, masking_angle_f32, solar::geometry::masking_angle, float_out, surface_tilt, gcr, slant_height);
#[rustfmt::skip]
both!(row_shaded_fraction, row_shaded_fraction_f32, solar::geometry::row_shaded_fraction, float_out, profile_angle, surface_tilt, gcr);
#[rustfmt::skip]
both!(masked_sky_view_factor, masked_sky_view_factor_f32, solar::geometry::masked_sky_view_factor, float_out, surface_tilt, masking_angle);
#[rustfmt::skip]
both!(tracker_surface, tracker_surface_f32, solar::geometry::tracker_surface, surface_out, rotation, axis_tilt, axis_azimuth);

/// The tracker rotation in both forms; `backtrack` is an int as in the C library.
macro_rules! tracker_rotation {
    ($name:ident, $t:ty) => {
        /// The Python form of `solar::geometry::tracker_rotation`.
        #[pyfunction]
        #[pyo3(signature = (solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack))]
        fn $name(
            py: Python<'_>,
            solar_zenith: $t,
            solar_azimuth: $t,
            axis_tilt: $t,
            axis_azimuth: $t,
            max_angle: $t,
            gcr: $t,
            backtrack: i32,
        ) -> PyResult<Py<PyAny>> {
            let call = || {
                solar::geometry::tracker_rotation(
                    solar_zenith,
                    solar_azimuth,
                    axis_tilt,
                    axis_azimuth,
                    max_angle,
                    gcr,
                    backtrack != 0,
                )
            };
            match py.detach(call) {
                Ok(v) => float_out(py, v),
                Err(e) => Err(fail(
                    py,
                    &e,
                    &["solar_zenith", "solar_azimuth", "axis_tilt", "axis_azimuth", "max_angle", "gcr", "backtrack"],
                )),
            }
        }
    };
}
tracker_rotation!(tracker_rotation, f64);
tracker_rotation!(tracker_rotation_f32, f32);

// clearsky
#[rustfmt::skip]
both!(haurwitz_ghi, haurwitz_ghi_f32, solar::clearsky::haurwitz_ghi, float_out, zenith);
#[rustfmt::skip]
both!(ineichen_perez, ineichen_perez_f32, solar::clearsky::ineichen_perez, components_out, zenith, air_mass, linke_turbidity, altitude, dni_extra);

// decomposition
#[rustfmt::skip]
both!(clearness_index, clearness_index_f32, solar::decomposition::clearness_index, float_out, ghi, zenith, dni_extra);
#[rustfmt::skip]
both!(erbs_diffuse_fraction, erbs_diffuse_fraction_f32, solar::decomposition::erbs_diffuse_fraction, float_out, clearness_index);
#[rustfmt::skip]
both!(airmass_kasten1966, airmass_kasten1966_f32, solar::decomposition::airmass_kasten1966, float_out, zenith);
#[rustfmt::skip]
both!(disc_kn, disc_kn_f32, solar::decomposition::disc_kn, float_out, kt, airmass);
#[rustfmt::skip]
both!(disc, disc_f32, solar::decomposition::disc, float_out, ghi, zenith, i0_normal, airmass_absolute);
#[rustfmt::skip]
both!(erbs, erbs_f32, solar::decomposition::erbs, components_out, ghi, zenith, dni_extra);
#[rustfmt::skip]
both!(boland_diffuse_fraction, boland_diffuse_fraction_f32, solar::decomposition::boland_diffuse_fraction, float_out, clearness_index, a, b);
#[rustfmt::skip]
both!(boland, boland_f32, solar::decomposition::boland, components_out, ghi, zenith, dni_extra, a, b);
#[rustfmt::skip]
both!(orgill_hollands_diffuse_fraction, orgill_hollands_diffuse_fraction_f32, solar::decomposition::orgill_hollands_diffuse_fraction, float_out, clearness_index);
#[rustfmt::skip]
both!(orgill_hollands, orgill_hollands_f32, solar::decomposition::orgill_hollands, components_out, ghi, zenith, dni_extra);
#[rustfmt::skip]
both!(closure_dni, closure_dni_f32, solar::decomposition::closure_dni, float_out, ghi, dhi, zenith);
#[rustfmt::skip]
both!(closure_ghi, closure_ghi_f32, solar::decomposition::closure_ghi, float_out, dni, dhi, zenith);
#[rustfmt::skip]
both!(closure_dhi, closure_dhi_f32, solar::decomposition::closure_dhi, float_out, ghi, dni, zenith);
#[rustfmt::skip]
both!(clearsky_index, clearsky_index_f32, solar::decomposition::clearsky_index, float_out, ghi, clearsky_ghi, max_index);

// transposition
#[rustfmt::skip]
both!(isotropic_sky_diffuse, isotropic_sky_diffuse_f32, solar::transposition::isotropic_sky_diffuse, float_out, surface_tilt, dhi);
#[rustfmt::skip]
both!(ground_diffuse, ground_diffuse_f32, solar::transposition::ground_diffuse, float_out, surface_tilt, ghi, albedo);
#[rustfmt::skip]
both!(beam_component, beam_component_f32, solar::transposition::beam_component, float_out, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni);
#[rustfmt::skip]
both!(hay_davies_sky_diffuse, hay_davies_sky_diffuse_f32, solar::transposition::hay_davies_sky_diffuse, float_out, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra);
#[rustfmt::skip]
both!(perez_sky_diffuse, perez_sky_diffuse_f32, solar::transposition::perez_sky_diffuse, float_out, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute);
#[rustfmt::skip]
both!(perez_components, perez_components_f32, solar::transposition::perez_components, perez_out, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute);
#[rustfmt::skip]
both!(reindl_sky_diffuse, reindl_sky_diffuse_f32, solar::transposition::reindl_sky_diffuse, float_out, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra);
#[rustfmt::skip]
both!(klucher_sky_diffuse, klucher_sky_diffuse_f32, solar::transposition::klucher_sky_diffuse, float_out, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi);
#[rustfmt::skip]
both!(king_sky_diffuse, king_sky_diffuse_f32, solar::transposition::king_sky_diffuse, float_out, surface_tilt, solar_zenith, ghi, dhi);

// iam
#[rustfmt::skip]
both!(ashrae_iam, ashrae_iam_f32, solar::iam::ashrae_iam, float_out, aoi, b0);
#[rustfmt::skip]
both!(martin_ruiz_iam, martin_ruiz_iam_f32, solar::iam::martin_ruiz_iam, float_out, aoi, a_r);
#[rustfmt::skip]
both!(physical_iam, physical_iam_f32, solar::iam::physical_iam, float_out, aoi, n, extinction, thickness);
#[rustfmt::skip]
both!(schlick_iam, schlick_iam_f32, solar::iam::schlick_iam, float_out, aoi);

/// The SAPM incidence modifier in both forms; `b` holds exactly six coefficients.
macro_rules! sapm_iam {
    ($name:ident, $t:ty, $read:ident) => {
        /// The Python form of `solar::iam::sapm_iam`.
        #[pyfunction]
        #[pyo3(signature = (aoi, b))]
        fn $name(py: Python<'_>, aoi: $t, b: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
            let Ok(b) = <[$t; 6]>::try_from(if b.len()? == 6 {
                $read(py, b)?
            } else {
                Vec::new()
            }) else {
                return Err(PyValueError::new_err(
                    "b must contain exactly six coefficients",
                ));
            };
            match py.detach(|| solar::iam::sapm_iam(aoi, &b)) {
                Ok(v) => float_out(py, v),
                Err(e) => Err(fail(py, &e, &["aoi", "b"])),
            }
        }
    };
}
sapm_iam!(sapm_iam, f64, vec_f64);
sapm_iam!(sapm_iam_f32, f32, vec_f32);

/// The table incidence modifier in both forms.
macro_rules! table_iam {
    ($name:ident, $t:ty, $read:ident) => {
        /// The Python form of `solar::iam::table_iam`.
        #[pyfunction]
        #[pyo3(signature = (aoi, angles, values))]
        fn $name(
            py: Python<'_>,
            aoi: $t,
            angles: &Bound<'_, PyAny>,
            values: &Bound<'_, PyAny>,
        ) -> PyResult<Py<PyAny>> {
            let angles = $read(py, angles)?;
            let values = $read(py, values)?;
            match py.detach(|| solar::iam::table_iam(aoi, &angles, &values)) {
                Ok(v) => float_out(py, v),
                Err(e) => Err(fail(
                    py,
                    &e,
                    &["aoi", "angles", "angles_len", "values", "values_len"],
                )),
            }
        }
    };
}
table_iam!(table_iam, f64, vec_f64);
table_iam!(table_iam_f32, f32, vec_f32);

// cell_temperature
#[rustfmt::skip]
both!(sandia_module_temperature, sandia_module_temperature_f32, solar::cell_temperature::sandia_module_temperature, float_out, poa_global, temp_air, wind_speed, a, b);
#[rustfmt::skip]
both!(sandia_cell_temperature, sandia_cell_temperature_f32, solar::cell_temperature::sandia_cell_temperature, float_out, poa_global, temp_air, wind_speed, a, b, delta_t);
#[rustfmt::skip]
both!(desoto_parameters, desoto_parameters_f32, solar::single_diode::desoto_parameters, desoto_out, s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt);
#[rustfmt::skip]
both!(current_at_voltage, current_at_voltage_f32, solar::single_diode::current_at_voltage, float_out, v, il, i0, a, rs, rsh);
#[rustfmt::skip]
both!(voltage_at_current, voltage_at_current_f32, solar::single_diode::voltage_at_current, float_out, i, il, i0, a, rs, rsh);
#[rustfmt::skip]
both!(open_circuit_voltage, open_circuit_voltage_f32, solar::single_diode::open_circuit_voltage, float_out, il, i0, a, rs, rsh);
#[rustfmt::skip]
both!(short_circuit_current, short_circuit_current_f32, solar::single_diode::short_circuit_current, float_out, il, i0, a, rs, rsh);
#[rustfmt::skip]
both!(max_power_point, max_power_point_f32, solar::single_diode::max_power_point, mpp_out, il, i0, a, rs, rsh);
#[rustfmt::skip]
both!(faiman_temperature, faiman_temperature_f32, solar::cell_temperature::faiman_temperature, float_out, poa_global, temp_air, wind_speed, u0, u1);
#[rustfmt::skip]
both!(pvsyst_temperature, pvsyst_temperature_f32, solar::cell_temperature::pvsyst_temperature, float_out, poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption);
#[rustfmt::skip]
both!(ross_temperature, ross_temperature_f32, solar::cell_temperature::ross_temperature, float_out, poa_global, temp_air, noct);
#[rustfmt::skip]
both!(noct_simple_temperature, noct_simple_temperature_f32, solar::cell_temperature::noct_simple_temperature, float_out, poa_global, temp_air, noct, module_efficiency, transmittance_absorptance);
#[rustfmt::skip]
both!(generic_linear_temperature, generic_linear_temperature_f32, solar::cell_temperature::generic_linear_temperature, float_out, poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance);

// position
#[rustfmt::skip]
both!(hour_angle, hour_angle_f32, solar::position::hour_angle, float_out, hours_ut, longitude, equation_of_time);
#[rustfmt::skip]
both!(sunset_hour_angle, sunset_hour_angle_f32, solar::position::sunset_hour_angle, float_out, latitude, declination);
#[rustfmt::skip]
both!(daily_extraterrestrial_horizontal, daily_extraterrestrial_horizontal_f32, solar::position::daily_extraterrestrial_horizontal, float_out, latitude, declination, dni_extra);
#[rustfmt::skip]
both!(analytic_sun_position, analytic_sun_position_f32, solar::position::analytic_sun_position, analytic_out, latitude, declination, hour_angle);

/// The Python form of `solar::position::sun_rise_transit_set`.
#[pyfunction]
#[pyo3(signature = (jd_0h_ut, delta_t, site))]
fn sun_rise_transit_set(
    py: Python<'_>,
    jd_0h_ut: f64,
    delta_t: f64,
    site: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let site = site_of(site)?;
    match py.detach(|| solar::position::sun_rise_transit_set(jd_0h_ut, delta_t, &site)) {
        Ok(v) => sun_times_out(py, v),
        Err(e) => Err(fail(py, &e, &["jd_0h_ut", "delta_t", "site"])),
    }
}

/// The Python form of `solar::solar_position`.
#[pyfunction]
#[pyo3(signature = (jd, delta_t, site))]
fn solar_position(
    py: Python<'_>,
    jd: f64,
    delta_t: f64,
    site: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let site = site_of(site)?;
    match py.detach(|| solar::solar_position(jd, delta_t, &site)) {
        Ok(v) => topocentric_out(py, v),
        Err(e) => Err(fail(py, &e, &["jd", "delta_t", "site"])),
    }
}

// spa_geocentric and spa_topocentric
one!(
    spa_geocentric,
    f64,
    solar::spa_geocentric,
    geocentric_out,
    jd,
    delta_t
);

/// The Python form of `solar::spa_topocentric`.
#[pyfunction]
#[pyo3(signature = (geocentric, site))]
fn spa_topocentric(
    py: Python<'_>,
    geocentric: &Bound<'_, PyAny>,
    site: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let geocentric = geocentric_of(geocentric)?;
    let site = site_of(site)?;
    match py.detach(|| solar::spa_topocentric(&geocentric, &site)) {
        Ok(v) => topocentric_out(py, v),
        Err(e) => Err(fail(py, &e, &["geocentric", "site"])),
    }
}

// time
#[rustfmt::skip]
both!(delta_t, delta_t_f32, solar::delta_t::delta_t, float_out, year);
one!(
    unix_to_julian_day,
    f64,
    solar::unix_to_julian_day,
    float_out,
    seconds
);

/// The Python form of `solar::julian_day`.
#[pyfunction]
#[pyo3(signature = (year, month, day))]
fn julian_day(py: Python<'_>, year: i32, month: u32, day: f64) -> PyResult<Py<PyAny>> {
    match py.detach(|| solar::julian_day(year, month, day)) {
        Ok(v) => float_out(py, v),
        Err(e) => Err(fail(py, &e, &["year", "month", "day"])),
    }
}

/// Add the functions of a list of names to the module.
macro_rules! add {
    ($m:ident; $($path:path),+ $(,)?) => {
        $($m.add_function(wrap_pyfunction!($path, $m)?)?;)+
    };
}

/// Add every public function to the module.
#[rustfmt::skip]
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(m;
        delta_t, delta_t_f32,
        cos_angle_of_incidence, cos_angle_of_incidence_f32, relative_air_mass, relative_air_mass_f32,
        absolute_air_mass, absolute_air_mass_f32, extraterrestrial_irradiance, extraterrestrial_irradiance_f32,
        tracker_ideal_rotation, tracker_ideal_rotation_f32, profile_angle, profile_angle_f32,
        masking_angle, masking_angle_f32, row_shaded_fraction, row_shaded_fraction_f32,
        masked_sky_view_factor, masked_sky_view_factor_f32, tracker_surface, tracker_surface_f32,
        tracker_rotation, tracker_rotation_f32,
        haurwitz_ghi, haurwitz_ghi_f32, ineichen_perez, ineichen_perez_f32,
        clearness_index, clearness_index_f32, erbs_diffuse_fraction, erbs_diffuse_fraction_f32,
        airmass_kasten1966, airmass_kasten1966_f32, disc_kn, disc_kn_f32, disc, disc_f32,
        erbs, erbs_f32, boland_diffuse_fraction, boland_diffuse_fraction_f32, boland, boland_f32,
        orgill_hollands_diffuse_fraction, orgill_hollands_diffuse_fraction_f32, orgill_hollands, orgill_hollands_f32,
        closure_dni, closure_dni_f32, closure_ghi, closure_ghi_f32, closure_dhi, closure_dhi_f32,
        clearsky_index, clearsky_index_f32,
        isotropic_sky_diffuse, isotropic_sky_diffuse_f32, ground_diffuse, ground_diffuse_f32,
        beam_component, beam_component_f32, hay_davies_sky_diffuse, hay_davies_sky_diffuse_f32,
        perez_sky_diffuse, perez_sky_diffuse_f32, perez_components, perez_components_f32,
        reindl_sky_diffuse, reindl_sky_diffuse_f32, klucher_sky_diffuse, klucher_sky_diffuse_f32,
        king_sky_diffuse, king_sky_diffuse_f32,
        ashrae_iam, ashrae_iam_f32, martin_ruiz_iam, martin_ruiz_iam_f32, physical_iam, physical_iam_f32,
        schlick_iam, schlick_iam_f32, sapm_iam, sapm_iam_f32, table_iam, table_iam_f32,
        sandia_module_temperature, sandia_module_temperature_f32, sandia_cell_temperature, sandia_cell_temperature_f32,
        faiman_temperature, faiman_temperature_f32, pvsyst_temperature, pvsyst_temperature_f32,
        ross_temperature, ross_temperature_f32, noct_simple_temperature, noct_simple_temperature_f32,
        generic_linear_temperature, generic_linear_temperature_f32,
        hour_angle, hour_angle_f32, sunset_hour_angle, sunset_hour_angle_f32,
        daily_extraterrestrial_horizontal, daily_extraterrestrial_horizontal_f32,
        analytic_sun_position, analytic_sun_position_f32, sun_rise_transit_set, solar_position,
        spa_geocentric, spa_topocentric, unix_to_julian_day, julian_day,
        desoto_parameters, desoto_parameters_f32, current_at_voltage, current_at_voltage_f32,
        voltage_at_current, voltage_at_current_f32, open_circuit_voltage, open_circuit_voltage_f32,
        short_circuit_current, short_circuit_current_f32, max_power_point, max_power_point_f32,
    );
    Ok(())
}
