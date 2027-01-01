//! Stateless C interface. Outputs are written only on success; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
mod bulk;
mod number_forms;
pub use number_forms::*;
pub use bulk::{RmSolarBulkStats, RmSolarHistogram, RmSolarLimit, RmSolarSummary};
pub mod measured;
pub mod propagate;
pub use measured::exports::*;
pub use measured::spa::*;
pub use propagate::exports::*;
use ricemath_solar as solar;
use solar::position::SunTimes;
use solar::single_diode::{DesotoParameters, MaxPowerPoint};
use solar::transposition::PerezComponents;
use solar::whole_task::{ClearSky, Panel, PanelEnergyDay};
use solar::{Components, Error, Geocentric, Site, Topocentric};
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    // The core functions return errors and do not panic. A static library is the last Rust
    // artifact of a firmware image, so it must hold the handler; firmware links one Rust
    // static library only.
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_SOLAR_OK: i32 = 0;
/// Invalid input.
pub const RM_SOLAR_INVALID_INPUT: i32 = 1;
/// No finite value exists.
pub const RM_SOLAR_NO_VALUE: i32 = 2;
/// A required pointer is null.
pub const RM_SOLAR_NULL_POINTER: i32 = 3;
/// The core call panicked.
pub const RM_SOLAR_PANIC: i32 = 4;
/// An unrecognized core error variant.
pub const RM_SOLAR_UNKNOWN_ERROR: i32 = 5;
// Define C layouts and lossless field-wise conversions together to keep their orders identical.
macro_rules! c_struct {
    ($c:ident, $r:ident $(<$t:ident>)?, $names:tt; $($field:ident: $ty:ty => $doc:literal),+ $(,)?) => {
        c_struct!(@names $names; $($field),+);
        #[doc = concat!("C representation of [`", stringify!($r), "`].")]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct $c$(<$t>)? { $(#[doc = $doc] pub $field: $ty),+ }
        impl$(<$t>)? From<$r$(<$t>)?> for $c$(<$t>)? {
            fn from(v: $r$(<$t>)?) -> Self { Self { $($field: v.$field),+ } }
        }
        impl$(<$t>)? From<$c$(<$t>)?> for $r$(<$t>)? {
            fn from(v: $c$(<$t>)?) -> Self { Self { $($field: v.$field),+ } }
        }
    };
    (@names _; $($field:ident),+) => {};
    (@names $names:ident; $($field:ident),+) => {
        const $names: [&str; [$(stringify!($field)),+].len()] = [$(stringify!($field)),+];
    };
}
c_struct!(RmSolarSite, Site, SITE_FIELDS;
    latitude: f64 => "Geographic latitude in degrees, north positive, in `[-90, 90]`.", longitude: f64 => "Geographic longitude in degrees, east positive, in `[-180, 180]`.",
    elevation: f64 => "Elevation above sea level in metres, at least `-6_500_000`.", pressure: f64 => "Mean local air pressure in millibar (hPa), greater than 0 and at most 5000.",
    temperature: f64 => "Mean local air temperature in degrees Celsius, in `[-273, 6000]`.", atmospheric_refraction: f64 => "The atmospheric refraction at sunrise and sunset in degrees (0.5667 is the usual value), in `[-5, 5]`.",
);
c_struct!(RmSolarPanel, Panel, PANEL_FIELDS;
    tilt: f64 => "Tilt from the horizontal in degrees, in `[0, 180]`.", azimuth: f64 => "Azimuth of the panel face in degrees, in `[0, 360]`.",
    area_m2: f64 => "Area in m^2, greater than 0.", efficiency: f64 => "Efficiency as a fraction, greater than 0 and at most 1.",
);
c_struct!(RmSolarClearSky, ClearSky, SKY_FIELDS;
    linke_turbidity: f64 => "Linke turbidity, at least 1.", albedo: f64 => "Ground albedo as a fraction, in `[0, 1]`.",
    solar_constant: f64 => "Solar constant in W/m^2, greater than 0.", delta_t: f64 => "TT minus UT1 in seconds.",
);
/// C representation of the energy of a panel in one day. `peak_hour` is NaN and `has_peak_hour`
/// is 0 when no step has sun; else `has_peak_hour` is 1.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmSolarPanelEnergyDayRecord {
    /// Direct energy on the plane, Wh/m^2.
    pub beam: f64,
    /// Sky diffuse energy on the plane, Wh/m^2.
    pub sky_diffuse: f64,
    /// Ground-reflected energy on the plane, Wh/m^2.
    pub ground_reflected: f64,
    /// Total energy on the plane, Wh/m^2.
    pub plane_energy: f64,
    /// Global horizontal energy, Wh/m^2.
    pub horizontal_energy: f64,
    /// The largest irradiance on the plane of a step, W/m^2.
    pub peak_irradiance: f64,
    /// Local hour of the middle of the step of the peak, or NaN.
    pub peak_hour: f64,
    /// Hours of the steps with the sun up.
    pub sun_hours: f64,
    /// Output of the panel in kWh.
    pub output_kwh: f64,
    /// 1 when `peak_hour` is a value, else 0.
    pub has_peak_hour: i32,
}
impl From<PanelEnergyDay> for RmSolarPanelEnergyDayRecord {
    fn from(v: PanelEnergyDay) -> Self {
        Self {
            beam: v.beam,
            sky_diffuse: v.sky_diffuse,
            ground_reflected: v.ground_reflected,
            plane_energy: v.plane_energy,
            horizontal_energy: v.horizontal_energy,
            peak_irradiance: v.peak_irradiance,
            peak_hour: v.peak_hour.unwrap_or(f64::NAN),
            sun_hours: v.sun_hours,
            output_kwh: v.output_kwh,
            has_peak_hour: i32::from(v.peak_hour.is_some()),
        }
    }
}
c_struct!(RmSolarGeocentric, Geocentric, GEOCENTRIC_FIELDS;
    heliocentric_longitude: f64 => "Heliocentric longitude of the Earth, in `[0, 360]`. Angles in degrees.", heliocentric_latitude: f64 => "Heliocentric latitude of the Earth. Angles in degrees.",
    radius_vector: f64 => "Earth-Sun distance in astronomical units.", nutation_longitude: f64 => "Nutation in longitude. Angles in degrees.",
    nutation_obliquity: f64 => "Nutation in obliquity. Angles in degrees.", true_obliquity: f64 => "True obliquity of the ecliptic. Angles in degrees.",
    apparent_longitude: f64 => "Apparent geocentric longitude of the Sun. Angles in degrees.", apparent_sidereal_time: f64 => "Apparent sidereal time at Greenwich. Angles in degrees.",
    right_ascension: f64 => "Geocentric right ascension of the Sun, in `[0, 360]`. Angles in degrees.", declination: f64 => "Geocentric declination of the Sun. Angles in degrees.",
    equation_of_time: f64 => "The equation of time in minutes, in `[-20, 20]`.",
);
c_struct!(RmSolarTopocentric, Topocentric, _;
    hour_angle: f64 => "Topocentric local hour angle. Angles in degrees.", right_ascension: f64 => "Topocentric right ascension. Angles in degrees.",
    declination: f64 => "Topocentric declination. Angles in degrees.", elevation_uncorrected: f64 => "Topocentric elevation angle without the refraction correction. Angles in degrees.",
    elevation: f64 => "Topocentric elevation angle with the refraction correction. Angles in degrees.", zenith: f64 => "Topocentric zenith angle (`90 - elevation`). Angles in degrees.",
    azimuth: f64 => "Topocentric azimuth angle, eastward from north, in `[0, 360]`. Angles in degrees.",
);
c_struct!(RmSolarComponents, Components<T>, _;
    ghi: T => "Global horizontal irradiance in W/m² (GHI).", dni: T => "Direct normal irradiance in W/m² (DNI).",
    dhi: T => "Diffuse horizontal irradiance in W/m² (DHI).",
);
c_struct!(RmSolarDesoto, DesotoParameters<T>, _;
    il: T => "Light current in A.", i0: T => "Diode saturation current in A.",
    a: T => "Modified ideality factor in V.", rs: T => "Series resistance in ohm.",
    rsh: T => "Shunt resistance in ohm; infinite at zero irradiance.",
);
c_struct!(RmSolarMaxPower, MaxPowerPoint<T>, _;
    v_mp: T => "Voltage at maximum power in V.", i_mp: T => "Current at maximum power in A.",
    p_mp: T => "Maximum power in W.", i_sc: T => "Short-circuit current in A.",
    v_oc: T => "Open-circuit voltage in V.", fill_factor: T => "Fill factor (a ratio).",
);
/// Encode an error kind and the position of its named input.
/// Input names are in C argument order; struct fields map to their containing argument.
/// See [`rm_solar_error_kind`] to extract the kind.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => inputs
            .iter()
            .position(|input| {
                input == name
                    || (*input == "site" && SITE_FIELDS.contains(name))
                    || (*input == "geocentric" && GEOCENTRIC_FIELDS.contains(name))
                    || (*input == "panel" && PANEL_FIELDS.contains(name))
                    || (*input == "sky" && SKY_FIELDS.contains(name))
            })
            .map_or(RM_SOLAR_INVALID_INPUT, |k| {
                indexed_code(RM_SOLAR_INVALID_INPUT, k)
            }),
        Error::NoValue { .. } => RM_SOLAR_NO_VALUE,
        _ => RM_SOLAR_UNKNOWN_ERROR,
    }
}
fn indexed_code(kind: i32, k: usize) -> i32 {
    i32::try_from(k)
        .ok()
        .and_then(|v| v.checked_add(1))
        .and_then(|v| v.checked_mul(256))
        .and_then(|v| v.checked_add(kind))
        .unwrap_or(kind)
}
/// Number of the `expected` field is valid.
pub const RM_SOLAR_DETAIL_EXPECTED: u32 = 1;
/// The `found` field is valid.
pub const RM_SOLAR_DETAIL_FOUND: u32 = 2;
/// The `index` field is valid.
pub const RM_SOLAR_DETAIL_INDEX: u32 = 4;
/// The `expected_value` field is valid.
pub const RM_SOLAR_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The `found_value` field is valid.
pub const RM_SOLAR_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned details of a failed call. The library stores nothing between calls.
/// A number is valid only if its bit in `set` is set; else it is 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSolarErrorDetail {
    /// The encoded status code, as the function returns it.
    pub code: i32,
    /// Bits `RM_SOLAR_DETAIL_*`: which numbers are valid.
    pub set: u32,
    /// The expected count or size.
    pub expected: u64,
    /// The found count or size.
    pub found: u64,
    /// The index of the item at fault.
    pub index: u64,
    /// The expected value.
    pub expected_value: f64,
    /// The found value.
    pub found_value: f64,
    /// NUL-terminated UTF-8 name of the core field at fault, or empty.
    pub field: [c_char; 32],
    /// NUL-terminated UTF-8 reason, or empty.
    pub reason: [c_char; 128],
}
/// The code, field and reason of a failure. Small, so it fits a `Result` error type.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
/// Build the [`Fault`] of a core error; `inputs` are the C argument names in order.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
// Copy text as UTF-8 cut at a character boundary; the last byte of `dst` stays 0.
fn copy_text(text: &str, dst: &mut [c_char]) {
    let mut n = text.len().min(dst.len().saturating_sub(1));
    while !text.is_char_boundary(n) {
        n = n.saturating_sub(1);
    }
    let bytes = text.as_bytes().get(..n).unwrap_or_default();
    for (d, b) in dst.iter_mut().zip(bytes) {
        *d = c_char::from_ne_bytes([*b]);
    }
}
impl Fault {
    /// The detail struct of this fault.
    #[must_use]
    pub fn detail(&self) -> RmSolarErrorDetail {
        let mut d = zero_detail();
        d.code = self.code;
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}
fn zero_detail() -> RmSolarErrorDetail {
    RmSolarErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
// Private boundary helper: write the detail once (never read it), then return the code.
fn finish(result: Result<(), Fault>, detail: *mut RmSolarErrorDetail) -> i32 {
    let (code, value) = match result {
        Ok(()) => (RM_SOLAR_OK, zero_detail()),
        Err(f) => (f.code, f.detail()),
    };
    if !detail.is_null() {
        // SAFETY: the export's caller gives null or aligned storage valid for one write.
        unsafe { detail.write(value) };
    }
    code
}
// Private boundary helper: callers guarantee out is writable if nonnull. The closure reads
// input pointers only after their null checks, and returns a value without writing the output.
fn run<R: Into<O>, O>(
    call: impl FnOnce() -> Result<R, Error>,
    names: &[&'static str],
    out: *mut O,
    nulls: &[(usize, bool)],
) -> Result<(), Fault> {
    let null_fault = |k: usize| Fault {
        code: indexed_code(RM_SOLAR_NULL_POINTER, k),
        field: if k == names.len() {
            "out"
        } else {
            names.get(k).copied().unwrap_or_default()
        },
        reason: "the pointer is null",
    };
    for &(k, is_null) in nulls {
        if is_null {
            return Err(null_fault(k));
        }
    }
    if out.is_null() {
        return Err(null_fault(names.len()));
    }
    #[cfg(feature = "std")]
    let Ok(result) =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| call().map(Into::into)))
    else {
        return Err(Fault {
            code: RM_SOLAR_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = call().map(Into::into);
    match result {
        Ok(value) => {
            // SAFETY: the export's caller provides writable, aligned storage; null was checked.
            unsafe {
                *out = value;
            }
            Ok(())
        }
        Err(e) => Err(fault_of(&e, names)),
    }
}
/// Julian day from a calendar year, month and fractional day (days).
/// # Safety
/// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap
/// another argument (not checked). A thread or task uses its own struct for each call.
/// A nonnull `out` must be aligned and writable for one f64.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_julian_day(
    year: i32,
    month: u32,
    day: f64,
    out: *mut f64,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || solar::julian_day(year, month, day),
            &["year", "month", "day"],
            out,
            &[],
        ),
        detail,
    )
}
/// Julian day (days) from Unix seconds.
/// # Safety
/// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap
/// another argument (not checked). A thread or task uses its own struct for each call.
/// A nonnull `out` must be aligned and writable for one f64.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_unix_to_julian_day(
    seconds: f64,
    out: *mut f64,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || solar::unix_to_julian_day(seconds),
            &["seconds"],
            out,
            &[],
        ),
        detail,
    )
}
/// Geocentric SPA from Julian day (days) and TT minus UT (seconds).
/// # Safety
/// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap
/// another argument (not checked). A thread or task uses its own struct for each call.
/// A nonnull `out` must be aligned and writable for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_spa_geocentric(
    jd: f64,
    delta_t: f64,
    out: *mut RmSolarGeocentric,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || solar::spa_geocentric(jd, delta_t),
            &["jd", "delta_t"],
            out,
            &[],
        ),
        detail,
    )
}
/// Topocentric SPA angles (degrees) from geocentric quantities and a site.
/// # Safety
/// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap
/// another argument (not checked). A thread or task uses its own struct for each call.
/// Nonnull inputs must be aligned and readable for one initialized struct each;
/// nonnull `out` must be aligned and writable for one result. Inputs may overlap output.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_spa_topocentric(
    geocentric: *const RmSolarGeocentric,
    site: *const RmSolarSite,
    out: *mut RmSolarTopocentric,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || {
                // SAFETY: caller guarantees readable storage, and run checked for null.
                let g = unsafe { *geocentric };
                // SAFETY: caller guarantees readable storage, and run checked for null.
                let s = unsafe { *site };
                solar::spa_topocentric(&g.into(), &s.into())
            },
            &["geocentric", "site"],
            out,
            &[(0, geocentric.is_null()), (1, site.is_null())],
        ),
        detail,
    )
}
/// Solar position angles (degrees) from Julian day (days), TT minus UT (seconds) and site.
/// # Safety
/// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap
/// another argument (not checked). A thread or task uses its own struct for each call.
/// A nonnull site must be aligned and readable for one initialized struct;
/// nonnull `out` must be aligned and writable for one result. Inputs may overlap output.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_solar_position(
    jd: f64,
    delta_t: f64,
    site: *const RmSolarSite,
    out: *mut RmSolarTopocentric,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || {
                // SAFETY: caller guarantees readable storage, and run checked for null.
                let s = unsafe { *site };
                solar::solar_position(jd, delta_t, &s.into())
            },
            &["jd", "delta_t", "site"],
            out,
            &[(2, site.is_null())],
        ),
        detail,
    )
}
/// Clear-sky energy of a panel in one local day, in one record (Wh/m^2, W/m^2, kWh).
/// # Safety
/// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap
/// another argument (not checked). A thread or task uses its own struct for each call.
/// Nonnull `site`, `panel` and `sky` must be aligned and readable for one initialized struct;
/// nonnull `out` must be aligned and writable for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_panel_energy_day(
    year: i32,
    month: u32,
    day: u32,
    utc_offset_hours: f64,
    site: *const RmSolarSite,
    panel: *const RmSolarPanel,
    sky: *const RmSolarClearSky,
    steps: u32,
    out: *mut RmSolarPanelEnergyDayRecord,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || {
                // SAFETY: caller guarantees readable storage, and run checked for null.
                let s = unsafe { *site };
                // SAFETY: as above for `panel`.
                let p = unsafe { *panel };
                // SAFETY: as above for `sky`.
                let k = unsafe { *sky };
                solar::whole_task::panel_energy_day(
                    year,
                    month,
                    day,
                    utc_offset_hours,
                    &s.into(),
                    &p.into(),
                    &k.into(),
                    steps,
                )
            },
            &[
                "year",
                "month",
                "day",
                "utc_offset_hours",
                "site",
                "panel",
                "sky",
                "steps",
            ],
            out,
            &[
                (4, site.is_null()),
                (5, panel.is_null()),
                (6, sky.is_null()),
            ],
        ),
        detail,
    )
}
// Each export delegates validation, panic handling and output writes to the shared boundary.
macro_rules! scalar {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        scalar!(@one $doc, $f64, $core, f64, f64, $($arg),+);
        scalar!(@one $doc, $f32, $core, f32, f32, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $core:path, $t:ty, $out:ty, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// A nonnull `out` must be aligned and writable for one result.
        /// `detail` is null or aligned and writable for one struct and does not overlap `out`.
        /// Each thread or task uses its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ out: *mut $out, detail: *mut RmSolarErrorDetail) -> i32 {
            finish(run(|| $core($($arg),+), &[$(stringify!($arg)),+], out, &[]), detail)
        }
    };
}
// Export invocations stay on one line for the C declaration generator.
macro_rules! desoto {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        scalar!(@one $doc, $f64, $core, f64, RmSolarDesoto<f64>, $($arg),+);
        scalar!(@one $doc, $f32, $core, f32, RmSolarDesoto<f32>, $($arg),+);
    };
}
macro_rules! mpp {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        scalar!(@one $doc, $f64, $core, f64, RmSolarMaxPower<f64>, $($arg),+);
        scalar!(@one $doc, $f32, $core, f32, RmSolarMaxPower<f32>, $($arg),+);
    };
}
macro_rules! components {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        scalar!(@one $doc, $f64, $core, f64, RmSolarComponents<f64>, $($arg),+);
        scalar!(@one $doc, $f32, $core, f32, RmSolarComponents<f32>, $($arg),+);
    };
}
macro_rules! perez_components {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        scalar!(@one $doc, $f64, $core, f64, RmSolarPerezParts<f64>, $($arg),+);
        scalar!(@one $doc, $f32, $core, f32, RmSolarPerezParts<f32>, $($arg),+);
    };
}
#[rustfmt::skip]
scalar!("Cosine of incidence (a ratio).", rm_solar_cos_angle_of_incidence, rm_solar_cos_angle_of_incidence_f32, solar::geometry::cos_angle_of_incidence, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth);
#[rustfmt::skip]
scalar!("Relative optical air mass (a ratio).", rm_solar_relative_air_mass, rm_solar_relative_air_mass_f32, solar::geometry::relative_air_mass, zenith);
#[rustfmt::skip]
scalar!("Pressure-corrected air mass (a ratio).", rm_solar_absolute_air_mass, rm_solar_absolute_air_mass_f32, solar::geometry::absolute_air_mass, relative_air_mass, pressure);
#[rustfmt::skip]
scalar!("Extraterrestrial irradiance in W/m^2.", rm_solar_extraterrestrial_irradiance, rm_solar_extraterrestrial_irradiance_f32, solar::geometry::extraterrestrial_irradiance, day_of_year, solar_constant);
#[rustfmt::skip]
scalar!("Haurwitz global horizontal irradiance in W/m^2.", rm_solar_haurwitz_ghi, rm_solar_haurwitz_ghi_f32, solar::clearsky::haurwitz_ghi, zenith);
#[rustfmt::skip]
components!("Ineichen-Perez irradiance components in W/m^2.", rm_solar_ineichen_perez, rm_solar_ineichen_perez_f32, solar::clearsky::ineichen_perez, zenith, air_mass, linke_turbidity, altitude, dni_extra);
#[rustfmt::skip]
scalar!("Clearness index (a ratio).", rm_solar_clearness_index, rm_solar_clearness_index_f32, solar::decomposition::clearness_index, ghi, zenith, dni_extra);
#[rustfmt::skip]
scalar!("Kasten 1966 relative air mass (a ratio).", rm_solar_airmass_kasten1966, rm_solar_airmass_kasten1966_f32, solar::decomposition::airmass_kasten1966, zenith);
#[rustfmt::skip]
scalar!("DISC direct beam transmittance Kn (a ratio).", rm_solar_disc_kn, rm_solar_disc_kn_f32, solar::decomposition::disc_kn, kt, airmass);
#[rustfmt::skip]
scalar!("DISC direct normal irradiance in W/m^2.", rm_solar_disc, rm_solar_disc_f32, solar::decomposition::disc, ghi, zenith, i0_normal, airmass_absolute);
#[rustfmt::skip]
scalar!("Erbs diffuse fraction (a ratio).", rm_solar_erbs_diffuse_fraction, rm_solar_erbs_diffuse_fraction_f32, solar::decomposition::erbs_diffuse_fraction, clearness_index);
#[rustfmt::skip]
components!("Erbs irradiance components in W/m^2.", rm_solar_erbs, rm_solar_erbs_f32, solar::decomposition::erbs, ghi, zenith, dni_extra);
#[rustfmt::skip]
scalar!("Isotropic sky diffuse irradiance in W/m^2.", rm_solar_isotropic_sky_diffuse, rm_solar_isotropic_sky_diffuse_f32, solar::transposition::isotropic_sky_diffuse, surface_tilt, dhi);
#[rustfmt::skip]
scalar!("Ground-reflected irradiance in W/m^2.", rm_solar_ground_diffuse, rm_solar_ground_diffuse_f32, solar::transposition::ground_diffuse, surface_tilt, ghi, albedo);
#[rustfmt::skip]
scalar!("Beam irradiance on a plane in W/m^2.", rm_solar_beam_component, rm_solar_beam_component_f32, solar::transposition::beam_component, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni);
#[rustfmt::skip]
scalar!("Hay-Davies sky diffuse irradiance in W/m^2.", rm_solar_hay_davies_sky_diffuse, rm_solar_hay_davies_sky_diffuse_f32, solar::transposition::hay_davies_sky_diffuse, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra);
#[rustfmt::skip]
scalar!("ASHRAE incidence modifier (a ratio).", rm_solar_ashrae_iam, rm_solar_ashrae_iam_f32, solar::iam::ashrae_iam, aoi, b0);
#[rustfmt::skip]
scalar!("Martin-Ruiz incidence modifier (a ratio).", rm_solar_martin_ruiz_iam, rm_solar_martin_ruiz_iam_f32, solar::iam::martin_ruiz_iam, aoi, a_r);
#[rustfmt::skip]
scalar!("Physical incidence modifier (a ratio).", rm_solar_physical_iam, rm_solar_physical_iam_f32, solar::iam::physical_iam, aoi, n, extinction, thickness);
#[rustfmt::skip]
scalar!("Sandia module temperature in degrees Celsius.", rm_solar_sandia_module_temperature, rm_solar_sandia_module_temperature_f32, solar::cell_temperature::sandia_module_temperature, poa_global, temp_air, wind_speed, a, b);
#[rustfmt::skip]
scalar!("Sandia cell temperature in degrees Celsius.", rm_solar_sandia_cell_temperature, rm_solar_sandia_cell_temperature_f32, solar::cell_temperature::sandia_cell_temperature, poa_global, temp_air, wind_speed, a, b, delta_t);
#[rustfmt::skip]
scalar!("Faiman temperature in degrees Celsius.", rm_solar_faiman_temperature, rm_solar_faiman_temperature_f32, solar::cell_temperature::faiman_temperature, poa_global, temp_air, wind_speed, u0, u1);
#[rustfmt::skip]
scalar!("`PVsyst` temperature in degrees Celsius.", rm_solar_pvsyst_temperature, rm_solar_pvsyst_temperature_f32, solar::cell_temperature::pvsyst_temperature, poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption);
#[rustfmt::skip]
scalar!("Delta-T (TT minus UT) in seconds.", rm_solar_delta_t, rm_solar_delta_t_f32, solar::delta_t::delta_t, year);
#[rustfmt::skip]
desoto!("De Soto single-diode parameters (A, V, ohm).", rm_solar_desoto_parameters, rm_solar_desoto_parameters_f32, solar::single_diode::desoto_parameters, s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt);
#[rustfmt::skip]
scalar!(
"Single-diode current in A at a voltage in V.", rm_solar_current_at_voltage, rm_solar_current_at_voltage_f32, solar::single_diode::current_at_voltage, v, il, i0, a, rs, rsh);
#[rustfmt::skip]
scalar!(
"Single-diode voltage in V at a current in A.", rm_solar_voltage_at_current, rm_solar_voltage_at_current_f32, solar::single_diode::voltage_at_current, i, il, i0, a, rs, rsh);
#[rustfmt::skip]
scalar!(
"Single-diode open-circuit voltage in V.", rm_solar_open_circuit_voltage, rm_solar_open_circuit_voltage_f32, solar::single_diode::open_circuit_voltage, il, i0, a, rs, rsh);
#[rustfmt::skip]
scalar!(
"Single-diode short-circuit current in A.", rm_solar_short_circuit_current, rm_solar_short_circuit_current_f32, solar::single_diode::short_circuit_current, il, i0, a, rs, rsh);
#[rustfmt::skip]
mpp!("Single-diode maximum power point (V, A, W).", rm_solar_max_power_point, rm_solar_max_power_point_f32, solar::single_diode::max_power_point, il, i0, a, rs, rsh);
/// Extract the kind from an encoded status code (unitless).
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static NUL-terminated ASCII name of an encoded status kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_error_kind_name(code: i32) -> *const c_char {
    match rm_solar_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Texts for kind 1 (`near_limit`) at input positions 0 to 15.
static NEAR_LIMIT_TEXT: [&str; 16] = [
    "near_limit at input position 0\0",
    "near_limit at input position 1\0",
    "near_limit at input position 2\0",
    "near_limit at input position 3\0",
    "near_limit at input position 4\0",
    "near_limit at input position 5\0",
    "near_limit at input position 6\0",
    "near_limit at input position 7\0",
    "near_limit at input position 8\0",
    "near_limit at input position 9\0",
    "near_limit at input position 10\0",
    "near_limit at input position 11\0",
    "near_limit at input position 12\0",
    "near_limit at input position 13\0",
    "near_limit at input position 14\0",
    "near_limit at input position 15\0",
];
/// Texts for kind 2 (`unavailable`) at input positions 0 to 15.
static UNAVAILABLE_TEXT: [&str; 16] = [
    "unavailable at input position 0\0",
    "unavailable at input position 1\0",
    "unavailable at input position 2\0",
    "unavailable at input position 3\0",
    "unavailable at input position 4\0",
    "unavailable at input position 5\0",
    "unavailable at input position 6\0",
    "unavailable at input position 7\0",
    "unavailable at input position 8\0",
    "unavailable at input position 9\0",
    "unavailable at input position 10\0",
    "unavailable at input position 11\0",
    "unavailable at input position 12\0",
    "unavailable at input position 13\0",
    "unavailable at input position 14\0",
    "unavailable at input position 15\0",
];
/// Return static NUL-terminated ASCII text for a note of the optional uncertainty header.
///
/// Note 0 is no warning. Otherwise the note is kind + 256 * (input position + 1): kind 1 is
/// `near_limit`, kind 2 is `unavailable`. Positions 0 to 15 are named; a larger position gives a
/// general text and an unknown kind or a negative note gives `unknown note`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_note_text(note: i32) -> *const c_char {
    let position = usize::try_from(note >> 8).unwrap_or(0);
    let text = match (note.max(-1) & 255, note) {
        (_, 0) => "no warning\0",
        (_, ..0) => "unknown note\0",
        (1, _) if position == 0 => "near_limit\0",
        (2, _) if position == 0 => "unavailable\0",
        (1, _) => NEAR_LIMIT_TEXT
            .get(position - 1)
            .copied()
            .unwrap_or("near_limit at a later input position\0"),
        (2, _) => UNAVAILABLE_TEXT
            .get(position - 1)
            .copied()
            .unwrap_or("unavailable at a later input position\0"),
        _ => "unknown note\0",
    };
    text.as_ptr().cast()
}
/// Find the number of a bulk function from its name (the name of the plain function).
/// Kind 1 (`invalid_input`) when no function has the name; `out` is not written then.
/// # Safety
/// `name` is a NUL-terminated string. `out` is aligned and writable for one u32.
/// `detail` is null, or aligned and valid for a write of one struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_bulk_function_id(
    name: *const c_char,
    out: *mut u32,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(bulk::id_of(name, out), detail)
}
/// Run function `function` (from `rm_solar_bulk_function_id`) on `rows` rows in f64.
/// `inputs` has one pointer for each input of the function, in order. `input_lengths` is null
/// (every input has `rows` values) or has one length for each input: `rows`, or 1 to use that
/// one value for every row. `outputs` has one pointer to `rows` results. `row_status` has
/// `rows` codes: 0 ok, 1 invalid input, 2 no value, 3 other; a row with a code that is not 0
/// has NaN. The return value is 0, or kind 1 for a call error found before a value is
/// written (unknown function, a bad length), or kind 3 for a null pointer. With `rows` 0 no
/// array is read or written.
/// # Safety
/// Each pointer is valid for the lengths above and aligned; outputs overlap no other array.
/// `detail` is null, or aligned and valid for a write of one struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_bulk_call(
    function: u32,
    rows: u64,
    inputs: *const *const f64,
    input_lengths: *const u64,
    outputs: *const *mut f64,
    row_status: *mut i32,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    let raw = bulk::Raw {
        function,
        rows,
        inputs,
        lengths: input_lengths,
        outputs,
        status: row_status,
    };
    finish(bulk::call(&raw, solar::bulk::call_batch), detail)
}
/// The f32 form of `rm_solar_bulk_call`.
/// # Safety
/// As `rm_solar_bulk_call`, with float arrays.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_bulk_call_f32(
    function: u32,
    rows: u64,
    inputs: *const *const f32,
    input_lengths: *const u64,
    outputs: *const *mut f32,
    row_status: *mut i32,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    let raw = bulk::Raw {
        function,
        rows,
        inputs,
        lengths: input_lengths,
        outputs,
        status: row_status,
    };
    finish(bulk::call(&raw, solar::bulk::call_batch_f32), detail)
}
/// Return the static NUL-terminated UTF-8 core library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_version() -> *const c_char {
    static VERSION: [u8; solar::VERSION.len() + 1] = const {
        let mut result = [0; solar::VERSION.len() + 1];
        let mut dst: &mut [u8] = &mut result;
        let mut src = solar::VERSION.as_bytes();
        while let (Some((to, rest_dst)), Some((from, rest_src))) =
            (dst.split_first_mut(), src.split_first())
        {
            *to = *from;
            dst = rest_dst;
            src = rest_src;
        }
        result
    };
    VERSION.as_ptr().cast()
}
#[rustfmt::skip]
scalar!("Ross temperature.", rm_solar_ross_temperature, rm_solar_ross_temperature_f32, solar::cell_temperature::ross_temperature, poa_global, temp_air, noct);
#[rustfmt::skip]
scalar!("Noct simple temperature.", rm_solar_noct_simple_temperature, rm_solar_noct_simple_temperature_f32, solar::cell_temperature::noct_simple_temperature, poa_global, temp_air, noct, module_efficiency, transmittance_absorptance);
#[rustfmt::skip]
scalar!("Generic linear temperature.", rm_solar_generic_linear_temperature, rm_solar_generic_linear_temperature_f32, solar::cell_temperature::generic_linear_temperature, poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance);
#[rustfmt::skip]
scalar!("Boland diffuse fraction.", rm_solar_boland_diffuse_fraction, rm_solar_boland_diffuse_fraction_f32, solar::decomposition::boland_diffuse_fraction, clearness_index, a, b);
#[rustfmt::skip]
components!("Boland.", rm_solar_boland, rm_solar_boland_f32, solar::decomposition::boland, ghi, zenith, dni_extra, a, b);
#[rustfmt::skip]
scalar!("Orgill hollands diffuse fraction.", rm_solar_orgill_hollands_diffuse_fraction, rm_solar_orgill_hollands_diffuse_fraction_f32, solar::decomposition::orgill_hollands_diffuse_fraction, clearness_index);
#[rustfmt::skip]
components!("Orgill hollands.", rm_solar_orgill_hollands, rm_solar_orgill_hollands_f32, solar::decomposition::orgill_hollands, ghi, zenith, dni_extra);
#[rustfmt::skip]
scalar!("Closure dni.", rm_solar_closure_dni, rm_solar_closure_dni_f32, solar::decomposition::closure_dni, ghi, dhi, zenith);
#[rustfmt::skip]
scalar!("Closure ghi.", rm_solar_closure_ghi, rm_solar_closure_ghi_f32, solar::decomposition::closure_ghi, dni, dhi, zenith);
#[rustfmt::skip]
scalar!("Closure dhi.", rm_solar_closure_dhi, rm_solar_closure_dhi_f32, solar::decomposition::closure_dhi, ghi, dni, zenith);
#[rustfmt::skip]
scalar!("Clearsky index.", rm_solar_clearsky_index, rm_solar_clearsky_index_f32, solar::decomposition::clearsky_index, ghi, clearsky_ghi, max_index);
#[rustfmt::skip]
scalar!("Tracker ideal rotation.", rm_solar_tracker_ideal_rotation, rm_solar_tracker_ideal_rotation_f32, solar::geometry::tracker_ideal_rotation, solar_zenith, solar_azimuth, axis_tilt, axis_azimuth);
#[rustfmt::skip]
scalar!("Profile angle.", rm_solar_profile_angle, rm_solar_profile_angle_f32, solar::geometry::profile_angle, solar_zenith, solar_azimuth, surface_azimuth);
#[rustfmt::skip]
scalar!("Masking angle.", rm_solar_masking_angle, rm_solar_masking_angle_f32, solar::geometry::masking_angle, surface_tilt, gcr, slant_height);
#[rustfmt::skip]
scalar!("Row shaded fraction.", rm_solar_row_shaded_fraction, rm_solar_row_shaded_fraction_f32, solar::geometry::row_shaded_fraction, profile_angle, surface_tilt, gcr);
#[rustfmt::skip]
scalar!("Masked sky view factor.", rm_solar_masked_sky_view_factor, rm_solar_masked_sky_view_factor_f32, solar::geometry::masked_sky_view_factor, surface_tilt, masking_angle);
/// Tracker surface angles in degrees.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmSolarSurfaceOrientation {
    /// Panel tilt in degrees.
    pub surface_tilt: f64,
    /// Panel azimuth in degrees.
    pub surface_azimuth: f64,
}
impl From<(f64, f64)> for RmSolarSurfaceOrientation {
    fn from(v: (f64, f64)) -> Self {
        Self {
            surface_tilt: v.0,
            surface_azimuth: v.1,
        }
    }
}
/// Tracker rotation, angles in degrees; nonzero backtrack enables correction.
/// # Safety
/// Nonnull `out` and `detail` must be aligned, writable and nonoverlapping.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_tracker_rotation(
    solar_zenith: f64,
    solar_azimuth: f64,
    axis_tilt: f64,
    axis_azimuth: f64,
    max_angle: f64,
    gcr: f64,
    backtrack: i32,
    out: *mut f64,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || {
                solar::geometry::tracker_rotation(
                    solar_zenith,
                    solar_azimuth,
                    axis_tilt,
                    axis_azimuth,
                    max_angle,
                    gcr,
                    backtrack != 0,
                )
            },
            &[
                "solar_zenith",
                "solar_azimuth",
                "axis_tilt",
                "axis_azimuth",
                "max_angle",
                "gcr",
                "backtrack",
            ],
            out,
            &[],
        ),
        detail,
    )
}
/// Tracker surface tilt and azimuth in degrees.
/// # Safety
/// Nonnull `out` and `detail` must be aligned, writable and nonoverlapping.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_tracker_surface(
    rotation: f64,
    axis_tilt: f64,
    axis_azimuth: f64,
    out: *mut RmSolarSurfaceOrientation,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || solar::geometry::tracker_surface(rotation, axis_tilt, axis_azimuth),
            &["rotation", "axis_tilt", "axis_azimuth"],
            out,
            &[],
        ),
        detail,
    )
}
/// Tracker surface angles in degrees.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmSolarSurfaceOrientationF32 {
    /// Panel tilt in degrees.
    pub surface_tilt: f32,
    /// Panel azimuth in degrees.
    pub surface_azimuth: f32,
}
impl From<(f32, f32)> for RmSolarSurfaceOrientationF32 {
    fn from(v: (f32, f32)) -> Self {
        Self {
            surface_tilt: v.0,
            surface_azimuth: v.1,
        }
    }
}
/// Tracker rotation, angles in degrees; nonzero backtrack enables correction.
/// # Safety
/// Nonnull `out` and `detail` must be aligned, writable and nonoverlapping.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_tracker_rotation_f32(
    solar_zenith: f32,
    solar_azimuth: f32,
    axis_tilt: f32,
    axis_azimuth: f32,
    max_angle: f32,
    gcr: f32,
    backtrack: i32,
    out: *mut f32,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || {
                solar::geometry::tracker_rotation(
                    solar_zenith,
                    solar_azimuth,
                    axis_tilt,
                    axis_azimuth,
                    max_angle,
                    gcr,
                    backtrack != 0,
                )
            },
            &[
                "solar_zenith",
                "solar_azimuth",
                "axis_tilt",
                "axis_azimuth",
                "max_angle",
                "gcr",
                "backtrack",
            ],
            out,
            &[],
        ),
        detail,
    )
}
/// Tracker surface tilt and azimuth in degrees.
/// # Safety
/// Nonnull `out` and `detail` must be aligned, writable and nonoverlapping.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_tracker_surface_f32(
    rotation: f32,
    axis_tilt: f32,
    axis_azimuth: f32,
    out: *mut RmSolarSurfaceOrientationF32,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || solar::geometry::tracker_surface(rotation, axis_tilt, axis_azimuth),
            &["rotation", "axis_tilt", "axis_azimuth"],
            out,
            &[],
        ),
        detail,
    )
}
#[rustfmt::skip]
scalar!("Schlick iam.", rm_solar_schlick_iam, rm_solar_schlick_iam_f32, solar::iam::schlick_iam, aoi);
#[rustfmt::skip]
scalar!("Hour angle.", rm_solar_hour_angle, rm_solar_hour_angle_f32, solar::position::hour_angle, hours_ut, longitude, equation_of_time);
#[rustfmt::skip]
scalar!("Sunset hour angle.", rm_solar_sunset_hour_angle, rm_solar_sunset_hour_angle_f32, solar::position::sunset_hour_angle, latitude, declination);
#[rustfmt::skip]
scalar!("Daily extraterrestrial horizontal.", rm_solar_daily_extraterrestrial_horizontal, rm_solar_daily_extraterrestrial_horizontal_f32, solar::position::daily_extraterrestrial_horizontal, latitude, declination, dni_extra);
#[rustfmt::skip]
scalar!("Reindl sky diffuse.", rm_solar_reindl_sky_diffuse, rm_solar_reindl_sky_diffuse_f32, solar::transposition::reindl_sky_diffuse, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, ghi, dhi, dni_extra);
#[rustfmt::skip]
scalar!("Perez sky diffuse.", rm_solar_perez_sky_diffuse, rm_solar_perez_sky_diffuse_f32, solar::transposition::perez_sky_diffuse, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute);
#[rustfmt::skip]
perez_components!("Perez components in W/m^2.", rm_solar_perez_components, rm_solar_perez_components_f32, solar::transposition::perez_components, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute);
#[rustfmt::skip]
scalar!("Klucher sky diffuse.", rm_solar_klucher_sky_diffuse, rm_solar_klucher_sky_diffuse_f32, solar::transposition::klucher_sky_diffuse, surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi);
#[rustfmt::skip]
scalar!("King sky diffuse.", rm_solar_king_sky_diffuse, rm_solar_king_sky_diffuse_f32, solar::transposition::king_sky_diffuse, surface_tilt, solar_zenith, ghi, dhi);
c_struct!(RmSolarPerezParts, PerezComponents<T>, _;
    isotropic: T => "Isotropic part in W/m².", circumsolar: T => "Circumsolar part in W/m².", horizon: T => "Horizon-brightening part in W/m².",
);
c_struct!(RmSolarSunTimes, SunTimes, _;
    transit: f64 => "Transit UT day fraction.", sunrise: f64 => "Sunrise UT day fraction.", sunset: f64 => "Sunset UT day fraction.",
);
/// Sunrise, transit and sunset as UT day fractions.
/// # Safety
/// Nonnull site is readable; nonnull out and detail are writable, aligned and nonoverlapping.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_sun_rise_transit_set(
    jd_0h_ut: f64,
    delta_t: f64,
    site: *const RmSolarSite,
    out: *mut RmSolarSunTimes,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || {
                // SAFETY: caller provides initialized storage; run checked null.
                let site = unsafe { *site };
                solar::position::sun_rise_transit_set(jd_0h_ut, delta_t, &site.into())
            },
            &["jd_0h_ut", "delta_t", "site"],
            out,
            &[(2, site.is_null())],
        ),
        detail,
    )
}
/// Analytic solar angles in degrees.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmSolarAnalyticPosition {
    /// Zenith in degrees.
    pub zenith: f64,
    /// Azimuth east of north in degrees.
    pub azimuth: f64,
}
impl From<(f64, f64)> for RmSolarAnalyticPosition {
    fn from(v: (f64, f64)) -> Self {
        Self {
            zenith: v.0,
            azimuth: v.1,
        }
    }
}
/// Analytic solar position in degrees.
/// # Safety
/// Nonnull out and detail must be aligned, writable and nonoverlapping.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_analytic_sun_position(
    latitude: f64,
    declination: f64,
    hour_angle: f64,
    out: *mut RmSolarAnalyticPosition,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || solar::position::analytic_sun_position(latitude, declination, hour_angle),
            &["latitude", "declination", "hour_angle"],
            out,
            &[],
        ),
        detail,
    )
}
/// Polynomial IAM from exactly six coefficients.
/// # Safety
/// Nonnull b points to six initialized values; out and detail are writable and nonoverlapping.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_sapm_iam(
    aoi: f64,
    b: *const f64,
    out: *mut f64,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || {
                // SAFETY: caller provides six readable values; run checked null.
                let b = unsafe { &*b.cast::<[f64; 6]>() };
                solar::iam::sapm_iam(aoi, b)
            },
            &["aoi", "b"],
            out,
            &[(1, b.is_null())],
        ),
        detail,
    )
}
/// Table IAM with separate lengths for angles and values.
/// # Safety
/// Nonnull input arrays are initialized, aligned and readable for their counts, within `isize::MAX` bytes.
/// Nonnull out and detail are writable and nonoverlapping with each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_table_iam(
    aoi: f64,
    angles: *const f64,
    angles_len: u32,
    values: *const f64,
    values_len: u32,
    out: *mut f64,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || {
                let na = usize::try_from(angles_len).map_err(|_| Error::InvalidInput {
                    name: "angles",
                    reason: "length exceeds address space",
                })?;
                let nv = usize::try_from(values_len).map_err(|_| Error::InvalidInput {
                    name: "values",
                    reason: "length exceeds address space",
                })?;
                // SAFETY: caller provides readable arrays of the stated lengths; run checked null.
                let angles = unsafe { core::slice::from_raw_parts(angles, na) };
                // SAFETY: caller provides readable values of length nv; run checked null.
                let values = unsafe { core::slice::from_raw_parts(values, nv) };
                solar::iam::table_iam(aoi, angles, values)
            },
            &["aoi", "angles", "angles_len", "values", "values_len"],
            out,
            &[(1, angles.is_null()), (3, values.is_null())],
        ),
        detail,
    )
}
/// Analytic solar angles in degrees.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmSolarAnalyticPositionF32 {
    /// Zenith in degrees.
    pub zenith: f32,
    /// Azimuth east of north in degrees.
    pub azimuth: f32,
}
impl From<(f32, f32)> for RmSolarAnalyticPositionF32 {
    fn from(v: (f32, f32)) -> Self {
        Self {
            zenith: v.0,
            azimuth: v.1,
        }
    }
}
/// Analytic solar position in degrees.
/// # Safety
/// Nonnull out and detail must be aligned, writable and nonoverlapping.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_analytic_sun_position_f32(
    latitude: f32,
    declination: f32,
    hour_angle: f32,
    out: *mut RmSolarAnalyticPositionF32,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || solar::position::analytic_sun_position(latitude, declination, hour_angle),
            &["latitude", "declination", "hour_angle"],
            out,
            &[],
        ),
        detail,
    )
}
/// Polynomial IAM from exactly six coefficients.
/// # Safety
/// Nonnull b points to six initialized values; out and detail are writable and nonoverlapping.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_sapm_iam_f32(
    aoi: f32,
    b: *const f32,
    out: *mut f32,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || {
                // SAFETY: caller provides six readable values; run checked null.
                let b = unsafe { &*b.cast::<[f32; 6]>() };
                solar::iam::sapm_iam(aoi, b)
            },
            &["aoi", "b"],
            out,
            &[(1, b.is_null())],
        ),
        detail,
    )
}
/// Table IAM with separate lengths for angles and values.
/// # Safety
/// Nonnull input arrays are initialized, aligned and readable for their counts, within `isize::MAX` bytes.
/// Nonnull out and detail are writable and nonoverlapping with each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_table_iam_f32(
    aoi: f32,
    angles: *const f32,
    angles_len: u32,
    values: *const f32,
    values_len: u32,
    out: *mut f32,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(
        run(
            || {
                let na = usize::try_from(angles_len).map_err(|_| Error::InvalidInput {
                    name: "angles",
                    reason: "length exceeds address space",
                })?;
                let nv = usize::try_from(values_len).map_err(|_| Error::InvalidInput {
                    name: "values",
                    reason: "length exceeds address space",
                })?;
                // SAFETY: caller provides readable arrays of the stated lengths; run checked null.
                let angles = unsafe { core::slice::from_raw_parts(angles, na) };
                // SAFETY: caller provides readable values of length nv; run checked null.
                let values = unsafe { core::slice::from_raw_parts(values, nv) };
                solar::iam::table_iam(aoi, angles, values)
            },
            &["aoi", "angles", "angles_len", "values", "values_len"],
            out,
            &[(1, angles.is_null()), (3, values.is_null())],
        ),
        detail,
    )
}
/// Run a bulk function in f64 with optional statistics. `stats` is null (none, the bits of
/// `rm_solar_bulk_call`) or a `rm_solar_bulk_stats` whose first field is its own size. `outputs`
/// may be null, or point to a null result: only the statistics are then wanted. `row_status`
/// has `rows` codes. The statistics describe the results of the formula, not the uncertainty
/// of the inputs; a failed row is counted and left out. An unknown size gives kind 1 and
/// nothing is written. Statistics need the std feature.
/// # Safety
/// As `rm_solar_bulk_call`; `stats` is null or valid for reads and writes of its size, and its
/// arrays are valid for the counts that it gives. `detail` is null or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_bulk_call_stats(
    function: u32,
    rows: u64,
    inputs: *const *const f64,
    input_lengths: *const u64,
    outputs: *const *mut f64,
    row_status: *mut i32,
    stats: *mut RmSolarBulkStats,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    let raw = bulk::Raw {
        function,
        rows,
        inputs,
        lengths: input_lengths,
        outputs,
        status: row_status,
    };
    finish(
        bulk::call_stats(&raw, stats, solar::bulk::call_batch_stats),
        detail,
    )
}
/// The f32 form of `rm_solar_bulk_call_stats`.
/// # Safety
/// As `rm_solar_bulk_call_stats`, with float arrays.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_bulk_call_stats_f32(
    function: u32,
    rows: u64,
    inputs: *const *const f32,
    input_lengths: *const u64,
    outputs: *const *mut f32,
    row_status: *mut i32,
    stats: *mut RmSolarBulkStats,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    let raw = bulk::Raw {
        function,
        rows,
        inputs,
        lengths: input_lengths,
        outputs,
        status: row_status,
    };
    finish(
        bulk::call_stats(&raw, stats, solar::bulk::call_batch_stats_f32),
        detail,
    )
}
/// Merge `src` into `dst`: counts add, and the smallest and largest keep their row. Both must
/// have the same parts, limits, histogram bins and edges, and group count; otherwise kind 1 and
/// `dst` is not changed. A size that is not known gives kind 1. `dst` and `src` are distinct.
/// # Safety
/// Both are valid statistics structures with valid arrays. `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_bulk_stats_merge(
    dst: *mut RmSolarBulkStats,
    src: *const RmSolarBulkStats,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    finish(bulk::merge(dst, src), detail)
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem, ptr};
    // Each call has one unsafe operation; arguments are null or point to initialized locals.
    macro_rules! call {
        ($f:expr) => {{
            // SAFETY: tests provide null pointers or correctly aligned, live input/output locals.
            unsafe { $f }
        }};
    }
    macro_rules! check {
        ($($actual:expr => $expected:expr;)*) => { $(assert_eq!($actual, $expected);)* };
    }
    macro_rules! cases {
        ($pattern:pat in $cases:expr; $body:block) => { for $pattern in $cases $body };
        (@site) => { RmSolarSite { latitude: 39.742_476, longitude: -105.1786, elevation: 1830.14,
            pressure: 820.0, temperature: 11.0, atmospheric_refraction: 0.5667 } };
    }
    macro_rules! bits {
        ($c:ident; $($field:ident),+) => {
            impl $c { fn bits(self) -> [u64; [$(stringify!($field)),+].len()] { [$(self.$field.to_bits()),+] } }
        };
    }
    bits!(RmSolarGeocentric; heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time);
    bits!(RmSolarTopocentric; hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth);
    #[test]
    fn time_and_spa_match_core_bits() {
        let mut jd = 0.0;
        let day = 17.0 + 70_230.0 / 86_400.0;
        check! {
            call!(rm_solar_julian_day(2000, 1, 1.5, &raw mut jd, ptr::null_mut())) => 0;
            jd.to_bits() => 2_451_545.0_f64.to_bits();
            call!(rm_solar_unix_to_julian_day(0.0, &raw mut jd, ptr::null_mut())) => 0;
            jd.to_bits() => 2_440_587.5_f64.to_bits();
            call!(rm_solar_julian_day(2003, 10, day, &raw mut jd, ptr::null_mut())) => 0;
            jd.to_bits() => solar::julian_day(2003, 10, day).unwrap().to_bits();
        }
        let s = cases!(@site);
        let mut g = RmSolarGeocentric::default();
        let mut t = RmSolarTopocentric::default();
        let mut p = t;
        let core_g = solar::spa_geocentric(jd, 67.0).unwrap();
        check! {
            call!(rm_solar_spa_geocentric(jd, 67.0, &raw mut g, ptr::null_mut())) => 0;
            call!(rm_solar_spa_topocentric(&raw const g, &raw const s, &raw mut t, ptr::null_mut())) => 0;
            call!(rm_solar_solar_position(jd, 67.0, &raw const s, &raw mut p, ptr::null_mut())) => 0;
            g.bits() => RmSolarGeocentric::from(core_g).bits();
            t.bits() => RmSolarTopocentric::from(solar::spa_topocentric(&core_g, &s.into()).unwrap()).bits();
            p.bits() => RmSolarTopocentric::from(solar::solar_position(jd, 67.0, &s.into()).unwrap()).bits();
        }
    }
    #[test]
    fn errors_preserve_outputs_and_identify_arguments() {
        let mut jd = 42.0;
        cases! { (y, m, d, code) in [ (-2001, 1, 1.0, 257), (2000, 0, 1.0, 513), (2000, 1, f64::NAN, 769), ]; {
            check! {
                call!(rm_solar_julian_day(y, m, d, &raw mut jd, ptr::null_mut())) => code;
                jd.to_bits() => 42.0_f64.to_bits();
            }
        }}
        let s = cases!(@site);
        let mut out = RmSolarTopocentric {
            zenith: 42.0,
            ..RmSolarTopocentric::default()
        };
        let marker = out;
        cases! { (jd, latitude, refraction, code) in [ (f64::NAN, s.latitude, s.atmospheric_refraction, 257), (2_451_545.0, f64::NAN, s.atmospheric_refraction, 769), (2_451_545.0, s.latitude, f64::NAN, 769), ]; {
            let bad = RmSolarSite { latitude, atmospheric_refraction: refraction, ..s };
            check! {
                call!(rm_solar_solar_position(jd, 67.0, &raw const bad, &raw mut out, ptr::null_mut())) => code;
                out => marker;
            }
        }}
        let mut g = RmSolarGeocentric::from(solar::spa_geocentric(2_451_545.0, 67.0).unwrap());
        cases! { code in [257, 513]; {
            g.right_ascension = if code == 257 { f64::NAN } else { 0.0 };
            let bad = RmSolarSite { pressure: if code == 513 { f64::NAN } else { 820.0 }, ..s };
            check! {
                call!(rm_solar_spa_topocentric(&raw const g, &raw const bad, &raw mut out, ptr::null_mut())) => code;
                out => marker;
            }
        }}
        check! {
            call!(rm_solar_solar_position(0.0, 0.0, ptr::null(), &raw mut out, ptr::null_mut())) => 771;
            call!(rm_solar_solar_position(0.0, 0.0, &raw const s, ptr::null_mut(), ptr::null_mut())) => 1027;
            call!(rm_solar_spa_topocentric(ptr::null(), &raw const s, &raw mut out, ptr::null_mut())) => 259;
            call!(rm_solar_spa_topocentric(ptr::null(), ptr::null(), ptr::null_mut(), ptr::null_mut())) => 259;
            out => marker;
            error_code(&Error::NoValue { reason: "test" }, &[]) => 2;
            error_code(&Error::InvalidInput { name: "other", reason: "test" }, &["jd"]) => 1;
        }
    }
    #[test]
    fn status_names_version_and_layouts() {
        cases! { (code, text) in [ (0, "ok"), (1, "invalid_input"), (2, "no_value"), (3, "null_pointer"), (4, "panic"), (5, "unknown_error"), (99, "unknown"), ]; {
            check! { call!(CStr::from_ptr(rm_solar_error_kind_name(code))).to_str().unwrap() => text; }
        }}
        check! {
            rm_solar_error_kind(1027) => 3;
            call!(CStr::from_ptr(rm_solar_version())).to_str().unwrap() => solar::VERSION;
            (size_of::<RmSolarSite>(), mem::offset_of!(RmSolarSite, atmospheric_refraction)) => (48, 40);
            (size_of::<RmSolarGeocentric>(), mem::offset_of!(RmSolarGeocentric, right_ascension), mem::offset_of!(RmSolarGeocentric, declination), mem::offset_of!(RmSolarGeocentric, equation_of_time)) => (88, 64, 72, 80);
            (size_of::<RmSolarTopocentric>(), mem::offset_of!(RmSolarTopocentric, zenith), mem::offset_of!(RmSolarTopocentric, azimuth)) => (56, 40, 48);
            (size_of::<RmSolarComponents<f64>>(), mem::offset_of!(RmSolarComponents<f64>, dhi)) => (24, 16);
            (size_of::<RmSolarComponents<f32>>(), mem::offset_of!(RmSolarComponents<f32>, dhi)) => (12, 8);
        }
    }

    fn dirty() -> RmSolarErrorDetail {
        RmSolarErrorDetail {
            code: -1,
            set: 99,
            field: [0x7f; 32],
            reason: [0x7f; 128],
            ..zero_detail()
        }
    }
    fn text(buf: &[c_char]) -> &str {
        // SAFETY: every buffer in these tests holds a NUL within its length.
        unsafe { CStr::from_ptr(buf.as_ptr()) }.to_str().unwrap()
    }
    fn zero_after(buf: &[c_char]) -> bool {
        let n = text(buf).len();
        buf.iter().skip(n).all(|&c| c == 0)
    }
    fn expect(d: &RmSolarErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(
            (d.code, d.set, text(&d.field), text(&d.reason)),
            (code, 0, field, reason)
        );
        assert!(zero_after(&d.field) && zero_after(&d.reason));
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
    }
    #[test]
    fn detail_layout() {
        check! {
            size_of::<RmSolarErrorDetail>() => 208;
            (mem::offset_of!(RmSolarErrorDetail, code), mem::offset_of!(RmSolarErrorDetail, set), mem::offset_of!(RmSolarErrorDetail, expected), mem::offset_of!(RmSolarErrorDetail, found), mem::offset_of!(RmSolarErrorDetail, index)) => (0, 4, 8, 16, 24);
            (mem::offset_of!(RmSolarErrorDetail, expected_value), mem::offset_of!(RmSolarErrorDetail, found_value), mem::offset_of!(RmSolarErrorDetail, field), mem::offset_of!(RmSolarErrorDetail, reason)) => (32, 40, 48, 80);
        }
    }
    #[test]
    fn details_of_failed_calls_and_null_detail() {
        let s = cases!(@site);
        let g = RmSolarGeocentric::from(solar::spa_geocentric(2_451_545.0, 67.0).unwrap());
        let mut jd = 42.0;
        let mut out = RmSolarTopocentric {
            zenith: 42.0,
            ..RmSolarTopocentric::default()
        };
        let marker = out;
        let nan_lat = RmSolarSite {
            latitude: f64::NAN,
            ..s
        };
        let nan_p = RmSolarSite {
            pressure: f64::NAN,
            ..s
        };
        let mut d = dirty();
        check! { call!(rm_solar_julian_day(-2001, 1, 1.0, &raw mut jd, &raw mut d)) => 257; }
        expect(&d, 257, "year", "must be in [-2000, 6000]");
        d = dirty();
        check! { call!(rm_solar_julian_day(2000, 0, 1.0, &raw mut jd, &raw mut d)) => 513; }
        expect(&d, 513, "month", "must be in [1, 12]");
        d = dirty();
        check! { call!(rm_solar_solar_position(2_451_545.0, 67.0, &raw const nan_lat, &raw mut out, &raw mut d)) => 769; }
        expect(
            &d,
            769,
            "latitude",
            "must be finite and in its stated interval",
        );
        d = dirty();
        check! { call!(rm_solar_spa_topocentric(&raw const g, &raw const nan_p, &raw mut out, &raw mut d)) => 513; }
        expect(&d, 513, "pressure", "must be finite and greater than 0");
        d = dirty();
        check! { call!(rm_solar_solar_position(0.0, 0.0, ptr::null(), &raw mut out, &raw mut d)) => 771; }
        expect(&d, 771, "site", "the pointer is null");
        d = dirty();
        check! { call!(rm_solar_julian_day(2000, 1, 1.0, ptr::null_mut(), &raw mut d)) => 1027; }
        expect(&d, 1027, "out", "the pointer is null");
        check! {
            call!(rm_solar_julian_day(-2001, 1, 1.0, &raw mut jd, ptr::null_mut())) => 257;
            call!(rm_solar_solar_position(2_451_545.0, 67.0, &raw const nan_lat, &raw mut out, ptr::null_mut())) => 769;
            call!(rm_solar_solar_position(0.0, 0.0, ptr::null(), &raw mut out, ptr::null_mut())) => 771;
            call!(rm_solar_julian_day(2000, 1, 1.0, ptr::null_mut(), ptr::null_mut())) => 1027;
            jd.to_bits() => 42.0_f64.to_bits();
            out => marker;
        }
        // A success clears an earlier error.
        d = dirty();
        check! { call!(rm_solar_solar_position(2_451_545.0, 67.0, &raw const s, &raw mut out, &raw mut d)) => 0; }
        assert_eq!(d, zero_detail());
    }
    #[test]
    fn fault_of_core_errors() {
        let f = fault_of(
            &Error::NoValue {
                reason: "the result is not a finite value of the type",
            },
            &[],
        );
        let d = f.detail();
        expect(&d, 2, "", "the result is not a finite value of the type");
        let f = fault_of(
            &Error::InvalidInput {
                name: "latitude",
                reason: "r",
            },
            &["jd", "delta_t", "site", "out"],
        );
        expect(&f.detail(), 769, "latitude", "r");
    }
    #[test]
    fn text_copy_cuts_at_boundaries() {
        let two = format!("{}é{}", "a".repeat(30), "b".repeat(8));
        cases! { (t, len) in [ ("a".repeat(31), 31), ("a".repeat(32), 31), ("a".repeat(40), 31), (two, 30), ]; {
            let mut buf = [0; 32];
            copy_text(&t, &mut buf);
            assert_eq!(text(&buf).len(), len);
            assert!(zero_after(&buf));
        }}
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_fills_detail() {
        let mut out = 0.0_f64;
        let r = run(
            || -> Result<f64, Error> { panic!("test") },
            &["a"],
            &raw mut out,
            &[],
        );
        let mut d = dirty();
        check! { finish(r, &raw mut d) => 4; }
        expect(&d, 4, "", "the library had an internal error");
    }
    #[test]
    fn threads_use_own_structs() {
        let handles: Vec<_> = (0..4)
            .map(|i| {
                std::thread::spawn(move || {
                    let mut jd = 0.0;
                    let mut d = dirty();
                    let (code, field) = if i % 2 == 0 {
                        (
                            call!(rm_solar_julian_day(-2001, 1, 1.0, &raw mut jd, &raw mut d)),
                            "year",
                        )
                    } else {
                        (
                            call!(rm_solar_julian_day(2000, 0, 1.0, &raw mut jd, &raw mut d)),
                            "month",
                        )
                    };
                    (code == d.code, text(&d.field) == field)
                })
            })
            .collect();
        for h in handles {
            assert_eq!(h.join().unwrap(), (true, true));
        }
    }

    // Given fixture inputs and a second point, every C result must match the core bits.
    macro_rules! generic_tests {
        ($bits:ident, $edges:ident, $t:ty, ($air:ident, $absolute:ident, $hay:ident, $pvsyst:ident, $erbs:ident, $ineichen:ident, $haurwitz:ident); $( $kind:ident, $c:ident, $core:path, ($($arg:ident),+), [$($first:expr),+], [$($second:expr),+]; )+) => {
            #[test]
            fn $bits() {
                $(
                    let inputs: [[$t; [$(stringify!($arg)),+].len()]; 2] = [[$(<$t as solar::Float>::from_f64($first)),+], [$(<$t as solar::Float>::from_f64($second)),+]];
                    for [$($arg),+] in inputs {
                        let mut out = generic_tests!(@default $kind, $t);
                        let expected = $core($($arg),+).unwrap();
                        check! {
                            call!($c($($arg),+, &raw mut out, ptr::null_mut())) => 0;
                            generic_tests!(@bits $kind, out) => generic_tests!(@bits $kind, expected);
                        }
                    }
                )+
            }
            #[test]
            fn $edges() {
                generic_tests!(@edges $t, ($air, $absolute, $hay, $pvsyst, $erbs, $ineichen, $haurwitz));
            }
        };
        (@default scalar, $t:ty) => { <$t>::default() };
        (@default components, $t:ty) => { RmSolarComponents::<$t>::default() };
        (@bits scalar, $v:ident) => { $v.to_bits() };
        (@bits components, $v:ident) => { [$v.ghi.to_bits(), $v.dni.to_bits(), $v.dhi.to_bits()] };
        (@dirty) => {
            RmSolarErrorDetail { expected: 7, found: 8, index: 9,
                expected_value: 10.0, found_value: 11.0, ..dirty() }
        };
        (@edges $t:ty, ($air:ident, $absolute:ident, $hay:ident, $pvsyst:ident, $erbs:ident, $ineichen:ident, $haurwitz:ident)) => {
            // The same edge cases cover both C precisions.
            let mut out: $t = 42.0;
            let mut components = RmSolarComponents { ghi: <$t>::from(42_u8), dni: <$t>::from(43_u8), dhi: <$t>::from(44_u8) };
            let marker = components;
            check! {
                call!($air(<$t>::NAN, &raw mut out, ptr::null_mut())) => 257;
                call!($air(90.5, &raw mut out, ptr::null_mut())) => 2;
                call!($absolute(2.0, <$t>::NAN, &raw mut out, ptr::null_mut())) => 513;
                call!($hay(30.0, 180.0, 40.0, 180.0, 800.0, 120.0, <$t>::NAN, &raw mut out, ptr::null_mut())) => 1793;
                call!($pvsyst(800.0, 25.0, 1.0, 29.0, 0.0, 0.2, <$t>::NAN, &raw mut out, ptr::null_mut())) => 1793;
                call!($erbs(<$t>::NAN, 40.0, 1361.0, &raw mut components, ptr::null_mut())) => 257;
                out.to_bits() => (<$t>::from(42_u8)).to_bits();
                components => marker;
                call!($air(40.0, ptr::null_mut(), ptr::null_mut())) => 515;
                call!($hay(30.0, 180.0, 40.0, 180.0, 800.0, 120.0, 1361.0, ptr::null_mut(), ptr::null_mut())) => 2051;
                call!($ineichen(40.0, 1.5, 3.0, 0.0, 1361.0, ptr::null_mut(), ptr::null_mut())) => 1539;
            }
            let mut d = generic_tests!(@dirty);
            check! { call!($air(90.5, &raw mut out, &raw mut d)) => 2; }
            expect(&d, 2, "", "the zenith angle is above 90 degrees");
            d = generic_tests!(@dirty);
            check! { call!($hay(30.0, 180.0, 40.0, 180.0, 800.0, 120.0, <$t>::NAN, &raw mut out, &raw mut d)) => 1793; }
            expect(&d, 1793, "dni_extra", "must be finite and greater than 0");
            d = generic_tests!(@dirty);
            check! { call!($ineichen(40.0, 1.5, 3.0, 0.0, 1361.0, ptr::null_mut(), &raw mut d)) => 1539; }
            expect(&d, 1539, "out", "the pointer is null");
            assert_eq!((d.expected_value, d.found_value), (0.0, 0.0));
            check! { out.to_bits() => (<$t>::from(42_u8)).to_bits(); components => marker; }
            check! {
                call!($haurwitz(90.0, &raw mut out, ptr::null_mut())) => 0;
                out.to_bits() => (<$t>::from(0_u8)).to_bits();
                call!($absolute(2.0, 101_325.0, &raw mut out, ptr::null_mut())) => 0;
                out.to_bits() => (<$t>::from(2_u8)).to_bits();
                call!($ineichen(90.0, 1.0, 3.0, 0.0, 1361.0, &raw mut components, ptr::null_mut())) => 0;
                generic_tests!(@bits components, components) => [(<$t>::from(0_u8)).to_bits(); 3];
            }
            d = generic_tests!(@dirty);
            check! { call!($air(40.0, &raw mut out, &raw mut d)) => 0; d => zero_detail(); }
        };
    }
    generic_tests! { generic_bits_f64, generic_edges_f64, f64, (rm_solar_relative_air_mass, rm_solar_absolute_air_mass, rm_solar_hay_davies_sky_diffuse, rm_solar_pvsyst_temperature, rm_solar_erbs, rm_solar_ineichen_perez, rm_solar_haurwitz_ghi);
        scalar, rm_solar_cos_angle_of_incidence, solar::geometry::cos_angle_of_incidence, (surface_tilt, surface_azimuth, solar_zenith, solar_azimuth), [0.0, 180.0, 0.0, 0.0], [25.0, 170.0, 45.0, 190.0];
        scalar, rm_solar_relative_air_mass, solar::geometry::relative_air_mass, (zenith), [0.0], [60.0];
        scalar, rm_solar_absolute_air_mass, solar::geometry::absolute_air_mass, (relative_air_mass, pressure), [1.0, 101_325.0], [2.0, 90_000.0];
        scalar, rm_solar_extraterrestrial_irradiance, solar::geometry::extraterrestrial_irradiance, (day_of_year, solar_constant), [1.0, 1361.0], [180.0, 1361.0];
        scalar, rm_solar_haurwitz_ghi, solar::clearsky::haurwitz_ghi, (zenith), [0.0], [45.0];
        components, rm_solar_ineichen_perez, solar::clearsky::ineichen_perez, (zenith, air_mass, linke_turbidity, altitude, dni_extra), [0.0, 0.999_711_991_855_838_1, 1.0, 0.0, 1367.0], [40.0, 1.5, 3.0, 500.0, 1361.0];
        scalar, rm_solar_clearness_index, solar::decomposition::clearness_index, (ghi, zenith, dni_extra), [0.0, 0.0, 1367.0], [700.0, 40.0, 1361.0];
        scalar, rm_solar_erbs_diffuse_fraction, solar::decomposition::erbs_diffuse_fraction, (clearness_index), [0.0], [0.65];
        scalar, rm_solar_airmass_kasten1966, solar::decomposition::airmass_kasten1966, (zenith), [0.0], [60.0];
        scalar, rm_solar_disc_kn, solar::decomposition::disc_kn, (kt, airmass), [0.0, 1.0], [0.5, 2.0];
        scalar, rm_solar_disc, solar::decomposition::disc, (ghi, zenith, i0_normal, airmass_absolute), [0.0, 0.0, 1367.0, 1.0], [700.0, 40.0, 1361.0, 1.5];
        components, rm_solar_erbs, solar::decomposition::erbs, (ghi, zenith, dni_extra), [10.0, 0.0, 1367.0], [700.0, 40.0, 1361.0];
        scalar, rm_solar_isotropic_sky_diffuse, solar::transposition::isotropic_sky_diffuse, (surface_tilt, dhi), [0.0, 0.0], [40.0, 150.0];
        scalar, rm_solar_ground_diffuse, solar::transposition::ground_diffuse, (surface_tilt, ghi, albedo), [0.0, 0.0, 0.2], [40.0, 850.0, 0.25];
        scalar, rm_solar_beam_component, solar::transposition::beam_component, (surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni), [0.0, 180.0, 0.0, 90.0, 0.0], [25.0, 170.0, 45.0, 190.0, 800.0];
        scalar, rm_solar_hay_davies_sky_diffuse, solar::transposition::hay_davies_sky_diffuse, (surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra), [0.0, 180.0, 10.0, 120.0, 0.0, 100.0, 1367.0], [25.0, 170.0, 45.0, 190.0, 800.0, 150.0, 1361.0];
        scalar, rm_solar_ashrae_iam, solar::iam::ashrae_iam, (aoi, b0), [0.0, 0.05], [55.0, 0.05];
        scalar, rm_solar_martin_ruiz_iam, solar::iam::martin_ruiz_iam, (aoi, a_r), [0.0, 0.16], [55.0, 0.16];
        scalar, rm_solar_physical_iam, solar::iam::physical_iam, (aoi, n, extinction, thickness), [0.0, 1.526, 4.0, 0.002], [55.0, 1.526, 4.0, 0.002];
        scalar, rm_solar_sandia_module_temperature, solar::cell_temperature::sandia_module_temperature, (poa_global, temp_air, wind_speed, a, b), [0.0, -20.0, 0.0, -3.47, -0.0594], [850.0, 25.0, 2.0, -3.47, -0.0594];
        scalar, rm_solar_sandia_cell_temperature, solar::cell_temperature::sandia_cell_temperature, (poa_global, temp_air, wind_speed, a, b, delta_t), [0.0, -20.0, 0.0, -3.56, -0.075, 3.0], [850.0, 25.0, 2.0, -3.47, -0.0594, 3.0];
        scalar, rm_solar_faiman_temperature, solar::cell_temperature::faiman_temperature, (poa_global, temp_air, wind_speed, u0, u1), [0.0, -20.0, 0.0, 25.0, 6.84], [850.0, 25.0, 2.0, 25.0, 6.84];
        scalar, rm_solar_pvsyst_temperature, solar::cell_temperature::pvsyst_temperature, (poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption), [0.0, -20.0, 0.0, 29.0, 0.0, 0.1, 0.9], [850.0, 25.0, 2.0, 29.0, 1.0, 0.2, 0.9];
        scalar, rm_solar_delta_t, solar::delta_t::delta_t, (year), [-2000.0], [2024.5];
    }
    generic_tests! { generic_bits_f32, generic_edges_f32, f32, (rm_solar_relative_air_mass_f32, rm_solar_absolute_air_mass_f32, rm_solar_hay_davies_sky_diffuse_f32, rm_solar_pvsyst_temperature_f32, rm_solar_erbs_f32, rm_solar_ineichen_perez_f32, rm_solar_haurwitz_ghi_f32);
        scalar, rm_solar_cos_angle_of_incidence_f32, solar::geometry::cos_angle_of_incidence, (surface_tilt, surface_azimuth, solar_zenith, solar_azimuth), [0.0, 180.0, 0.0, 0.0], [25.0, 170.0, 45.0, 190.0];
        scalar, rm_solar_relative_air_mass_f32, solar::geometry::relative_air_mass, (zenith), [0.0], [60.0];
        scalar, rm_solar_absolute_air_mass_f32, solar::geometry::absolute_air_mass, (relative_air_mass, pressure), [1.0, 101_325.0], [2.0, 90_000.0];
        scalar, rm_solar_extraterrestrial_irradiance_f32, solar::geometry::extraterrestrial_irradiance, (day_of_year, solar_constant), [1.0, 1361.0], [180.0, 1361.0];
        scalar, rm_solar_haurwitz_ghi_f32, solar::clearsky::haurwitz_ghi, (zenith), [0.0], [45.0];
        components, rm_solar_ineichen_perez_f32, solar::clearsky::ineichen_perez, (zenith, air_mass, linke_turbidity, altitude, dni_extra), [0.0, 0.999_711_991_855_838_1, 1.0, 0.0, 1367.0], [40.0, 1.5, 3.0, 500.0, 1361.0];
        scalar, rm_solar_clearness_index_f32, solar::decomposition::clearness_index, (ghi, zenith, dni_extra), [0.0, 0.0, 1367.0], [700.0, 40.0, 1361.0];
        scalar, rm_solar_erbs_diffuse_fraction_f32, solar::decomposition::erbs_diffuse_fraction, (clearness_index), [0.0], [0.65];
        scalar, rm_solar_airmass_kasten1966_f32, solar::decomposition::airmass_kasten1966, (zenith), [0.0], [60.0];
        scalar, rm_solar_disc_kn_f32, solar::decomposition::disc_kn, (kt, airmass), [0.0, 1.0], [0.5, 2.0];
        scalar, rm_solar_disc_f32, solar::decomposition::disc, (ghi, zenith, i0_normal, airmass_absolute), [0.0, 0.0, 1367.0, 1.0], [700.0, 40.0, 1361.0, 1.5];
        components, rm_solar_erbs_f32, solar::decomposition::erbs, (ghi, zenith, dni_extra), [10.0, 0.0, 1367.0], [700.0, 40.0, 1361.0];
        scalar, rm_solar_isotropic_sky_diffuse_f32, solar::transposition::isotropic_sky_diffuse, (surface_tilt, dhi), [0.0, 0.0], [40.0, 150.0];
        scalar, rm_solar_ground_diffuse_f32, solar::transposition::ground_diffuse, (surface_tilt, ghi, albedo), [0.0, 0.0, 0.2], [40.0, 850.0, 0.25];
        scalar, rm_solar_beam_component_f32, solar::transposition::beam_component, (surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni), [0.0, 180.0, 0.0, 90.0, 0.0], [25.0, 170.0, 45.0, 190.0, 800.0];
        scalar, rm_solar_hay_davies_sky_diffuse_f32, solar::transposition::hay_davies_sky_diffuse, (surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra), [0.0, 180.0, 10.0, 120.0, 0.0, 100.0, 1367.0], [25.0, 170.0, 45.0, 190.0, 800.0, 150.0, 1361.0];
        scalar, rm_solar_ashrae_iam_f32, solar::iam::ashrae_iam, (aoi, b0), [0.0, 0.05], [55.0, 0.05];
        scalar, rm_solar_martin_ruiz_iam_f32, solar::iam::martin_ruiz_iam, (aoi, a_r), [0.0, 0.16], [55.0, 0.16];
        scalar, rm_solar_physical_iam_f32, solar::iam::physical_iam, (aoi, n, extinction, thickness), [0.0, 1.526, 4.0, 0.002], [55.0, 1.526, 4.0, 0.002];
        scalar, rm_solar_sandia_module_temperature_f32, solar::cell_temperature::sandia_module_temperature, (poa_global, temp_air, wind_speed, a, b), [0.0, -20.0, 0.0, -3.47, -0.0594], [850.0, 25.0, 2.0, -3.47, -0.0594];
        scalar, rm_solar_sandia_cell_temperature_f32, solar::cell_temperature::sandia_cell_temperature, (poa_global, temp_air, wind_speed, a, b, delta_t), [0.0, -20.0, 0.0, -3.56, -0.075, 3.0], [850.0, 25.0, 2.0, -3.47, -0.0594, 3.0];
        scalar, rm_solar_faiman_temperature_f32, solar::cell_temperature::faiman_temperature, (poa_global, temp_air, wind_speed, u0, u1), [0.0, -20.0, 0.0, 25.0, 6.84], [850.0, 25.0, 2.0, 25.0, 6.84];
        scalar, rm_solar_pvsyst_temperature_f32, solar::cell_temperature::pvsyst_temperature, (poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption), [0.0, -20.0, 0.0, 29.0, 0.0, 0.1, 0.9], [850.0, 25.0, 2.0, 29.0, 1.0, 0.2, 0.9];
        scalar, rm_solar_delta_t_f32, solar::delta_t::delta_t, (year), [-2000.0], [2024.5];
    }
}
