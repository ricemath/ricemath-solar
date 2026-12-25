//! The measured exports of the solar position functions (a site and result structures).
//! Each line of `spa_export!` is read by `tools/gen_capi.py`.
use super::{MOut, Meas, Packed, call_u, one_out};
use crate::{Fault, RM_SOLAR_NULL_POINTER, RmSolarErrorDetail, indexed_code};
use ricemath_solar as solar;
use ricemath_solar::position::{SiteU, SunTimesU, TopocentricU};
use ricemath_solar::spa_geocentric::GeocentricU;
use ricemath_solar::uncertain::Output;

/// A measured site (the field order of the plain site).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SiteMeas {
    /// Latitude.
    pub latitude: Meas<f64>,
    /// Longitude.
    pub longitude: Meas<f64>,
    /// Elevation.
    pub elevation: Meas<f64>,
    /// Pressure.
    pub pressure: Meas<f64>,
    /// Temperature.
    pub temperature: Meas<f64>,
    /// Refraction at the horizon.
    pub atmospheric_refraction: Meas<f64>,
}

impl From<SiteMeas> for SiteU {
    fn from(s: SiteMeas) -> Self {
        Self {
            latitude: s.latitude.into(),
            longitude: s.longitude.into(),
            elevation: s.elevation.into(),
            pressure: s.pressure.into(),
            temperature: s.temperature.into(),
            atmospheric_refraction: s.atmospheric_refraction.into(),
        }
    }
}

macro_rules! out_struct {
    ($out:ident, $src:ident, $($f:ident),+) => {
        /// Measured outputs, one per field of the plain result.
        #[repr(C)]
        #[derive(Clone, Copy, Debug)]
        pub struct $out {
            $(
                /// One measured output.
                pub $f: MOut<f64>,
            )+
        }
        impl Packed<f64> for $src {
            type Out = $out;
            fn pack(&self, flat: &[&str]) -> Result<$out, &'static str> {
                let all: &[&Output<f64>] = &[$(&self.$f),+];
                if let Some(Output::Unavailable { reason }) = all.first() {
                    if all.iter().all(|o| matches!(o, Output::Unavailable { .. })) {
                        return Err(reason);
                    }
                }
                Ok($out { $($f: one_out(&self.$f, flat)),+ })
            }
        }
    };
}
out_struct!(
    GeocentricOut,
    GeocentricU,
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
    equation_of_time
);
out_struct!(
    TopocentricOut,
    TopocentricU,
    hour_angle,
    right_ascension,
    declination,
    elevation_uncorrected,
    elevation,
    zenith,
    azimuth
);
out_struct!(SunTimesOut, SunTimesU, transit, sunrise, sunset);

/// Measured geocentric position.
///
/// # Safety
/// A nonnull `out` is aligned and writable. `detail` is null or aligned and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_spa_geocentric_u(
    jd: Meas<f64>,
    delta_t: Meas<f64>,
    out: *mut GeocentricOut,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    const NAMES: &[&str] = &["jd", "delta_t"];
    // SAFETY: the caller keeps `out` valid as documented above.
    let r = unsafe {
        call_u::<f64, _, GeocentricOut>(NAMES, NAMES, out, || {
            solar::spa_geocentric::spa_geocentric_u(jd.into(), delta_t.into())
        })
    };
    crate::finish(r, detail)
}

const SITE_FLAT: &[&str] = &[
    "jd",
    "delta_t",
    "latitude",
    "longitude",
    "elevation",
    "pressure",
    "temperature",
    "atmospheric_refraction",
];

fn site_fault() -> Fault {
    site_fault_at(2)
}

fn site_fault_at(index: usize) -> Fault {
    Fault {
        code: indexed_code(RM_SOLAR_NULL_POINTER, index),
        field: "site",
        reason: "the pointer is null",
    }
}

/// Measured topocentric position.
///
/// # Safety
/// A nonnull `site` is aligned and readable. A nonnull `out` is aligned and writable.
/// `detail` is null or aligned and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_solar_position_u(
    jd: Meas<f64>,
    delta_t: Meas<f64>,
    site: *const SiteMeas,
    out: *mut TopocentricOut,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    const NAMES: &[&str] = &["jd", "delta_t", "site"];
    if site.is_null() {
        return crate::finish(Err(site_fault()), detail);
    }
    // SAFETY: `site` is nonnull and the caller keeps it readable.
    let s: SiteU = unsafe { *site }.into();
    // SAFETY: the caller keeps `out` valid as documented above.
    let r = unsafe {
        call_u::<f64, _, TopocentricOut>(SITE_FLAT, NAMES, out, || {
            solar::position::solar_position_u(jd.into(), delta_t.into(), &s)
        })
    };
    crate::finish(r, detail)
}

const TOPO_FLAT: &[&str] = &[
    "right_ascension",
    "declination",
    "radius_vector",
    "apparent_sidereal_time",
    "latitude",
    "longitude",
    "elevation",
    "pressure",
    "temperature",
    "atmospheric_refraction",
];

/// Measured topocentric position from a measured geocentric position.
///
/// # Safety
/// A nonnull `site` is aligned and readable. A nonnull `out` is aligned and writable.
/// `detail` is null or aligned and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_spa_topocentric_u(
    right_ascension: Meas<f64>,
    declination: Meas<f64>,
    radius_vector: Meas<f64>,
    apparent_sidereal_time: Meas<f64>,
    site: *const SiteMeas,
    out: *mut TopocentricOut,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    const NAMES: &[&str] = &[
        "right_ascension",
        "declination",
        "radius_vector",
        "apparent_sidereal_time",
        "site",
    ];
    if site.is_null() {
        return crate::finish(Err(site_fault_at(4)), detail);
    }
    // SAFETY: `site` is nonnull and the caller keeps it readable.
    let s: SiteU = unsafe { *site }.into();
    // SAFETY: the caller keeps `out` valid as documented above.
    let r = unsafe {
        call_u::<f64, _, TopocentricOut>(TOPO_FLAT, NAMES, out, || {
            solar::spa_topocentric::spa_topocentric_u(
                right_ascension.into(),
                declination.into(),
                radius_vector.into(),
                apparent_sidereal_time.into(),
                &s,
            )
        })
    };
    crate::finish(r, detail)
}

/// Measured sunrise, transit and sunset.
///
/// # Safety
/// A nonnull `site` is aligned and readable. A nonnull `out` is aligned and writable.
/// `detail` is null or aligned and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_solar_sun_rise_transit_set_u(
    jd_0h_ut: Meas<f64>,
    delta_t: Meas<f64>,
    site: *const SiteMeas,
    out: *mut SunTimesOut,
    detail: *mut RmSolarErrorDetail,
) -> i32 {
    const NAMES: &[&str] = &["jd_0h_ut", "delta_t", "site"];
    if site.is_null() {
        return crate::finish(Err(site_fault()), detail);
    }
    // SAFETY: `site` is nonnull and the caller keeps it readable.
    let s: SiteU = unsafe { *site }.into();
    // SAFETY: the caller keeps `out` valid as documented above.
    let r = unsafe {
        call_u::<f64, _, SunTimesOut>(SITE_FLAT, NAMES, out, || {
            solar::position::sun_rise_transit_set_u(jd_0h_ut.into(), delta_t.into(), &s)
        })
    };
    crate::finish(r, detail)
}
