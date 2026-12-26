//! `WebAssembly` module of `ricemath-solar` with a plain C ABI and no import.
//!
//! One numbered call export takes `f64` values and one takes `f32` values. The host writes the
//! argument list, calls, then reads the result list or the detail record. See `docs/wasm.md`.
pub mod propagate;
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_solar::bulk::{
    BulkStatistics, Groups, Histogram, LimitCount, RunningSummary, call_batch_stats,
};
use ricemath_solar::{
    self as solar, Components, Error, Float, Geocentric, Site, Topocentric,
    position::SunTimes,
    whole_task::{ClearSky, Panel},
};
use ricemath_solar_capi::{
    RmSolarErrorDetail, fault_of, rm_solar_error_kind_name, rm_solar_version,
};

/// The status of a call that the module refuses before it calls the core.
pub const RM_SOLAR_WASM_BAD_CALL: i32 = 100;
/// The most values that one argument list or result list holds.
pub const MAX_VALUES: usize = 16_777_216;
const BAD_COUNT: &str = "wrong argument count";

/// The names of the functions; the index is the function number. Numbers 0 to 24 are the C
/// exports in the order of `capi/src/lib.rs`; the rest are the core functions without a C export,
/// and the last, `panel_energy_day`, is the C export `rm_solar_panel_energy_day` (added at the end
/// so that the numbers of the other functions stay the same).
pub const FUNCTION_NAMES: [&CStr; 64] = [
    c"julian_day",
    c"unix_to_julian_day",
    c"spa_geocentric",
    c"spa_topocentric",
    c"solar_position",
    c"cos_angle_of_incidence",
    c"relative_air_mass",
    c"absolute_air_mass",
    c"extraterrestrial_irradiance",
    c"haurwitz_ghi",
    c"ineichen_perez",
    c"clearness_index",
    c"erbs_diffuse_fraction",
    c"erbs",
    c"isotropic_sky_diffuse",
    c"ground_diffuse",
    c"beam_component",
    c"hay_davies_sky_diffuse",
    c"ashrae_iam",
    c"martin_ruiz_iam",
    c"physical_iam",
    c"sandia_module_temperature",
    c"sandia_cell_temperature",
    c"faiman_temperature",
    c"pvsyst_temperature",
    c"ross_temperature",
    c"noct_simple_temperature",
    c"generic_linear_temperature",
    c"boland_diffuse_fraction",
    c"boland",
    c"orgill_hollands_diffuse_fraction",
    c"orgill_hollands",
    c"closure_dni",
    c"closure_ghi",
    c"closure_dhi",
    c"clearsky_index",
    c"tracker_ideal_rotation",
    c"tracker_rotation",
    c"tracker_surface",
    c"profile_angle",
    c"masking_angle",
    c"row_shaded_fraction",
    c"masked_sky_view_factor",
    c"schlick_iam",
    c"sapm_iam",
    c"table_iam",
    c"sun_rise_transit_set",
    c"hour_angle",
    c"analytic_sun_position",
    c"sunset_hour_angle",
    c"daily_extraterrestrial_horizontal",
    c"reindl_sky_diffuse",
    c"klucher_sky_diffuse",
    c"king_sky_diffuse",
    c"delta_t",
    c"perez_sky_diffuse",
    c"perez_components",
    c"desoto_parameters",
    c"current_at_voltage",
    c"voltage_at_current",
    c"open_circuit_voltage",
    c"short_circuit_current",
    c"max_power_point",
    c"panel_energy_day",
];

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The module refused the call: wrong count, unknown number or too many values.
    BadCall(&'static str),
    /// The core gave an error.
    Core(ricemath_solar_capi::Fault),
}

impl Fault {
    /// The status: 100 for a refused call, else the C code of the core error.
    #[must_use]
    pub fn status(&self) -> i32 {
        match self {
            Fault::BadCall(_) => RM_SOLAR_WASM_BAD_CALL,
            Fault::Core(f) => f.detail().code,
        }
    }
}

fn bad() -> Fault {
    Fault::BadCall(BAD_COUNT)
}
fn core_fault(e: &Error, names: &[&str]) -> Fault {
    Fault::Core(fault_of(e, names))
}
fn put<T: Float>(r: Result<T, Error>, names: &[&str], out: &mut Vec<f64>) -> Result<(), Fault> {
    r.map(|v| out.push(v.to_f64()))
        .map_err(|e| core_fault(&e, names))
}
fn put_c<T: Float>(
    r: Result<Components<T>, Error>,
    names: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    r.map(|c| out.extend([c.ghi.to_f64(), c.dni.to_f64(), c.dhi.to_f64()]))
        .map_err(|e| core_fault(&e, names))
}
fn put_perez<T: Float>(
    r: Result<solar::transposition::PerezComponents<T>, Error>,
    names: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    r.map(|p| {
        out.extend([
            p.isotropic.to_f64(),
            p.circumsolar.to_f64(),
            p.horizon.to_f64(),
        ]);
    })
    .map_err(|e| core_fault(&e, names))
}
fn put_desoto<T: Float>(
    r: Result<solar::single_diode::DesotoParameters<T>, Error>,
    names: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    r.map(|p| {
        out.extend([
            p.il.to_f64(),
            p.i0.to_f64(),
            p.a.to_f64(),
            p.rs.to_f64(),
            p.rsh.to_f64(),
        ]);
    })
    .map_err(|e| core_fault(&e, names))
}
fn put_mpp<T: Float>(
    r: Result<solar::single_diode::MaxPowerPoint<T>, Error>,
    names: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    r.map(|m| {
        out.extend([
            m.v_mp.to_f64(),
            m.i_mp.to_f64(),
            m.p_mp.to_f64(),
            m.i_sc.to_f64(),
            m.v_oc.to_f64(),
            m.fill_factor.to_f64(),
        ]);
    })
    .map_err(|e| core_fault(&e, names))
}
fn put_p<T: Float>(
    r: Result<(T, T), Error>,
    names: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    r.map(|(a, b)| out.extend([a.to_f64(), b.to_f64()]))
        .map_err(|e| core_fault(&e, names))
}

// Check the count, round each argument to `T`, call the core, push the result.
macro_rules! run {
    ($put:ident, $args:expr, $out:expr, $core:path, $($name:ident),+) => {{
        let names = [$(stringify!($name)),+];
        if $args.len() != names.len() {
            return Err(bad());
        }
        let mut it = $args.iter().copied().map(T::from_f64);
        $(let Some($name) = it.next() else { return Err(bad()) };)+
        $put($core($($name),+), &names, $out)
    }};
}

fn single_diode<T: Float>(f: u32, a: &[f64], o: &mut Vec<f64>) -> Result<(), Fault> {
    use solar::single_diode as m;
    match f {
        57 => run!(
            put_desoto,
            a,
            o,
            m::desoto_parameters,
            s,
            t_cell,
            alpha_sc,
            a_ref,
            il_ref,
            i0_ref,
            rsh_ref,
            rs,
            eg_ref,
            deg_dt
        ),
        58 => run!(put, a, o, m::current_at_voltage, v, il, i0, a, rs, rsh),
        59 => run!(put, a, o, m::voltage_at_current, i, il, i0, a, rs, rsh),
        60 => run!(put, a, o, m::open_circuit_voltage, il, i0, a, rs, rsh),
        61 => run!(put, a, o, m::short_circuit_current, il, i0, a, rs, rsh),
        _ => run!(put_mpp, a, o, m::max_power_point, il, i0, a, rs, rsh),
    }
}

fn cell_temperature<T: Float>(f: u32, a: &[f64], o: &mut Vec<f64>) -> Result<(), Fault> {
    use solar::cell_temperature as m;
    match f {
        21 => run!(
            put,
            a,
            o,
            m::sandia_module_temperature,
            poa_global,
            temp_air,
            wind_speed,
            a,
            b
        ),
        22 => run!(
            put,
            a,
            o,
            m::sandia_cell_temperature,
            poa_global,
            temp_air,
            wind_speed,
            a,
            b,
            delta_t
        ),
        23 => run!(
            put,
            a,
            o,
            m::faiman_temperature,
            poa_global,
            temp_air,
            wind_speed,
            u0,
            u1
        ),
        24 => run!(
            put,
            a,
            o,
            m::pvsyst_temperature,
            poa_global,
            temp_air,
            wind_speed,
            u_c,
            u_v,
            module_efficiency,
            alpha_absorption
        ),
        25 => run!(put, a, o, m::ross_temperature, poa_global, temp_air, noct),
        26 => run!(
            put,
            a,
            o,
            m::noct_simple_temperature,
            poa_global,
            temp_air,
            noct,
            module_efficiency,
            transmittance_absorptance
        ),
        _ => run!(
            put,
            a,
            o,
            m::generic_linear_temperature,
            poa_global,
            temp_air,
            wind_speed,
            u_const,
            du_wind,
            module_efficiency,
            absorptance
        ),
    }
}

fn clearsky<T: Float>(f: u32, a: &[f64], o: &mut Vec<f64>) -> Result<(), Fault> {
    use solar::clearsky as m;
    if f == 9 {
        run!(put, a, o, m::haurwitz_ghi, zenith)
    } else {
        run!(
            put_c,
            a,
            o,
            m::ineichen_perez,
            zenith,
            air_mass,
            linke_turbidity,
            altitude,
            dni_extra
        )
    }
}

fn decomposition<T: Float>(f: u32, a: &[f64], o: &mut Vec<f64>) -> Result<(), Fault> {
    use solar::decomposition as m;
    match f {
        11 => run!(put, a, o, m::clearness_index, ghi, zenith, dni_extra),
        12 => run!(put, a, o, m::erbs_diffuse_fraction, clearness_index),
        13 => run!(put_c, a, o, m::erbs, ghi, zenith, dni_extra),
        28 => run!(put, a, o, m::boland_diffuse_fraction, clearness_index, a, b),
        29 => run!(put_c, a, o, m::boland, ghi, zenith, dni_extra, a, b),
        30 => run!(
            put,
            a,
            o,
            m::orgill_hollands_diffuse_fraction,
            clearness_index
        ),
        31 => run!(put_c, a, o, m::orgill_hollands, ghi, zenith, dni_extra),
        32 => run!(put, a, o, m::closure_dni, ghi, dhi, zenith),
        33 => run!(put, a, o, m::closure_ghi, dni, dhi, zenith),
        34 => run!(put, a, o, m::closure_dhi, ghi, dni, zenith),
        _ => run!(put, a, o, m::clearsky_index, ghi, clearsky_ghi, max_index),
    }
}

fn geometry<T: Float>(f: u32, a: &[f64], o: &mut Vec<f64>) -> Result<(), Fault> {
    use solar::geometry as m;
    match f {
        5 => run!(
            put,
            a,
            o,
            m::cos_angle_of_incidence,
            surface_tilt,
            surface_azimuth,
            solar_zenith,
            solar_azimuth
        ),
        6 => run!(put, a, o, m::relative_air_mass, zenith),
        7 => run!(put, a, o, m::absolute_air_mass, relative_air_mass, pressure),
        8 => run!(
            put,
            a,
            o,
            m::extraterrestrial_irradiance,
            day_of_year,
            solar_constant
        ),
        36 => run!(
            put,
            a,
            o,
            m::tracker_ideal_rotation,
            solar_zenith,
            solar_azimuth,
            axis_tilt,
            axis_azimuth
        ),
        37 => tracker_rotation::<T>(a, o),
        38 => run!(
            put_p,
            a,
            o,
            m::tracker_surface,
            rotation,
            axis_tilt,
            axis_azimuth
        ),
        39 => run!(
            put,
            a,
            o,
            m::profile_angle,
            solar_zenith,
            solar_azimuth,
            surface_azimuth
        ),
        40 => run!(put, a, o, m::masking_angle, surface_tilt, gcr, slant_height),
        41 => run!(
            put,
            a,
            o,
            m::row_shaded_fraction,
            profile_angle,
            surface_tilt,
            gcr
        ),
        _ => run!(
            put,
            a,
            o,
            m::masked_sky_view_factor,
            surface_tilt,
            masking_angle
        ),
    }
}

// The last argument is the flag `backtrack`: any value but 0 is true.
fn tracker_rotation<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let names = [
        "solar_zenith",
        "solar_azimuth",
        "axis_tilt",
        "axis_azimuth",
        "max_angle",
        "gcr",
        "backtrack",
    ];
    let [
        zenith,
        azimuth,
        tilt,
        axis_azimuth,
        max_angle,
        gcr,
        backtrack,
    ] = *args
    else {
        return Err(bad());
    };
    let f = T::from_f64;
    let r = solar::geometry::tracker_rotation(
        f(zenith),
        f(azimuth),
        f(tilt),
        f(axis_azimuth),
        f(max_angle),
        f(gcr),
        backtrack != 0.0,
    );
    put(r, &names, out)
}

// Keep scalar dispatch tables in core parameter order.
macro_rules! scalar_calls {
    ($name:ident, $module:ident; $($id:literal => $fun:ident($($arg:ident),+);)+) => {
        fn $name<T: Float>(f: u32, a: &[f64], o: &mut Vec<f64>) -> Result<(), Fault> {
            use solar::$module as m;
            match f {
                $($id => run!(put, a, o, m::$fun, $($arg),+),)+
                _ => Err(bad()),
            }
        }
    };
}
scalar_calls!(iam_scalar, iam;
    18 => ashrae_iam(aoi, b0);
    19 => martin_ruiz_iam(aoi, a_r);
    20 => physical_iam(aoi, n, extinction, thickness);
    43 => schlick_iam(aoi);
);
scalar_calls!(transposition, transposition;
    14 => isotropic_sky_diffuse(surface_tilt, dhi);
    15 => ground_diffuse(surface_tilt, ghi, albedo);
    16 => beam_component(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni);
    17 => hay_davies_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra);
    51 => reindl_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra);
    52 => klucher_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi);
    53 => king_sky_diffuse(surface_tilt, solar_zenith, ghi, dhi);
);
scalar_calls!(position_scalar, position;
    47 => hour_angle(hours_ut, longitude, equation_of_time);
    49 => sunset_hour_angle(latitude, declination);
    50 => daily_extraterrestrial_horizontal(latitude, declination, dni_extra);
);

fn iam_array<T: Float>(f: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let Some((&aoi, rest)) = args.split_first() else {
        return Err(bad());
    };
    let aoi = T::from_f64(aoi);
    if f == 44 {
        let [b0, b1, b2, b3, b4, b5] = *rest else {
            return Err(bad());
        };
        put(
            solar::iam::sapm_iam(aoi, &[b0, b1, b2, b3, b4, b5].map(T::from_f64)),
            &["aoi", "b"],
            out,
        )
    } else {
        if rest.len() % 2 != 0 {
            return Err(bad());
        }
        // The remaining list is two equally sized arrays: angles, then values.
        let (angles, values) = rest.split_at(rest.len() / 2);
        let angles: Vec<T> = angles.iter().copied().map(T::from_f64).collect();
        let values: Vec<T> = values.iter().copied().map(T::from_f64).collect();
        put(
            solar::iam::table_iam(aoi, &angles, &values),
            &["aoi", "angles", "angles_len", "values", "values_len"],
            out,
        )
    }
}

trait Record: Sized {
    fn read(a: &[f64]) -> Result<Self, Fault>;
    fn write(self, out: &mut Vec<f64>);
}
macro_rules! record {
    ($name:ident; $($field:ident),+) => {
        impl Record for $name {
            fn read(a: &[f64]) -> Result<Self, Fault> {
                let [$($field),+] = *a else { return Err(bad()) };
                Ok(Self { $($field),+ })
            }
            fn write(self, out: &mut Vec<f64>) { out.extend([$(self.$field),+]); }
        }
    };
}
record!(Site; latitude, longitude, elevation, pressure, temperature, atmospheric_refraction);
record!(Geocentric; heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time);
record!(Topocentric; hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth);
record!(SunTimes; transit, sunrise, sunset);

fn put_record<R: Record>(
    r: Result<R, Error>,
    names: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    r.map(|v| v.write(out)).map_err(|e| core_fault(&e, names))
}

fn time_spa<T: Float>(f: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    // These core APIs are f64 only. Round inputs to T, then retain core output bits.
    let a: Vec<f64> = args.iter().map(|&x| T::from_f64(x).to_f64()).collect();
    match (f, a.as_slice()) {
        (0, [year, month, day]) => {
            let names = ["year", "month", "day"];
            let invalid = |name| {
                core_fault(
                    &Error::InvalidInput {
                        name,
                        reason: "must be an integer in range",
                    },
                    &names,
                )
            };
            let year: i32 = year.to_string().parse().map_err(|_| invalid("year"))?;
            let month: u32 = month.to_string().parse().map_err(|_| invalid("month"))?;
            put(solar::julian_day(year, month, *day), &names, out)
        }
        (1, [seconds]) => put(solar::unix_to_julian_day(*seconds), &["seconds"], out),
        (2, [jd, delta_t]) => put_record(
            solar::spa_geocentric(*jd, *delta_t),
            &["jd", "delta_t"],
            out,
        ),
        (3, a) if a.len() == 17 => {
            let (g, s) = a.split_at(11);
            put_record(
                solar::spa_topocentric(&Geocentric::read(g)?, &Site::read(s)?),
                &["geocentric", "site"],
                out,
            )
        }
        (4 | 46, [jd, delta_t, site @ ..]) if site.len() == 6 => {
            let site = Site::read(site)?;
            if f == 4 {
                put_record(
                    solar::solar_position(*jd, *delta_t, &site),
                    &["jd", "delta_t", "site"],
                    out,
                )
            } else {
                put_record(
                    solar::position::sun_rise_transit_set(*jd, *delta_t, &site),
                    &["jd_0h_ut", "delta_t", "site"],
                    out,
                )
            }
        }
        _ => Err(bad()),
    }
}

// A whole-task call: 19 values (year, month, day, utc_offset_hours, site 6, panel 4, sky 4, steps).
// The core is f64 only: inputs are rounded to T, then the core result bits are kept. The result
// has 9 values in field order; an absent `peak_hour` is NaN.
fn panel_energy_day<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let names = [
        "year",
        "month",
        "day",
        "utc_offset_hours",
        "site",
        "panel",
        "sky",
        "steps",
    ];
    let [
        year,
        month,
        day,
        offset,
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
        steps,
    ] = *args
    else {
        return Err(bad());
    };
    let q = |x: f64| T::from_f64(x).to_f64();
    let whole = |name: &'static str, v: f64| -> Result<i64, Fault> {
        let n = v.to_string().parse::<i64>().map_err(|_| {
            core_fault(
                &Error::InvalidInput {
                    name,
                    reason: "must be an integer in range",
                },
                &names,
            )
        })?;
        Ok(n)
    };
    let range = |name: &'static str, n: i64| -> Result<(), Fault> {
        if i32::try_from(n).is_ok() {
            Ok(())
        } else {
            Err(core_fault(
                &Error::InvalidInput {
                    name,
                    reason: "must be an integer in range",
                },
                &names,
            ))
        }
    };
    let (y, m, d, st) = (
        whole("year", year)?,
        whole("month", month)?,
        whole("day", day)?,
        whole("steps", steps)?,
    );
    for (name, n) in [("year", y), ("month", m), ("day", d), ("steps", st)] {
        range(name, n)?;
    }
    let u = |name: &'static str, n: i64| {
        u32::try_from(n).map_err(|_| {
            core_fault(
                &Error::InvalidInput {
                    name,
                    reason: "must not be negative",
                },
                &names,
            )
        })
    };
    let site = Site {
        latitude: q(latitude),
        longitude: q(longitude),
        elevation: q(elevation),
        pressure: q(pressure),
        temperature: q(temperature),
        atmospheric_refraction: q(atmospheric_refraction),
    };
    let panel = Panel {
        tilt: q(tilt),
        azimuth: q(azimuth),
        area_m2: q(area_m2),
        efficiency: q(efficiency),
    };
    let sky = ClearSky {
        linke_turbidity: q(linke_turbidity),
        albedo: q(albedo),
        solar_constant: q(solar_constant),
        delta_t: q(delta_t),
    };
    let e = solar::whole_task::panel_energy_day(
        i32::try_from(y).map_err(|_| bad())?,
        u("month", m)?,
        u("day", d)?,
        q(offset),
        &site,
        &panel,
        &sky,
        u("steps", st)?,
    )
    .map_err(|e| core_fault(&e, &names))?;
    out.extend([
        e.beam,
        e.sky_diffuse,
        e.ground_reflected,
        e.plane_energy,
        e.horizontal_energy,
        e.peak_irradiance,
        e.peak_hour.unwrap_or(f64::NAN),
        e.sun_hours,
        e.output_kwh,
    ]);
    Ok(())
}

/// Call the function with the number `function`. The result values go to `out`, which the call
/// empties first. Each argument is rounded to `T`; each result is widened to `f64`. A result
/// struct gives its fields in field order. There is no formula here: the core does the work.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number, or more than [`MAX_VALUES`] values; [`Fault::Core`] for an error of the core.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("too many values"));
    }
    match function {
        0..=4 | 46 => time_spa::<T>(function, args, out),
        14..=17 | 51..=53 => transposition::<T>(function, args, out),
        18..=20 | 43 => iam_scalar::<T>(function, args, out),
        44 | 45 => iam_array::<T>(function, args, out),
        47 | 49 | 50 => position_scalar::<T>(function, args, out),
        48 => run!(
            put_p,
            args,
            out,
            solar::position::analytic_sun_position,
            latitude,
            declination,
            hour_angle
        ),
        54 => run!(put, args, out, solar::delta_t::delta_t, year),
        55 => run!(
            put,
            args,
            out,
            solar::transposition::perez_sky_diffuse,
            surface_tilt,
            surface_azimuth,
            solar_zenith,
            solar_azimuth,
            dni,
            dhi,
            dni_extra,
            airmass_absolute
        ),
        56 => run!(
            put_perez,
            args,
            out,
            solar::transposition::perez_components,
            surface_tilt,
            surface_azimuth,
            solar_zenith,
            solar_azimuth,
            dni,
            dhi,
            dni_extra,
            airmass_absolute
        ),
        57..=62 => single_diode::<T>(function, args, out),
        63 => panel_energy_day::<T>(args, out),
        21..=27 => cell_temperature::<T>(function, args, out),
        9 | 10 => clearsky::<T>(function, args, out),
        11..=13 | 28..=35 => decomposition::<T>(function, args, out),
        5..=8 | 36..=42 => geometry::<T>(function, args, out),
        _ => Err(Fault::BadCall("unknown function number")),
    }
}

/// The statistics of one bulk call, kept in the module so that a merge uses the exact state.
#[derive(Clone)]
struct StoredStats {
    parts: u32,
    summary: RunningSummary,
    limits: Vec<LimitCount>,
    counts: Vec<u64>,
    low: f64,
    high: f64,
    below: u64,
    above: u64,
    groups: Vec<RunningSummary>,
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmSolarErrorDetail,
    bulk_in: Vec<f64>,
    bulk_out: Vec<f64>,
    bulk_status: Vec<i32>,
    stats_cfg: Vec<f64>,
    stats: Vec<Option<StoredStats>>,
    stats_wire: Vec<f64>,
}

const ZERO_DETAIL: RmSolarErrorDetail = RmSolarErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

std::thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State {
            args: Vec::new(),
            result: Vec::new(),
            detail: ZERO_DETAIL,
            bulk_in: Vec::new(),
            bulk_out: Vec::new(),
            bulk_status: Vec::new(),
            stats_cfg: Vec::new(),
            stats: Vec::new(),
            stats_wire: Vec::new(),
        })
    };
}

fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|s| s.try_borrow_mut().ok().map(|mut st| f(&mut st)))
}

// An address of the module memory fits in 32 bits; a native address may not fit.
fn address<T>(p: *const T) -> u32 {
    u32::try_from(p as usize).unwrap_or(0)
}

fn dispatch<T: Float>(function: u32) -> i32 {
    with_state(|st| {
        let r = call::<T>(function, &st.args, &mut st.result);
        match r {
            Ok(()) => {
                st.detail = ZERO_DETAIL;
                0
            }
            Err(Fault::Core(f)) => {
                st.detail = f.detail();
                st.detail.code
            }
            Err(f @ Fault::BadCall(_)) => {
                st.detail = ZERO_DETAIL;
                st.detail.code = f.status();
                st.detail.code
            }
        }
    })
    .unwrap_or(RM_SOLAR_WASM_BAD_CALL)
}

/// Set the argument list to `count` values (zero filled) and give the address of the first.
/// More than [`MAX_VALUES`] values gives an empty list and address 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_args(count: u32) -> u32 {
    with_state(|st| {
        let n = usize::try_from(count).unwrap_or(usize::MAX);
        if n > MAX_VALUES {
            st.args = Vec::new();
            return 0;
        }
        st.args.clear();
        st.args.resize(n, 0.0);
        address(st.args.as_ptr())
    })
    .unwrap_or(0)
}

/// Call the function `function` with the argument list as `f64`. Gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_call(function: u32) -> i32 {
    dispatch::<f64>(function)
}

/// Call the function `function` with each argument rounded to `f32`. Gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_call_f32(function: u32) -> i32 {
    dispatch::<f32>(function)
}

/// The address of the first result value (`f64`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_result_ptr() -> u32 {
    with_state(|st| address(st.result.as_ptr())).unwrap_or(0)
}

/// The number of result values.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_result_len() -> u32 {
    with_state(|st| u32::try_from(st.result.len()).unwrap_or(0)).unwrap_or(0)
}

/// The address of the detail record (a C `RmSolarErrorDetail`) of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_error_ptr() -> u32 {
    with_state(|st| address(core::ptr::from_ref(&st.detail))).unwrap_or(0)
}

/// The number of function numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// The address of the NUL-terminated name of a function, or 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |name| address(name.as_ptr()))
}

/// The address of the NUL-terminated name of a status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_status_name(status: i32) -> u32 {
    if status & 255 == RM_SOLAR_WASM_BAD_CALL {
        return address(c"bad_call".as_ptr());
    }
    address(rm_solar_error_kind_name(status))
}

/// The number of the bulk table function that has the name of wasm function `function`, or 0 when
/// the function has no bulk form (the bulk numbers start at 1).
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_bulk_id(function: u32) -> u32 {
    let name = usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .and_then(|n| n.to_str().ok());
    name.and_then(ricemath_solar::bulk::function_by_name)
        .map_or(0, |f| f.id)
}

/// The number of inputs of a bulk function, or 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_bulk_input_count(bulk_id: u32) -> u32 {
    ricemath_solar::bulk::function_by_id(bulk_id)
        .map_or(0, |f| u32::try_from(f.inputs.len()).unwrap_or(0))
}

/// Make room for `rows` rows of bulk function `bulk_id`. The input block holds one column of
/// `rows` values for each input, one after the other. Gives the address of the input block, or 0
/// for an unknown function, no row or too many values.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_bulk_alloc(bulk_id: u32, rows: u32) -> u32 {
    let Some(f) = ricemath_solar::bulk::function_by_id(bulk_id) else {
        return 0;
    };
    let rows = usize::try_from(rows).unwrap_or(usize::MAX);
    let total = rows.saturating_mul(f.inputs.len());
    if rows == 0 || total > MAX_VALUES {
        return 0;
    }
    with_state(|st| {
        st.bulk_in.clear();
        st.bulk_in.resize(total, 0.0);
        st.bulk_out.clear();
        st.bulk_out.resize(rows, 0.0);
        st.bulk_status.clear();
        st.bulk_status.resize(rows, 0);
        address(st.bulk_in.as_ptr())
    })
    .unwrap_or(0)
}

/// Run bulk function `bulk_id` on the rows that `rm_solar_wasm_bulk_alloc` made. One call
/// handles the whole column. Gives 0, or `RM_SOLAR_WASM_BAD_CALL` for an unknown function or
/// a block of another size (the results are then empty).
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_bulk_call(bulk_id: u32) -> i32 {
    with_state(|st| {
        let Some(f) = ricemath_solar::bulk::function_by_id(bulk_id) else {
            return RM_SOLAR_WASM_BAD_CALL;
        };
        let rows = st.bulk_out.len();
        let n = f.inputs.len();
        if rows == 0 || st.bulk_in.len() != rows * n || st.bulk_status.len() != rows {
            return RM_SOLAR_WASM_BAD_CALL;
        }
        let columns: Vec<&[f64]> = st.bulk_in.chunks_exact(rows).collect();
        let mut outputs = [st.bulk_out.as_mut_slice()];
        match ricemath_solar::bulk::call_batch(bulk_id, &columns, &mut outputs, &mut st.bulk_status)
        {
            Ok(()) => 0,
            Err(_) => RM_SOLAR_WASM_BAD_CALL,
        }
    })
    .unwrap_or(RM_SOLAR_WASM_BAD_CALL)
}

/// The address of the bulk results (`f64`, one for each row).
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_bulk_result_ptr() -> u32 {
    with_state(|st| address(st.bulk_out.as_ptr())).unwrap_or(0)
}

/// The address of the bulk row codes (`i32`, one for each row).
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_bulk_status_ptr() -> u32 {
    with_state(|st| address(st.bulk_status.as_ptr())).unwrap_or(0)
}

fn cfg_at(cfg: &[f64], i: usize) -> f64 {
    cfg.get(i).copied().unwrap_or(0.0)
}

/// A whole number below 2^32 from a list value.
fn whole(x: f64) -> Option<u32> {
    if !(x >= 0.0 && x.fract() == 0.0 && x < 4_294_967_296.0) {
        return None;
    }
    let mut n = 0_u32;
    let mut bit = 1_u32 << 31;
    let mut rest = x;
    while bit > 0 {
        if rest >= f64::from(bit) {
            rest -= f64::from(bit);
            n |= bit;
        }
        bit >>= 1;
    }
    Some(n)
}

/// A count as `f64` (exact up to 2^53).
fn wf(x: u64) -> f64 {
    let high = u32::try_from(x >> 32).unwrap_or(u32::MAX);
    let low = u32::try_from(x & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

fn wl(x: usize) -> f64 {
    wf(u64::try_from(x).unwrap_or(u64::MAX))
}

/// Make room for the statistics options of the next call: `len` values of `f64`. The host writes
/// parts, first row, limit count, bins, low, high, group count, id count, the limits, then the
/// group numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_stats_cfg_alloc(len: u32) -> u32 {
    with_state(|st| {
        st.stats_cfg.clear();
        st.stats_cfg.resize(len as usize, 0.0);
        address(st.stats_cfg.as_ptr())
    })
    .unwrap_or(0)
}

fn run_stats_call(st: &mut State, bulk_id: u32) -> Option<StoredStats> {
    let f = ricemath_solar::bulk::function_by_id(bulk_id)?;
    let rows = st.bulk_out.len();
    let n = f.inputs.len();
    if rows == 0 || st.bulk_in.len() != rows * n || st.bulk_status.len() != rows {
        return None;
    }
    let cfg = &st.stats_cfg;
    let parts = whole(cfg_at(cfg, 0))?;
    let first = u64::from(whole(cfg_at(cfg, 1))?);
    let n_limits = usize::try_from(whole(cfg_at(cfg, 2))?).ok()?;
    let bins = usize::try_from(whole(cfg_at(cfg, 3))?).ok()?;
    let n_groups = usize::try_from(whole(cfg_at(cfg, 6))?).ok()?;
    let n_ids = usize::try_from(whole(cfg_at(cfg, 7))?).ok()?;
    let limit_values = cfg.get(8..8usize.checked_add(n_limits)?)?;
    let id_values = cfg.get(8 + n_limits..8usize.checked_add(n_limits)?.checked_add(n_ids)?)?;
    let mut limits: Vec<LimitCount> = limit_values.iter().map(|&l| LimitCount::new(l)).collect();
    let ids: Vec<u32> = id_values.iter().map(|&x| whole(x)).collect::<Option<_>>()?;
    let mut groups = vec![RunningSummary::new(); n_groups];
    let mut counts = vec![0_u64; bins];
    let (low, high) = (cfg_at(cfg, 4), cfg_at(cfg, 5));
    let mut summary = RunningSummary::new();
    let mut hist = if parts & 4 != 0 {
        Some(Histogram::new(low, high, &mut counts).ok()?)
    } else {
        None
    };
    let columns: Vec<&[f64]> = st.bulk_in.chunks_exact(rows).collect();
    let mut stats = BulkStatistics {
        summary: (parts & 1 != 0).then_some(&mut summary),
        limits: if parts & 2 != 0 { &mut limits } else { &mut [] },
        histogram: hist.as_mut(),
        groups: (parts & 8 != 0).then_some(Groups {
            ids: &ids,
            summaries: &mut groups,
        }),
    };
    call_batch_stats(
        bulk_id,
        &columns,
        Some(st.bulk_out.as_mut_slice()),
        &mut st.bulk_status,
        first,
        &mut stats,
    )
    .ok()?;
    let (below, above) = hist.as_ref().map_or((0, 0), |h| (h.below(), h.above()));
    Some(StoredStats {
        parts,
        summary,
        limits,
        counts,
        low,
        high,
        below,
        above,
        groups,
    })
}

/// Run bulk function `bulk_id` on the rows of `rm_solar_wasm_bulk_alloc` and calculate the
/// statistics that `rm_solar_wasm_stats_cfg_alloc` describes, in the same pass. Gives the handle
/// of the statistics (0 or more), or -1 for a call that is refused.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_bulk_call_stats(bulk_id: u32) -> i32 {
    with_state(|st| {
        let stored = run_stats_call(st, bulk_id)?;
        st.stats.push(Some(stored));
        i32::try_from(st.stats.len() - 1).ok()
    })
    .flatten()
    .unwrap_or(-1)
}

fn push_summary(wire: &mut Vec<f64>, s: &RunningSummary) {
    let min = s.min();
    let max = s.max();
    wire.push(wf(s.count()));
    wire.push(wf(s.failed()));
    wire.push(s.mean().unwrap_or(f64::NAN));
    wire.push(s.std_dev().unwrap_or(f64::NAN));
    wire.push(f64::from(u8::from(min.is_some())));
    wire.push(f64::from(u8::from(max.is_some())));
    wire.push(min.map_or(0.0, |m| wf(m.0)));
    wire.push(min.map_or(f64::NAN, |m| m.1));
    wire.push(max.map_or(0.0, |m| wf(m.0)));
    wire.push(max.map_or(f64::NAN, |m| m.1));
}

/// Write the statistics of `handle` as a list of `f64` and give its length (0 for a bad handle).
/// Read it at `rm_solar_wasm_stats_wire_ptr`. The list holds the parts, the limit count, the bin
/// count, the group count, low, high, below, above, then the summary (10 values), each limit
/// (limit, below, at or above), the bin counts and each group summary (10 values).
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_stats_wire(handle: u32) -> u32 {
    with_state(|st| {
        let s = st.stats.get(handle as usize)?.as_ref()?;
        let w = &mut st.stats_wire;
        w.clear();
        w.extend([
            f64::from(s.parts),
            wl(s.limits.len()),
            wl(s.counts.len()),
            wl(s.groups.len()),
            s.low,
            s.high,
            wf(s.below),
            wf(s.above),
        ]);
        push_summary(w, &s.summary);
        for l in &s.limits {
            w.extend([l.limit, wf(l.below), wf(l.at_or_above)]);
        }
        w.extend(s.counts.iter().map(|&c| wf(c)));
        for g in &s.groups {
            push_summary(w, g);
        }
        u32::try_from(w.len()).ok()
    })
    .flatten()
    .unwrap_or(0)
}

/// The address of the list that `rm_solar_wasm_stats_wire` wrote.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_stats_wire_ptr() -> u32 {
    with_state(|st| address(st.stats_wire.as_ptr())).unwrap_or(0)
}

fn merged(a: &StoredStats, b: &StoredStats) -> Option<StoredStats> {
    let same = a.parts == b.parts
        && a.limits.len() == b.limits.len()
        && a.counts.len() == b.counts.len()
        && a.groups.len() == b.groups.len()
        && a.low.to_bits() == b.low.to_bits()
        && a.high.to_bits() == b.high.to_bits();
    if !same {
        return None;
    }
    let mut m = a.clone();
    m.summary.merge(&b.summary);
    for (x, y) in m.limits.iter_mut().zip(&b.limits) {
        x.merge(y).ok()?;
    }
    for (x, y) in m.counts.iter_mut().zip(&b.counts) {
        *x = x.checked_add(*y)?;
    }
    m.below = m.below.checked_add(b.below)?;
    m.above = m.above.checked_add(b.above)?;
    for (x, y) in m.groups.iter_mut().zip(&b.groups) {
        x.merge(y);
    }
    Some(m)
}

/// Join the statistics of handles `a` and `b` into new statistics. Gives the new handle, or -1
/// when a handle is bad or the two have other parts, limits, bins, edges or group count.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_stats_merge(a: u32, b: u32) -> i32 {
    with_state(|st| {
        let m = merged(
            st.stats.get(a as usize)?.as_ref()?,
            st.stats.get(b as usize)?.as_ref()?,
        )?;
        st.stats.push(Some(m));
        i32::try_from(st.stats.len() - 1).ok()
    })
    .flatten()
    .unwrap_or(-1)
}

/// Free the statistics of `handle`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_stats_free(handle: u32) {
    with_state(|st| {
        if let Some(slot) = st.stats.get_mut(handle as usize) {
            *slot = None;
        }
    });
}

/// The address of the NUL-terminated version of the core library.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_wasm_version() -> u32 {
    address(rm_solar_version())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat<T: Float>(v: &[T]) -> Vec<u64> {
        v.iter().map(|x| x.to_f64().to_bits()).collect()
    }
    fn one<T: Float>(v: T) -> Vec<u64> {
        flat(&[v])
    }
    fn comps<T: Float>(c: Components<T>) -> Vec<u64> {
        flat(&[c.ghi, c.dni, c.dhi])
    }
    fn index(name: &str) -> u32 {
        let i = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == name.as_bytes());
        u32::try_from(i.unwrap_or(usize::MAX)).unwrap_or(u32::MAX)
    }
    fn got<T: Float>(name: &str, args: &[f64]) -> Vec<u64> {
        let mut out = Vec::new();
        assert!(call::<T>(index(name), args, &mut out).is_ok(), "{name}");
        out.iter().map(|x| x.to_bits()).collect()
    }
    // One valid call of a core function: f64 and f32 give the bits of the direct call.
    macro_rules! case {
        ($conv:expr, $m:ident :: $name:ident, [$($v:expr),+]) => {{
            let args = [$($v),+];
            let want64 = $conv(solar::$m::$name::<f64>($($v),+).unwrap());
            assert_eq!(got::<f64>(stringify!($name), &args), want64, "f64 {}", stringify!($name));
            let want32 = $conv(solar::$m::$name::<f32>($(<f32 as Float>::from_f64($v)),+).unwrap());
            assert_eq!(got::<f32>(stringify!($name), &args), want32, "f32 {}", stringify!($name));
        }};
    }
    fn pair<T: Float>(p: (T, T)) -> Vec<u64> {
        flat(&[p.0, p.1])
    }

    #[test]
    fn cell_temperature_bits() {
        case!(
            one,
            cell_temperature::sandia_module_temperature,
            [800.0, 20.0, 2.0, -3.47, -0.0594]
        );
        case!(
            one,
            cell_temperature::sandia_cell_temperature,
            [800.0, 20.0, 2.0, -3.47, -0.0594, 3.0]
        );
        case!(
            one,
            cell_temperature::faiman_temperature,
            [800.0, 20.0, 2.0, 25.0, 6.84]
        );
        case!(
            one,
            cell_temperature::pvsyst_temperature,
            [800.0, 20.0, 2.0, 29.0, 0.0, 0.1, 0.9]
        );
        case!(one, cell_temperature::ross_temperature, [800.0, 20.0, 45.0]);
        case!(
            one,
            cell_temperature::noct_simple_temperature,
            [800.0, 20.0, 45.0, 0.15, 0.9]
        );
        case!(
            one,
            cell_temperature::generic_linear_temperature,
            [800.0, 20.0, 2.0, 25.0, 6.84, 0.15, 0.9]
        );
    }

    #[test]
    fn clearsky_bits() {
        case!(one, clearsky::haurwitz_ghi, [40.0]);
        case!(
            comps,
            clearsky::ineichen_perez,
            [40.0, 1.3, 3.0, 100.0, 1360.0]
        );
    }

    #[test]
    fn decomposition_bits() {
        case!(one, decomposition::clearness_index, [500.0, 40.0, 1360.0]);
        case!(one, decomposition::erbs_diffuse_fraction, [0.5]);
        case!(comps, decomposition::erbs, [500.0, 40.0, 1360.0]);
        case!(
            one,
            decomposition::boland_diffuse_fraction,
            [0.5, 8.645, 0.613]
        );
        case!(
            comps,
            decomposition::boland,
            [500.0, 40.0, 1360.0, 8.645, 0.613]
        );
        case!(one, decomposition::orgill_hollands_diffuse_fraction, [0.5]);
        case!(comps, decomposition::orgill_hollands, [500.0, 40.0, 1360.0]);
    }

    #[test]
    fn closure_bits() {
        case!(one, decomposition::closure_dni, [500.0, 100.0, 40.0]);
        case!(one, decomposition::closure_ghi, [400.0, 100.0, 40.0]);
        case!(one, decomposition::closure_dhi, [500.0, 400.0, 40.0]);
        case!(one, decomposition::clearsky_index, [500.0, 800.0, 2.0]);
    }

    #[test]
    fn geometry_bits() {
        case!(
            one,
            geometry::cos_angle_of_incidence,
            [20.0, 180.0, 40.0, 170.0]
        );
        case!(one, geometry::relative_air_mass, [40.0]);
        case!(one, geometry::absolute_air_mass, [1.5, 95000.0]);
        case!(one, geometry::extraterrestrial_irradiance, [100.0, 1366.1]);
    }

    #[test]
    fn tracker_and_shading_bits() {
        case!(
            one,
            geometry::tracker_ideal_rotation,
            [40.0, 170.0, 0.0, 180.0]
        );
        case!(pair, geometry::tracker_surface, [10.0, 0.0, 180.0]);
        case!(one, geometry::profile_angle, [40.0, 170.0, 180.0]);
        case!(one, geometry::masking_angle, [20.0, 0.4, 0.5]);
        case!(one, geometry::row_shaded_fraction, [30.0, 20.0, 0.4]);
        case!(one, geometry::masked_sky_view_factor, [20.0, 10.0]);
        for flag in [0.0, 1.0] {
            let args = [40.0, 170.0, 0.0, 180.0, 60.0, 0.4, flag];
            let want = solar::geometry::tracker_rotation::<f64>(
                40.0,
                170.0,
                0.0,
                180.0,
                60.0,
                0.4,
                flag != 0.0,
            );
            assert_eq!(got::<f64>("tracker_rotation", &args), one(want.unwrap()));
            let want32 = solar::geometry::tracker_rotation::<f32>(
                40.0,
                170.0,
                0.0,
                180.0,
                60.0,
                0.4,
                flag != 0.0,
            );
            assert_eq!(got::<f32>("tracker_rotation", &args), one(want32.unwrap()));
        }
    }

    // Each table entry expands to direct core comparisons for both precisions.
    macro_rules! cases {
        ($($conv:ident $module:ident :: $name:ident [$($v:expr),+];)+) => {
            $(case!($conv, $module::$name, [$($v),+]);)+
        };
    }
    #[test]
    fn iam_and_position_bits() {
        cases! {
            one iam::ashrae_iam [43.1, 0.05];
            one iam::martin_ruiz_iam [43.1, 0.16];
            one iam::physical_iam [43.1, 1.526, 4.0, 0.002];
            one iam::schlick_iam [43.1];
            one position::hour_angle [13.1, -105.1, 3.1];
            pair position::analytic_sun_position [39.1, 12.1, 20.1];
            one position::sunset_hour_angle [39.1, 12.1];
            one position::daily_extraterrestrial_horizontal [39.1, 12.1, 1361.1];
        }
    }

    #[test]
    fn transposition_bits() {
        cases! {
            one transposition::isotropic_sky_diffuse [30.1, 120.1];
            one transposition::ground_diffuse [30.1, 900.1, 0.2];
            one transposition::beam_component [30.1, 180.0, 40.1, 170.0, 800.1];
            one transposition::hay_davies_sky_diffuse [30.1, 180.0, 40.1, 170.0, 800.1, 120.1, 1361.1];
            one transposition::reindl_sky_diffuse [30.1, 180.0, 40.1, 170.0, 800.1, 900.1, 120.1, 1361.1];
            one transposition::klucher_sky_diffuse [30.1, 180.0, 40.1, 170.0, 900.1, 120.1];
            one transposition::king_sky_diffuse [30.1, 40.1, 900.1, 120.1];
            one transposition::perez_sky_diffuse [30.1, 180.0, 40.1, 170.0, 800.1, 120.1, 1361.1, 1.3];
        }
    }

    #[test]
    fn perez_components_bits_and_error() {
        let a = [30.1, 180.0, 40.1, 170.0, 800.1, 120.1, 1361.1, 1.3];
        let mut out = Vec::new();
        call::<f64>(56, &a, &mut out).unwrap();
        let p =
            solar::transposition::perez_components(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
                .unwrap();
        let want = [p.isotropic, p.circumsolar, p.horizon].map(f64::to_bits);
        assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), want);
        // One invalid input: a zero extraterrestrial irradiance.
        let bad = [30.1, 180.0, 40.1, 170.0, 800.1, 120.1, 0.0, 1.3];
        assert!(call::<f64>(56, &bad, &mut out).is_err());
        assert!(call::<f64>(55, &bad, &mut out).is_err());
        assert_eq!(out.len(), 0);
    }

    macro_rules! check {
        ($got:expr => $want:expr) => {
            assert_eq!($got, $want)
        };
    }
    fn array_iam_bits<T: Float>() {
        let b = [1.0, -0.001_234_56, 0.000_01, 0.0, 0.0, 0.0];
        let mut args = vec![43.1];
        args.extend(b);
        check!(got::<T>("sapm_iam", &args) => one(solar::iam::sapm_iam(T::from_f64(43.1), &b.map(T::from_f64)).unwrap()));
        let angles = [0.0, 30.1, 60.1, 90.0];
        let values = [1.0, 0.912_345_6, 0.612_345_6, 0.0];
        let mut args = vec![43.1];
        args.extend(angles);
        args.extend(values);
        check!(got::<T>("table_iam", &args) => one(solar::iam::table_iam(T::from_f64(43.1), &angles.map(T::from_f64), &values.map(T::from_f64)).unwrap()));
    }

    macro_rules! fields {
        ($v:ident; $($field:ident),+) => { [$($v.$field),+] };
    }
    fn topo_bits(t: Topocentric) -> Vec<u64> {
        flat(
            &fields!(t; hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth),
        )
    }
    fn geo_values(g: Geocentric) -> [f64; 11] {
        fields!(g; heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time)
    }
    fn time_and_spa_bits<T: Float>() {
        // Time and SPA use the f64 core after rounding inputs, without rounding outputs.
        let f = |x| T::from_f64(x).to_f64();
        check!(got::<T>("julian_day", &[2024.0, 6.0, 21.1]) => one(solar::julian_day(2024, 6, f(21.1)).unwrap()));
        check!(got::<T>("unix_to_julian_day", &[946_728_123.456]) => one(solar::unix_to_julian_day(f(946_728_123.456)).unwrap()));
        let jd = f(2_451_545.5);
        let dt = f(67.1);
        let geo = solar::spa_geocentric(jd, dt).unwrap();
        check!(got::<T>("spa_geocentric", &[2_451_545.5, 67.1]) => flat(&geo_values(geo)));
        let site_values = [39.1, -105.1, 1830.1, 820.1, 11.1, 0.5667];
        let [
            latitude,
            longitude,
            elevation,
            pressure,
            temperature,
            atmospheric_refraction,
        ] = site_values.map(f);
        let site = Site {
            latitude,
            longitude,
            elevation,
            pressure,
            temperature,
            atmospheric_refraction,
        };
        let rounded_geo = Geocentric {
            right_ascension: f(geo.right_ascension),
            declination: f(geo.declination),
            radius_vector: f(geo.radius_vector),
            apparent_sidereal_time: f(geo.apparent_sidereal_time),
            ..geo
        };
        let mut args = geo_values(geo).to_vec();
        args.extend(site_values);
        check!(got::<T>("spa_topocentric", &args) => topo_bits(solar::spa_topocentric(&rounded_geo, &site).unwrap()));
        let mut args = vec![2_451_545.5, 67.1];
        args.extend(site_values);
        check!(got::<T>("solar_position", &args) => topo_bits(solar::solar_position(jd, dt, &site).unwrap()));
        let t = solar::position::sun_rise_transit_set(jd, dt, &site).unwrap();
        check!(got::<T>("sun_rise_transit_set", &args) => flat(&[t.transit, t.sunrise, t.sunset]));
    }

    #[test]
    fn array_time_and_spa_bits() {
        array_iam_bits::<f64>();
        array_iam_bits::<f32>();
        time_and_spa_bits::<f64>();
        time_and_spa_bits::<f32>();
    }

    #[test]
    fn table_values_use_c_argument_position() {
        // Given invalid table values, both precisions report C argument 3 (after angles_len).
        let args = [30.0, 0.0, 90.0, 1.0, -1.0];
        for result in [
            call::<f64>(45, &args, &mut vec![]),
            call::<f32>(45, &args, &mut vec![]),
        ] {
            let Fault::Core(fault) = result.unwrap_err() else {
                panic!("expected core error")
            };
            assert_eq!(fault.detail().code, 1025);
            assert_eq!(fault.detail().set, 0);
        }
    }

    #[test]
    fn new_calls_errors_and_counts() {
        for (number, count, field, code) in [
            (18, 2, "aoi", 257),
            (2, 2, "jd", 257),
            (3, 17, "right_ascension", 257),
            (47, 3, "hours_ut", 257),
            (1, 1, "seconds", 257),
            (0, 3, "year", 257),
            (4, 8, "jd", 257),
            (46, 8, "jd_0h_ut", 257),
            (14, 2, "surface_tilt", 257),
        ] {
            let mut args = vec![1.0; count];
            let invalid = if number == 3 { 8 } else { 0 };
            args[invalid] = f64::NAN;
            for result in [
                call::<f64>(number, &args, &mut vec![]),
                call::<f32>(number, &args, &mut vec![]),
            ] {
                let Fault::Core(f) = result.unwrap_err() else {
                    panic!("expected core error")
                };
                let d = f.detail();
                assert_eq!(d.code, code);
                assert_eq!(
                    CStr::from_bytes_until_nul(&d.field.map(|c| c.to_ne_bytes()[0]))
                        .unwrap()
                        .to_bytes(),
                    field.as_bytes()
                );
            }
        }
        for number in [0..=4, 14..=20, 43..=54]
            .into_iter()
            .flatten()
            .chain([u32::MAX])
        {
            let mut out = vec![1.0];
            check!(call::<f64>(number, &[], &mut out).unwrap_err().status() => 100);
            assert_eq!(out, [0.0; 0]);
            out.push(1.0);
            check!(call::<f32>(number, &[], &mut out).unwrap_err().status() => 100);
            assert_eq!(out, [0.0; 0]);
        }
    }

    #[test]
    fn array_and_calendar_edges() {
        for args in [&[45.0, 0.0][..], &[45.0, 0.0, 90.0, 1.0][..]] {
            let mut out = vec![1.0];
            assert_eq!(call::<f64>(45, args, &mut out).unwrap_err().status(), 100);
            assert_eq!(out, [0.0; 0]);
        }
        for (number, args, code) in [
            (45, &[45.0][..], 513),
            (45, &[45.0, 0.0, 0.0, 1.0, 0.0][..], 513),
            (0, &[2024.5, 6.0, 21.0][..], 257),
            (0, &[2024.0, 6.5, 21.0][..], 513),
        ] {
            assert_eq!(
                call::<f64>(number, args, &mut vec![]).unwrap_err().status(),
                code
            );
            assert_eq!(
                call::<f32>(number, args, &mut vec![]).unwrap_err().status(),
                code
            );
        }
        check!(got::<f64>("table_iam", &[90.0, 0.0, 90.0, 1.0, 0.0]) => one(solar::iam::table_iam(90.0, &[0.0, 90.0], &[1.0, 0.0]).unwrap()));
    }

    #[test]
    fn core_error_gives_c_code_and_detail() {
        // One error per module: the first argument is NaN.
        let cases: [(&str, usize); 4] = [
            ("faiman_temperature", 5),
            ("haurwitz_ghi", 1),
            ("clearness_index", 3),
            ("relative_air_mass", 1),
        ];
        for (name, n) in cases {
            let mut args = vec![1.0; n];
            args[0] = f64::NAN;
            let mut out = Vec::new();
            let f = call::<f64>(index(name), &args, &mut out).unwrap_err();
            assert_eq!(out, [0.0; 0]);
            let Fault::Core(c) = f else {
                panic!("{name}: not a core fault")
            };
            let d = c.detail();
            assert_eq!(d.code & 255, 1, "{name}");
            assert_eq!(d.code, f.status());
            assert!(
                d.code >> 8 >= 1,
                "{name}: the input position is in the code"
            );
            assert_ne!(d.field[0], 0, "{name}: the field is named");
        }
    }

    #[test]
    fn wrong_call_gives_100_and_empty_result() {
        assert_eq!(rm_solar_wasm_args(2), rm_solar_wasm_args(2));
        for function in [6, 0, 64, 1000, u32::MAX] {
            assert_eq!(
                rm_solar_wasm_call(function),
                RM_SOLAR_WASM_BAD_CALL,
                "{function}"
            );
            assert_eq!(rm_solar_wasm_call_f32(function), RM_SOLAR_WASM_BAD_CALL);
            assert_eq!(rm_solar_wasm_result_len(), 0);
        }
        assert_eq!(rm_solar_wasm_args(1), rm_solar_wasm_args(1));
        assert_eq!(rm_solar_wasm_call(index("relative_air_mass")), 0);
        assert_eq!(rm_solar_wasm_result_len(), 1);
        assert_eq!(rm_solar_wasm_call(index("haurwitz_ghi")), 0);
        rm_solar_wasm_args(2);
        assert_eq!(
            rm_solar_wasm_call(index("haurwitz_ghi")),
            RM_SOLAR_WASM_BAD_CALL
        );
        assert_eq!(rm_solar_wasm_result_len(), 0);
        let mut out = vec![1.0];
        assert!(call::<f64>(6, &vec![0.0; MAX_VALUES + 1], &mut out).is_err());
        assert_eq!(out, [0.0; 0]);
    }

    #[test]
    fn function_names_match_the_c_exports() {
        let src = include_str!("../../capi/src/lib.rs");
        let c_exports = src
            .lines()
            .filter(|l| {
                l.starts_with("scalar!(\"")
                    || l.starts_with("components!(\"")
                    || l.starts_with("perez_components!(\"")
                    || l.starts_with("desoto!(\"")
                    || l.starts_with("mpp!(\"")
                    || l.starts_with("\"Single-diode ")
                    || l.starts_with("pub unsafe extern \"C\" fn rm_solar_")
            })
            .count();
        // 5 exports are not numeric functions; the 3 DISC exports are not in the wasm module yet; the 3 bulk exports and the 3 bulk statistics exports take column pointers and are not in the wasm module.
        assert_eq!(c_exports - 5 - 3 - 3 - 3, FUNCTION_NAMES.len());
        assert_eq!(rm_solar_wasm_function_count(), 64);
    }

    #[test]
    fn panel_energy_day_matches_the_core_bits_and_names_bad_input() {
        let args = [
            2026.0, 6.0, 21.0, 1.0, 48.0, 11.0, 500.0, 954.6, 12.0, 0.5667, 30.0, 180.0, 10.0, 0.2,
            3.0, 0.2, 1361.0, 69.2, 288.0,
        ];
        let site = Site {
            latitude: 48.0,
            longitude: 11.0,
            elevation: 500.0,
            pressure: 954.6,
            temperature: 12.0,
            atmospheric_refraction: 0.5667,
        };
        let panel = Panel {
            tilt: 30.0,
            azimuth: 180.0,
            area_m2: 10.0,
            efficiency: 0.2,
        };
        let sky = ClearSky {
            linke_turbidity: 3.0,
            albedo: 0.2,
            solar_constant: 1361.0,
            delta_t: 69.2,
        };
        let e = solar::whole_task::panel_energy_day(2026, 6, 21, 1.0, &site, &panel, &sky, 288)
            .unwrap();
        let mut out = Vec::new();
        call::<f64>(index("panel_energy_day"), &args, &mut out).unwrap();
        assert_eq!(out.len(), 9);
        assert_eq!(out[3].to_bits(), e.plane_energy.to_bits());
        assert_eq!(out[6].to_bits(), e.peak_hour.unwrap().to_bits());
        assert_eq!(out[8].to_bits(), e.output_kwh.to_bits());
        let mut bad = args;
        bad[16] = f64::NAN;
        let Err(Fault::Core(f)) = call::<f64>(index("panel_energy_day"), &bad, &mut out) else {
            panic!("expected a core error");
        };
        assert_eq!(
            f.detail().field[..14]
                .iter()
                .map(|&c| c as u8 as char)
                .collect::<String>(),
            "solar_constant"
        );
        assert!(call::<f64>(index("panel_energy_day"), &args[..18], &mut out).is_err());
    }

    #[test]
    fn bulk_call_matches_the_plain_call() {
        let id = rm_solar_wasm_bulk_id(index("ross_temperature"));
        assert_ne!(id, 0);
        assert_eq!(rm_solar_wasm_bulk_input_count(id), 3);
        rm_solar_wasm_bulk_alloc(id, 3); // a native address may not fit in 32 bits
        let ghi = [800.0, -1.0, 400.0];
        with_state(|st| {
            st.bulk_in[..3].copy_from_slice(&ghi);
            st.bulk_in[3..6].fill(20.0);
            st.bulk_in[6..9].fill(45.0);
        });
        assert_eq!(rm_solar_wasm_bulk_call(id), 0);
        let (out, status) = with_state(|st| (st.bulk_out.clone(), st.bulk_status.clone())).unwrap();
        assert_eq!(status, [0, 1, 0]);
        assert!(out[1].is_nan());
        for r in [0, 2] {
            let mut plain = Vec::new();
            call::<f64>(index("ross_temperature"), &[ghi[r], 20.0, 45.0], &mut plain).unwrap();
            assert_eq!(out[r].to_bits(), plain[0].to_bits());
        }
        assert_eq!(rm_solar_wasm_bulk_alloc(id, 0), 0);
        assert_eq!(rm_solar_wasm_bulk_call(9999), RM_SOLAR_WASM_BAD_CALL);
        assert_eq!(rm_solar_wasm_bulk_id(index("julian_day")), 0);
    }
}
