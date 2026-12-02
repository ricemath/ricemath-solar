//! Stateless C interface. Outputs are written only on success; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_solar::{Components, Error, Geocentric, Site, Topocentric};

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

/// C representation of [`Site`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmSolarSite {
    /// Geographic latitude in degrees, north positive, in `[-90, 90]`.
    pub latitude: f64,
    /// Geographic longitude in degrees, east positive, in `[-180, 180]`.
    pub longitude: f64,
    /// Elevation above sea level in metres, at least `-6_500_000`.
    pub elevation: f64,
    /// Mean local air pressure in millibar (hPa), greater than 0 and at most 5000.
    pub pressure: f64,
    /// Mean local air temperature in degrees Celsius, in `[-273, 6000]`.
    pub temperature: f64,
    /// The atmospheric refraction at sunrise and sunset in degrees (0.5667 is the usual value),
    /// in `[-5, 5]`.
    pub atmospheric_refraction: f64,
}
/// C representation of [`Geocentric`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmSolarGeocentric {
    /// Heliocentric longitude of the Earth, in `[0, 360]`. Angles in degrees.
    pub heliocentric_longitude: f64,
    /// Heliocentric latitude of the Earth. Angles in degrees.
    pub heliocentric_latitude: f64,
    /// Earth-Sun distance in astronomical units.
    pub radius_vector: f64,
    /// Nutation in longitude. Angles in degrees.
    pub nutation_longitude: f64,
    /// Nutation in obliquity. Angles in degrees.
    pub nutation_obliquity: f64,
    /// True obliquity of the ecliptic. Angles in degrees.
    pub true_obliquity: f64,
    /// Apparent geocentric longitude of the Sun. Angles in degrees.
    pub apparent_longitude: f64,
    /// Apparent sidereal time at Greenwich. Angles in degrees.
    pub apparent_sidereal_time: f64,
    /// Geocentric right ascension of the Sun, in `[0, 360]`. Angles in degrees.
    pub right_ascension: f64,
    /// Geocentric declination of the Sun. Angles in degrees.
    pub declination: f64,
    /// The equation of time in minutes, in `[-20, 20]`.
    pub equation_of_time: f64,
}
/// C representation of [`Topocentric`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmSolarTopocentric {
    /// Topocentric local hour angle. Angles in degrees.
    pub hour_angle: f64,
    /// Topocentric right ascension. Angles in degrees.
    pub right_ascension: f64,
    /// Topocentric declination. Angles in degrees.
    pub declination: f64,
    /// Topocentric elevation angle without the refraction correction. Angles in degrees.
    pub elevation_uncorrected: f64,
    /// Topocentric elevation angle with the refraction correction. Angles in degrees.
    pub elevation: f64,
    /// Topocentric zenith angle (`90 - elevation`). Angles in degrees.
    pub zenith: f64,
    /// Topocentric azimuth angle, eastward from north, in `[0, 360]`. Angles in degrees.
    pub azimuth: f64,
}
/// C representation of [`Components`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmSolarComponents<T> {
    /// Global horizontal irradiance in W/m² (GHI).
    pub ghi: T,
    /// Direct normal irradiance in W/m² (DNI).
    pub dni: T,
    /// Diffuse horizontal irradiance in W/m² (DHI).
    pub dhi: T,
}
macro_rules! conversions {
    ($c:ident, $r:ident $(<$t:ident>)?; $($field:ident),+) => {
        impl$(<$t>)? From<$r$(<$t>)?> for $c$(<$t>)? {
            fn from(v: $r$(<$t>)?) -> Self { Self { $($field: v.$field),+ } }
        }
        impl$(<$t>)? From<$c$(<$t>)?> for $r$(<$t>)? {
            fn from(v: $c$(<$t>)?) -> Self { Self { $($field: v.$field),+ } }
        }
    };
}
conversions!(RmSolarSite, Site; latitude, longitude, elevation, pressure, temperature, atmospheric_refraction);
conversions!(RmSolarGeocentric, Geocentric; heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time);
conversions!(RmSolarTopocentric, Topocentric; hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth);
conversions!(RmSolarComponents, Components<T>; ghi, dni, dhi);
const SITE_FIELDS: [&str; 6] = [
    "latitude",
    "longitude",
    "elevation",
    "pressure",
    "temperature",
    "atmospheric_refraction",
];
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

/// Encode an error kind and the position of its named input.
/// # Usage
/// Pass the input names in C argument order; struct fields map to their containing argument.
/// # Examples
/// ```
/// use ricemath_solar::{Error};
/// assert_eq!(ricemath_solar_capi::error_code(&Error::NoValue { reason: "none" }, &[]), 2);
/// ```
/// # See also
/// [`rm_solar_error_kind`] extracts the kind.
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => inputs
            .iter()
            .position(|input| {
                input == name
                    || (*input == "site" && SITE_FIELDS.contains(name))
                    || (*input == "geocentric" && GEOCENTRIC_FIELDS.contains(name))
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

// Private boundary helper: callers guarantee out is writable if nonnull. The closure reads
// input pointers only after their null checks, and returns a value without writing the output.
fn invoke<R: Into<O>, O>(
    call: impl FnOnce() -> Result<R, Error>,
    names: &[&str],
    out: *mut O,
    nulls: &[(usize, bool)],
) -> i32 {
    for &(k, is_null) in nulls {
        if is_null {
            return indexed_code(RM_SOLAR_NULL_POINTER, k);
        }
    }
    if out.is_null() {
        return indexed_code(RM_SOLAR_NULL_POINTER, names.len());
    }
    #[cfg(feature = "std")]
    let result =
        match std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| call().map(Into::into))) {
            Ok(result) => result,
            Err(_) => return RM_SOLAR_PANIC,
        };
    #[cfg(not(feature = "std"))]
    let result = call().map(Into::into);
    match result {
        Ok(value) => {
            // SAFETY: the export's caller provides writable, aligned storage; null was checked.
            unsafe {
                *out = value;
            }
            RM_SOLAR_OK
        }
        Err(e) => error_code(&e, names),
    }
}

/// Julian day from a calendar year, month and fractional day (days).
/// # Safety
/// A nonnull `out` must be aligned and writable for one f64.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_julian_day(
    year: i32,
    month: u32,
    day: f64,
    out: *mut f64,
) -> i32 {
    invoke(
        || ricemath_solar::julian_day(year, month, day),
        &["year", "month", "day"],
        out,
        &[],
    )
}

/// Julian day (days) from Unix seconds.
/// # Safety
/// A nonnull `out` must be aligned and writable for one f64.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_unix_to_julian_day(seconds: f64, out: *mut f64) -> i32 {
    invoke(
        || ricemath_solar::unix_to_julian_day(seconds),
        &["seconds"],
        out,
        &[],
    )
}

/// Geocentric SPA from Julian day (days) and TT minus UT (seconds).
/// # Safety
/// A nonnull `out` must be aligned and writable for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_spa_geocentric(
    jd: f64,
    delta_t: f64,
    out: *mut RmSolarGeocentric,
) -> i32 {
    invoke(
        || ricemath_solar::spa_geocentric(jd, delta_t),
        &["jd", "delta_t"],
        out,
        &[],
    )
}

/// Topocentric SPA angles (degrees) from geocentric quantities and a site.
/// # Safety
/// Nonnull inputs must be aligned and readable for one initialized struct each;
/// nonnull `out` must be aligned and writable for one result. Inputs may overlap output.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_spa_topocentric(
    geocentric: *const RmSolarGeocentric,
    site: *const RmSolarSite,
    out: *mut RmSolarTopocentric,
) -> i32 {
    invoke(
        || {
            // SAFETY: caller guarantees readable storage, and invoke checked for null.
            let g = unsafe { *geocentric };
            // SAFETY: caller guarantees readable storage, and invoke checked for null.
            let s = unsafe { *site };
            ricemath_solar::spa_topocentric(&g.into(), &s.into())
        },
        &["geocentric", "site"],
        out,
        &[(0, geocentric.is_null()), (1, site.is_null())],
    )
}

/// Solar position angles (degrees) from Julian day (days), TT minus UT (seconds) and site.
/// # Safety
/// A nonnull site must be aligned and readable for one initialized struct;
/// nonnull `out` must be aligned and writable for one result. Inputs may overlap output.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_solar_position(
    jd: f64,
    delta_t: f64,
    site: *const RmSolarSite,
    out: *mut RmSolarTopocentric,
) -> i32 {
    invoke(
        || {
            // SAFETY: caller guarantees readable storage, and invoke checked for null.
            let s = unsafe { *site };
            ricemath_solar::solar_position(jd, delta_t, &s.into())
        },
        &["jd", "delta_t", "site"],
        out,
        &[(2, site.is_null())],
    )
}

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

/// Return the static NUL-terminated UTF-8 core library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_solar_version() -> *const c_char {
    static VERSION: [u8; ricemath_solar::VERSION.len() + 1] = const {
        let mut result = [0; ricemath_solar::VERSION.len() + 1];
        let mut i = 0;
        while i < ricemath_solar::VERSION.len() {
            result[i] = ricemath_solar::VERSION.as_bytes()[i];
            i += 1;
        }
        result
    };
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };

    impl RmSolarGeocentric {
        fn bits(self) -> [u64; 11] {
            [
                self.heliocentric_longitude.to_bits(),
                self.heliocentric_latitude.to_bits(),
                self.radius_vector.to_bits(),
                self.nutation_longitude.to_bits(),
                self.nutation_obliquity.to_bits(),
                self.true_obliquity.to_bits(),
                self.apparent_longitude.to_bits(),
                self.apparent_sidereal_time.to_bits(),
                self.right_ascension.to_bits(),
                self.declination.to_bits(),
                self.equation_of_time.to_bits(),
            ]
        }
    }

    impl RmSolarTopocentric {
        fn bits(self) -> [u64; 7] {
            [
                self.hour_angle.to_bits(),
                self.right_ascension.to_bits(),
                self.declination.to_bits(),
                self.elevation_uncorrected.to_bits(),
                self.elevation.to_bits(),
                self.zenith.to_bits(),
                self.azimuth.to_bits(),
            ]
        }
    }

    fn site() -> RmSolarSite {
        RmSolarSite {
            latitude: 39.742_476,
            longitude: -105.1786,
            elevation: 1830.14,
            pressure: 820.0,
            temperature: 11.0,
            atmospheric_refraction: 0.5667,
        }
    }

    #[test]
    fn time_and_spa_match_core_bits() {
        let mut jd = 0.0;
        let day = 17.0 + 70_230.0 / 86_400.0;
        // SAFETY: every pointer below refers to a live, aligned local of the required type.
        unsafe {
            assert_eq!(rm_solar_julian_day(2000, 1, 1.5, &raw mut jd), 0);
            assert_eq!(jd.to_bits(), 2_451_545.0_f64.to_bits());
            assert_eq!(rm_solar_unix_to_julian_day(0.0, &raw mut jd), 0);
            assert_eq!(jd.to_bits(), 2_440_587.5_f64.to_bits());
            assert_eq!(rm_solar_julian_day(2003, 10, day, &raw mut jd), 0);
        }
        assert_eq!(
            jd.to_bits(),
            ricemath_solar::julian_day(2003, 10, day).unwrap().to_bits()
        );
        let s = site();
        let mut g = RmSolarGeocentric::default();
        let mut t = RmSolarTopocentric::default();
        let mut p = t;
        // SAFETY: all arguments point to initialized locals, with distinct writable outputs.
        unsafe {
            assert_eq!(rm_solar_spa_geocentric(jd, 67.0, &raw mut g), 0);
            assert_eq!(
                rm_solar_spa_topocentric(&raw const g, &raw const s, &raw mut t),
                0
            );
            assert_eq!(
                rm_solar_solar_position(jd, 67.0, &raw const s, &raw mut p),
                0
            );
        }
        let core_g = ricemath_solar::spa_geocentric(jd, 67.0).unwrap();
        assert_eq!(g.bits(), RmSolarGeocentric::from(core_g).bits());
        assert_eq!(
            t.bits(),
            RmSolarTopocentric::from(ricemath_solar::spa_topocentric(&core_g, &s.into()).unwrap())
                .bits()
        );
        assert_eq!(
            p.bits(),
            RmSolarTopocentric::from(ricemath_solar::solar_position(jd, 67.0, &s.into()).unwrap())
                .bits()
        );
        assert_eq!(RmSolarSite::from(Site::from(s)), s);
        let c = RmSolarComponents {
            ghi: 1.0,
            dni: 2.0,
            dhi: 3.0,
        };
        assert_eq!(RmSolarComponents::from(Components::from(c)), c);
    }

    #[test]
    fn errors_preserve_outputs_and_identify_arguments() {
        let mut jd = 42.0;
        for (y, m, d, code) in [
            (-2001, 1, 1.0, 257),
            (2000, 0, 1.0, 513),
            (2000, 1, f64::NAN, 769),
        ] {
            // SAFETY: output is a live writable f64.
            assert_eq!(unsafe { rm_solar_julian_day(y, m, d, &raw mut jd) }, code);
            assert_eq!(jd.to_bits(), 42.0_f64.to_bits());
        }
        let mut s = site();
        let marker = RmSolarTopocentric {
            zenith: 42.0,
            ..RmSolarTopocentric::default()
        };
        let mut out = marker;
        for (jd, latitude, refraction, code) in [
            (f64::NAN, s.latitude, s.atmospheric_refraction, 257),
            (2_451_545.0, f64::NAN, s.atmospheric_refraction, 769),
            (2_451_545.0, s.latitude, f64::NAN, 769),
        ] {
            s.latitude = latitude;
            s.atmospheric_refraction = refraction;
            // SAFETY: input and output are live locals of the correct types.
            assert_eq!(
                unsafe { rm_solar_solar_position(jd, 67.0, &raw const s, &raw mut out) },
                code
            );
            assert_eq!(out, marker);
        }
        let mut g =
            RmSolarGeocentric::from(ricemath_solar::spa_geocentric(2_451_545.0, 67.0).unwrap());
        s = site();
        for code in [257, 513] {
            g.right_ascension = if code == 257 { f64::NAN } else { 0.0 };
            s.pressure = if code == 513 { f64::NAN } else { 820.0 };
            // SAFETY: input and output are live locals of the correct types.
            assert_eq!(
                unsafe { rm_solar_spa_topocentric(&raw const g, &raw const s, &raw mut out) },
                code
            );
            assert_eq!(out, marker);
        }
        // SAFETY: null pointers are explicitly supported and other pointers refer to live locals.
        unsafe {
            assert_eq!(
                rm_solar_solar_position(0.0, 0.0, ptr::null(), &raw mut out),
                771
            );
            assert_eq!(
                rm_solar_solar_position(0.0, 0.0, &raw const s, ptr::null_mut()),
                1027
            );
            assert_eq!(
                rm_solar_spa_topocentric(ptr::null(), &raw const s, &raw mut out),
                259
            );
            assert_eq!(
                rm_solar_spa_topocentric(ptr::null(), ptr::null(), ptr::null_mut()),
                259
            );
        }
        assert_eq!(out, marker);
        assert_eq!(error_code(&Error::NoValue { reason: "test" }, &[]), 2);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "other",
                    reason: "test"
                },
                &["jd"]
            ),
            1
        );
    }

    #[test]
    fn status_names_version_and_layouts() {
        assert_eq!(rm_solar_error_kind(1027), 3);
        for (code, text) in [
            (0, "ok"),
            (1, "invalid_input"),
            (2, "no_value"),
            (3, "null_pointer"),
            (4, "panic"),
            (5, "unknown_error"),
            (99, "unknown"),
        ] {
            // SAFETY: each returned name is a static NUL-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_solar_error_kind_name(code)) }
                    .to_str()
                    .unwrap(),
                text
            );
        }
        // SAFETY: the version is a static NUL-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_solar_version()) }
                .to_str()
                .unwrap(),
            ricemath_solar::VERSION
        );
        assert_eq!(
            (
                size_of::<RmSolarSite>(),
                offset_of!(RmSolarSite, atmospheric_refraction)
            ),
            (48, 40)
        );
        assert_eq!(
            (
                size_of::<RmSolarGeocentric>(),
                offset_of!(RmSolarGeocentric, right_ascension),
                offset_of!(RmSolarGeocentric, declination),
                offset_of!(RmSolarGeocentric, equation_of_time)
            ),
            (88, 64, 72, 80)
        );
        assert_eq!(
            (
                size_of::<RmSolarTopocentric>(),
                offset_of!(RmSolarTopocentric, zenith),
                offset_of!(RmSolarTopocentric, azimuth)
            ),
            (56, 40, 48)
        );
        assert_eq!(
            (
                size_of::<RmSolarComponents<f64>>(),
                offset_of!(RmSolarComponents<f64>, dhi)
            ),
            (24, 16)
        );
        assert_eq!(
            (
                size_of::<RmSolarComponents<f32>>(),
                offset_of!(RmSolarComponents<f32>, dhi)
            ),
            (12, 8)
        );
    }
}
