//! The uncertain forms (`_u` and `_propagate`) of `solar_position` and `sun_rise_transit_set`.
//!
//! Both run the algorithm of the plain function on numbers with derivatives. The angle wraps, the
//! refraction switch and the limits of the sunrise equation are the seams.

#![expect(
    clippy::indexing_slicing,
    clippy::too_many_lines,
    reason = "arrays of fixed length indexed by bounded loops; the model of each function is one block"
)]

use super::{SunTimes, solar_position, sun_rise_transit_set};
use crate::spa_geocentric::{GEO_SEAMS, geo_seams, geocentric_dual, wrap};
use crate::uncertain::{
    Call, Correlation, Dual, Measured, Model, Seam, Spec, UncertainError, multi, output_structs,
    pick,
};
use crate::{Site, Topocentric};

output_structs!(
    TopocentricU,
    TopocentricP,
    7,
    "let r = ricemath_solar::position::solar_position_propagate(&[2_451_545.0, 64.0, 40.0, -105.0, 1800.0, 840.0, 11.0, 0.5667], &[0.01, 1.0, 0.01, 0.01, 10.0, 5.0, 1.0, 0.1], None)?;",
    [
        (hour_angle, "Topocentric hour angle in degrees."),
        (right_ascension, "Topocentric right ascension in degrees."),
        (declination, "Topocentric declination in degrees."),
        (
            elevation_uncorrected,
            "Elevation without refraction in degrees."
        ),
        (elevation, "Elevation with refraction in degrees."),
        (zenith, "Zenith angle in degrees."),
        (azimuth, "Azimuth in degrees, eastward from north.")
    ]
);

output_structs!(
    SunTimesU,
    SunTimesP,
    3,
    "let r = ricemath_solar::position::sun_rise_transit_set_propagate(&[2_458_849.5, 69.0, 39.74, -105.18, 1830.0, 820.0, 11.0, 0.5667], &[0.0, 1.0, 0.01, 0.01, 10.0, 5.0, 1.0, 0.1], None)?;",
    [
        (
            transit,
            "Solar transit as a fraction of the day after 0 h UT."
        ),
        (sunrise, "Sunrise as a fraction of the day after 0 h UT."),
        (sunset, "Sunset as a fraction of the day after 0 h UT.")
    ]
);

/// An observer site with an uncertainty for each real field, in the order of [`Site`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiteU {
    /// Geographic latitude in degrees.
    pub latitude: Measured<f64>,
    /// Geographic longitude in degrees, east positive.
    pub longitude: Measured<f64>,
    /// Elevation above sea level in metres.
    pub elevation: Measured<f64>,
    /// Mean local air pressure in millibar.
    pub pressure: Measured<f64>,
    /// Mean local air temperature in degrees Celsius.
    pub temperature: Measured<f64>,
    /// The atmospheric refraction at sunrise and sunset in degrees.
    pub atmospheric_refraction: Measured<f64>,
}

impl SiteU {
    /// Makes a site whose fields are all exact (`std_dev` 0).
    ///
    /// # Usage
    ///
    /// Start from a plain [`Site`], then replace the fields that carry an uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_solar::Site;
    /// use ricemath_solar::position::SiteU;
    /// use ricemath_solar::uncertain::Measured;
    /// let mut s = SiteU::exact(&Site::default());
    /// s.latitude = Measured::new(40.0, 0.01)?;
    /// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Site`] is the plain site.
    #[must_use]
    pub fn exact(site: &Site) -> Self {
        Self {
            latitude: Measured::exact(site.latitude),
            longitude: Measured::exact(site.longitude),
            elevation: Measured::exact(site.elevation),
            pressure: Measured::exact(site.pressure),
            temperature: Measured::exact(site.temperature),
            atmospheric_refraction: Measured::exact(site.atmospheric_refraction),
        }
    }
}

fn site_of(v: &[f64; 8]) -> Site {
    Site {
        latitude: v[2],
        longitude: v[3],
        elevation: v[4],
        pressure: v[5],
        temperature: v[6],
        atmospheric_refraction: v[7],
    }
}

fn arrays(jd: Measured<f64>, delta_t: Measured<f64>, s: &SiteU) -> ([f64; 8], [f64; 8]) {
    let all = [
        jd,
        delta_t,
        s.latitude,
        s.longitude,
        s.elevation,
        s.pressure,
        s.temperature,
        s.atmospheric_refraction,
    ];
    (all.map(|m| m.value), all.map(|m| m.std_dev))
}

const fn spec(first: &'static str, jd: (f64, f64)) -> Spec<8> {
    Spec {
        names: [
            first,
            "delta_t",
            "latitude",
            "longitude",
            "elevation",
            "pressure",
            "temperature",
            "atmospheric_refraction",
        ],
        ranges: [
            (Some(jd.0), Some(jd.1)),
            (Some(-8000.0), Some(8000.0)),
            (Some(-90.0), Some(90.0)),
            (Some(-180.0), Some(180.0)),
            (Some(-6_500_000.0), None),
            (Some(0.0), Some(5000.0)),
            (Some(-273.0), Some(6000.0)),
            (Some(-5.0), Some(5.0)),
        ],
    }
}

const SEAMS: usize = GEO_SEAMS + 3;

fn solar_position_with(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    corr: Correlation<'_, f64, 8>,
    strict: bool,
) -> Result<TopocentricP<8>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let g = geo_seams();
    let site = |reason| Seam {
        input: "hour_angle",
        reason,
    };
    let seams: [Seam; SEAMS] = [
        g[0].clone_seam(),
        g[1].clone_seam(),
        g[2].clone_seam(),
        g[3].clone_seam(),
        g[4].clone_seam(),
        g[5].clone_seam(),
        g[6].clone_seam(),
        site("the topocentric hour angle wraps by 360 degrees"),
        site("the refraction switches on at the horizon"),
        site("the azimuth wraps by 360 degrees"),
    ];
    let plain = solar_position(values[0], values[1], &site_of(values)).map(|t: Topocentric| {
        [
            t.hour_angle,
            t.right_ascension,
            t.declination,
            t.elevation_uncorrected,
            t.elevation,
            t.zenith,
            t.azimuth,
        ]
    });
    multi(
        &spec("jd", (990_557.5, 3_912_880.5)),
        plain,
        &call,
        &seams,
        |x: &[f64; 8], sel| {
            let d = |i: usize| Dual::<8>::var(x[i], i);
            let geo = geocentric_dual(d(0), d(1), sel, 0);
            let c = Dual::<8>::c;
            let (alpha, delta, radius, nu) = (geo.out[8], geo.out[9], geo.out[2], geo.out[7]);
            let (lat, lon, elev, pres, temp, refr) = (d(2), d(3), d(4), d(5), d(6), d(7));
            let (hour_angle, d7) = wrap(nu + lon - alpha, sel, GEO_SEAMS);
            let xi = (c(8.794) / (c(3600.0) * radius)).rad();
            let phi = lat.rad();
            let u = (phi.tan().scale(0.996_647_19)).atan();
            let he = elev.scale(1.0 / 6_378_140.0);
            let xx = u.cos() + he * phi.cos();
            let yy = u.sin().scale(0.996_647_19) + he * phi.sin();
            let h = hour_angle.rad();
            let dd = delta.rad();
            let sx = xx * xi.sin();
            let den = dd.cos() - sx * h.cos();
            let dalpha = (-sx * h.sin()).atan2(den);
            let d_t = ((dd.sin() - yy * xi.sin()) * dalpha.cos()).atan2(den);
            let da = dalpha.deg();
            let topo_h = hour_angle - da;
            let h_t = topo_h.rad();
            let e0 = (phi.sin() * d_t.sin() + phi.cos() * d_t.cos() * h_t.cos())
                .asin()
                .deg();
            let d8 = e0 + c(0.266_67) + refr;
            let de = if pick(d8.v < 0.0, sel, GEO_SEAMS + 1) {
                c(0.0)
            } else {
                (pres.scale(1.0 / 1010.0))
                    * (c(283.0) / (c(273.0) + temp))
                    * (c(1.02) / (c(60.0) * (e0 + c(10.3) / (e0 + c(5.11))).rad().tan()))
            };
            let elevation = e0 + de;
            let (az, d9) = wrap(
                (h_t.sin())
                    .atan2(h_t.cos() * phi.sin() - d_t.tan() * phi.cos())
                    .deg()
                    + c(180.0),
                sel,
                GEO_SEAMS + 2,
            );
            let mut dec = [c(0.0); SEAMS];
            dec[..GEO_SEAMS].copy_from_slice(&geo.dec);
            dec[GEO_SEAMS] = d7;
            dec[GEO_SEAMS + 1] = d8;
            dec[GEO_SEAMS + 2] = d9;
            Model {
                out: [
                    topo_h,
                    alpha + da,
                    d_t.deg(),
                    e0,
                    elevation,
                    c(90.0) - elevation,
                    az,
                ],
                dec,
            }
        },
    )
    .map(TopocentricP::from_array)
}

trait CloneSeam {
    fn clone_seam(&self) -> Seam;
}
impl CloneSeam for Seam {
    fn clone_seam(&self) -> Seam {
        Seam {
            input: self.input,
            reason: self.reason,
        }
    }
}

/// Calculates `solar_position` for numbers with an uncertainty. Pass one [`Measured`] for `jd`
/// and for `delta_t`, and a [`SiteU`] for the site.
///
/// # Usage
///
/// The values have the same bits as the plain call. The angle wraps and the refraction switch are
/// seams: an output that jumps there is [`crate::uncertain::Output::Unavailable`] within 2
/// standard deviations of the seam; the others are normal. When no output is left the call gives
/// [`UncertainError::Unavailable`].
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`solar_position`],
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::Site;
/// use ricemath_solar::position::{SiteU, solar_position, solar_position_u};
/// use ricemath_solar::uncertain::{Measured, Output};
/// let site = Site { latitude: 40.0, longitude: -105.0, elevation: 1800.0, pressure: 840.0,
///     temperature: 11.0, atmospheric_refraction: 0.5667 };
/// let plain = solar_position(2_458_000.3, 69.0, &site)?;
/// let mut s = SiteU::exact(&site);
/// s.latitude = Measured::new(40.0, 0.01)?;
/// let r = solar_position_u(Measured::new(2_458_000.3, 0.001)?, Measured::exact(69.0), &s)?;
/// assert!(matches!(r.zenith, Output::Available(u) if u.value.to_bits() == plain.zenith.to_bits()));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`solar_position`] is the plain call; [`solar_position_propagate`] is the other uncertain form.
pub fn solar_position_u(
    jd: Measured<f64>,
    delta_t: Measured<f64>,
    site: &SiteU,
) -> Result<TopocentricU, UncertainError> {
    let (v, s) = arrays(jd, delta_t, site);
    solar_position_with(&v, &s, None, false).map(TopocentricP::into_outputs)
}

/// Calculates `solar_position` from arrays of values and standard deviations, with an optional
/// correlation matrix, and gives the full gradient of each output.
///
/// # Usage
///
/// Pass `[jd, delta_t, latitude, longitude, elevation, pressure, temperature,
/// atmospheric_refraction]`. The gradient holds the partial derivative of every input, also of an
/// exact input.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; [`UncertainError::Plain`] for the errors of [`solar_position`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::position::solar_position_propagate;
/// use ricemath_solar::uncertain::OutputP;
/// let v = [2_458_000.3, 69.0, 40.0, -105.0, 1800.0, 840.0, 11.0, 0.5667];
/// let u = [0.001, 0.0, 0.01, 0.01, 0.0, 0.0, 0.0, 0.0];
/// let r = solar_position_propagate(&v, &u, None)?;
/// assert!(matches!(r.zenith, OutputP::Available(p) if p.std_dev > 0.0));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`solar_position`] is the plain call; [`solar_position_u`] is the other uncertain form.
pub fn solar_position_propagate(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    correlation: Correlation<'_, f64, 8>,
) -> Result<TopocentricP<8>, UncertainError> {
    solar_position_with(values, std_devs, correlation, true)
}

fn signed<const N: usize>(a: Dual<N>) -> Dual<N> {
    a - Dual::c(360.0 * crate::float::Float::floor((a.v + 180.0) / 360.0))
}

fn sun_times_with(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    corr: Correlation<'_, f64, 8>,
    strict: bool,
) -> Result<SunTimesP<8>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let s = |reason| Seam {
        input: "jd_0h_ut",
        reason,
    };
    let seams = [
        s("the transit moves to the next or the previous day"),
        s("the sunrise moves to the next or the previous day"),
        s("the sunset moves to the next or the previous day"),
        s("the Sun does not set: polar day"),
        s("the Sun does not rise: polar night"),
    ];
    let plain = sun_rise_transit_set(values[0], values[1], &site_of(values))
        .map(|t: SunTimes| [t.transit, t.sunrise, t.sunset]);
    multi(
        &spec("jd_0h_ut", (990_557.5, 3_912_880.5)),
        plain,
        &call,
        &seams,
        |x: &[f64; 8], sel| {
            let d = |i: usize| Dual::<8>::var(x[i], i);
            let c = Dual::<8>::c;
            let (jd, dt, lat, lon) = (d(0), d(1), d(2), d(3));
            // The wraps of the geocentric angles cancel in this function: sel is 0 for them.
            let midnight = geocentric_dual(jd, dt, 0, 0).out;
            let previous = geocentric_dual(jd - c(1.0), c(0.0), 0, 0).out;
            let current = geocentric_dual(jd, c(0.0), 0, 0).out;
            let next = geocentric_dual(jd + c(1.0), c(0.0), 0, 0).out;
            let phi = lat.rad();
            let delta = current[9].rad();
            let horizon = -0.8333_f64;
            let arg = (c(crate::float::Float::sin(
                horizon * (core::f64::consts::PI / 180.0),
            )) - phi.sin() * delta.sin())
                / (phi.cos() * delta.cos());
            let hi = c(1.0) - arg;
            let lo = arg + c(1.0);
            let h0 = if !pick(hi.v >= 0.0, sel, 3) {
                c(0.0)
            } else if !pick(lo.v >= 0.0, sel, 4) {
                c(180.0)
            } else {
                arg.acos().deg()
            };
            let m0 = (current[8] - lon - midnight[7]).scale(1.0 / 360.0);
            let raw = [m0, m0 - h0.scale(1.0 / 360.0), m0 + h0.scale(1.0 / 360.0)];
            let mut out = [c(0.0); 3];
            let mut dec = [c(0.0); 5];
            for (index, r) in raw.iter().enumerate() {
                let kn = crate::float::Float::floor(r.v + 0.5);
                let dk = *r - c(kn);
                let turns = if pick(dk.v >= 0.0, sel, index) {
                    kn
                } else {
                    kn - 1.0
                };
                let m = *r - c(turns);
                dec[index] = dk;
                let nu = midnight[7] + m.scale(360.985_647);
                let n = m + dt.scale(1.0 / 86_400.0);
                let interpolate = |f: usize| {
                    let a = signed(current[f] - previous[f]);
                    let b = signed(next[f] - current[f]);
                    current[f] + (n * (a + b + n * (b - a))).scale(0.5)
                };
                let alpha = interpolate(8);
                let dd = interpolate(9).rad();
                let h = signed(nu + lon - alpha);
                out[index] = m + if index == 0 {
                    -h.scale(1.0 / 360.0)
                } else {
                    let altitude = (phi.sin() * dd.sin() + phi.cos() * dd.cos() * h.rad().cos())
                        .asin()
                        .deg();
                    (altitude - c(horizon)) / (c(360.0) * dd.cos() * phi.cos() * h.rad().sin())
                };
            }
            dec[3] = hi;
            dec[4] = lo;
            Model { out, dec }
        },
    )
    .map(SunTimesP::from_array)
}

/// Calculates `sun_rise_transit_set` for numbers with an uncertainty. Pass one [`Measured`] for
/// `jd_0h_ut` and for `delta_t`, and a [`SiteU`] for the site.
///
/// # Usage
///
/// The values have the same bits as the plain call. An event that moves to another day within 2
/// standard deviations of the day edge is [`crate::uncertain::Output::Unavailable`]; the limit of
/// polar day or night is a corner. When no output is left the call gives
/// [`UncertainError::Unavailable`].
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`sun_rise_transit_set`],
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::Site;
/// use ricemath_solar::position::{SiteU, sun_rise_transit_set, sun_rise_transit_set_u};
/// use ricemath_solar::uncertain::{Measured, Output};
/// let site = Site { latitude: 39.74, longitude: -105.18, elevation: 1830.0, pressure: 820.0,
///     temperature: 11.0, atmospheric_refraction: 0.5667 };
/// let plain = sun_rise_transit_set(2_458_849.5, 69.0, &site)?;
/// let mut s = SiteU::exact(&site);
/// s.latitude = Measured::new(39.74, 0.01)?;
/// let r = sun_rise_transit_set_u(Measured::exact(2_458_849.5), Measured::exact(69.0), &s)?;
/// assert!(matches!(r.sunrise, Output::Available(u) if u.value.to_bits() == plain.sunrise.to_bits()));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`sun_rise_transit_set`] is the plain call; [`sun_rise_transit_set_propagate`] is the other
/// uncertain form.
pub fn sun_rise_transit_set_u(
    jd_0h_ut: Measured<f64>,
    delta_t: Measured<f64>,
    site: &SiteU,
) -> Result<SunTimesU, UncertainError> {
    let (v, s) = arrays(jd_0h_ut, delta_t, site);
    sun_times_with(&v, &s, None, false).map(SunTimesP::into_outputs)
}

/// Calculates `sun_rise_transit_set` from arrays of values and standard deviations, with an
/// optional correlation matrix, and gives the full gradient of each output.
///
/// # Usage
///
/// Pass `[jd_0h_ut, delta_t, latitude, longitude, elevation, pressure, temperature,
/// atmospheric_refraction]`. The gradient holds the partial derivative of every input, also of an
/// exact input (the elevation, pressure, temperature and refraction only pass the plain checks, so
/// their derivatives are 0).
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; [`UncertainError::Plain`] for the errors of [`sun_rise_transit_set`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::position::sun_rise_transit_set_propagate;
/// use ricemath_solar::uncertain::OutputP;
/// let v = [2_458_849.5, 69.0, 39.74, -105.18, 1830.0, 820.0, 11.0, 0.5667];
/// let u = [0.0, 0.0, 0.01, 0.01, 0.0, 0.0, 0.0, 0.0];
/// let r = sun_rise_transit_set_propagate(&v, &u, None)?;
/// assert!(matches!(r.sunrise, OutputP::Available(p) if p.std_dev > 0.0));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`sun_rise_transit_set`] is the plain call; [`sun_rise_transit_set_u`] is the other uncertain
/// form.
pub fn sun_rise_transit_set_propagate(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    correlation: Correlation<'_, f64, 8>,
) -> Result<SunTimesP<8>, UncertainError> {
    sun_times_with(values, std_devs, correlation, true)
}
