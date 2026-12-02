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

// Define C layouts and lossless field-wise conversions together to keep their orders identical.
macro_rules! c_struct {
    ($c:ident, $r:ident $(<$t:ident>)?; $($field:ident: $ty:ty => $doc:literal),+ $(,)?) => {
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
}
c_struct!(RmSolarSite, Site;
    latitude: f64 => "Geographic latitude in degrees, north positive, in `[-90, 90]`.",
    longitude: f64 => "Geographic longitude in degrees, east positive, in `[-180, 180]`.",
    elevation: f64 => "Elevation above sea level in metres, at least `-6_500_000`.",
    pressure: f64 => "Mean local air pressure in millibar (hPa), greater than 0 and at most 5000.",
    temperature: f64 => "Mean local air temperature in degrees Celsius, in `[-273, 6000]`.",
    atmospheric_refraction: f64 => "The atmospheric refraction at sunrise and sunset in degrees (0.5667 is the usual value), in `[-5, 5]`.",
);
c_struct!(RmSolarGeocentric, Geocentric;
    heliocentric_longitude: f64 => "Heliocentric longitude of the Earth, in `[0, 360]`. Angles in degrees.",
    heliocentric_latitude: f64 => "Heliocentric latitude of the Earth. Angles in degrees.",
    radius_vector: f64 => "Earth-Sun distance in astronomical units.",
    nutation_longitude: f64 => "Nutation in longitude. Angles in degrees.",
    nutation_obliquity: f64 => "Nutation in obliquity. Angles in degrees.",
    true_obliquity: f64 => "True obliquity of the ecliptic. Angles in degrees.",
    apparent_longitude: f64 => "Apparent geocentric longitude of the Sun. Angles in degrees.",
    apparent_sidereal_time: f64 => "Apparent sidereal time at Greenwich. Angles in degrees.",
    right_ascension: f64 => "Geocentric right ascension of the Sun, in `[0, 360]`. Angles in degrees.",
    declination: f64 => "Geocentric declination of the Sun. Angles in degrees.",
    equation_of_time: f64 => "The equation of time in minutes, in `[-20, 20]`.",
);
c_struct!(RmSolarTopocentric, Topocentric;
    hour_angle: f64 => "Topocentric local hour angle. Angles in degrees.",
    right_ascension: f64 => "Topocentric right ascension. Angles in degrees.",
    declination: f64 => "Topocentric declination. Angles in degrees.",
    elevation_uncorrected: f64 => "Topocentric elevation angle without the refraction correction. Angles in degrees.",
    elevation: f64 => "Topocentric elevation angle with the refraction correction. Angles in degrees.",
    zenith: f64 => "Topocentric zenith angle (`90 - elevation`). Angles in degrees.",
    azimuth: f64 => "Topocentric azimuth angle, eastward from north, in `[0, 360]`. Angles in degrees.",
);
c_struct!(RmSolarComponents, Components<T>;
    ghi: T => "Global horizontal irradiance in W/m² (GHI).",
    dni: T => "Direct normal irradiance in W/m² (DNI).",
    dhi: T => "Diffuse horizontal irradiance in W/m² (DHI).",
);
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
#[must_use]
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
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| call().map(Into::into))) else {
        return RM_SOLAR_PANIC;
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
        let mut dst = result.as_mut_slice();
        let mut src = ricemath_solar::VERSION.as_bytes();
        while let (Some((to, rest_dst)), Some((from, rest_src))) = (dst.split_first_mut(), src.split_first()) {
            *to = *from;
            dst = rest_dst;
            src = rest_src;
        }
        result
    };
    VERSION.as_ptr().cast()
}

