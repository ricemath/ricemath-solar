//! The uncertain forms (`_u` and `_propagate`) of `spa_topocentric`, and the model (the same
//! algorithm on numbers with derivatives) that `solar_position` reuses for its second half.
//!
//! The hour-angle wrap, the refraction switch and the azimuth wrap are the seams.


use crate::position::{SiteU, TopocentricP, TopocentricU};
use crate::spa_geocentric::wrap;
use crate::spa_topocentric::spa_topocentric;
use crate::uncertain::{
    Call, Correlation, Dual, Measured, Model, Seam, Spec, UncertainError, multi, pick,
};
use crate::{Geocentric, Site, Topocentric};

/// The number of seams of the topocentric model.
pub(crate) const TOPO_SEAMS: usize = 3;

pub(crate) const fn topo_seams() -> [Seam; TOPO_SEAMS] {
    const fn s(reason: &'static str) -> Seam {
        Seam {
            input: "hour_angle",
            reason,
        }
    }
    [
        s("the topocentric hour angle wraps by 360 degrees"),
        s("the refraction switches on at the horizon"),
        s("the azimuth wraps by 360 degrees"),
    ]
}

/// The topocentric stage on numbers with derivatives. `first` is the index of the first
/// seam decision of this stage in `sel`. Returns the seven outputs and the three decisions.
pub(crate) fn topocentric_dual<const N: usize>(
    geo: [Dual<N>; 4],
    site: [Dual<N>; 6],
    sel: u32,
    first: usize,
) -> ([Dual<N>; 7], [Dual<N>; TOPO_SEAMS]) {
    let c = Dual::<N>::c;
    let [alpha, delta, radius, nu] = geo;
    let [lat, lon, elev, pres, temp, refr] = site;
    let (hour_angle, d7) = wrap(nu + lon - alpha, sel, first);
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
    let de = if pick(d8.v < 0.0, sel, first + 1) {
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
        first + 2,
    );
    (
        [
            topo_h,
            alpha + da,
            d_t.deg(),
            e0,
            elevation,
            c(90.0) - elevation,
            az,
        ],
        [d7, d8, d9],
    )
}

fn geocentric_of(v: &[f64; 10]) -> Geocentric {
    Geocentric {
        right_ascension: v[0],
        declination: v[1],
        radius_vector: v[2],
        apparent_sidereal_time: v[3],
        ..Geocentric::default()
    }
}

fn site_of(v: &[f64; 10]) -> Site {
    Site {
        latitude: v[4],
        longitude: v[5],
        elevation: v[6],
        pressure: v[7],
        temperature: v[8],
        atmospheric_refraction: v[9],
    }
}

fn spa_topocentric_with(
    values: &[f64; 10],
    std_devs: &[f64; 10],
    corr: Correlation<'_, f64, 10>,
    strict: bool,
) -> Result<TopocentricP<10>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let seams = topo_seams();
    let plain = spa_topocentric(&geocentric_of(values), &site_of(values)).map(|t: Topocentric| {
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
    let spec = Spec {
        names: [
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
        ],
        ranges: [
            (None, None),
            (Some(-90.0), Some(90.0)),
            (Some(0.0), None),
            (None, None),
            (Some(-90.0), Some(90.0)),
            (Some(-180.0), Some(180.0)),
            (Some(-6_500_000.0), None),
            (Some(0.0), Some(5000.0)),
            (Some(-273.0), Some(6000.0)),
            (Some(-5.0), Some(5.0)),
        ],
    };
    multi(&spec, plain, &call, &seams, |x: &[f64; 10], sel| {
        let mut index = 0;
            let d = x.map(|value| {
                let dual = Dual::<10>::var(value, index);
                index += 1;
                dual
            });
        let (out, dec) = topocentric_dual(
            [d[0], d[1], d[2], d[3]],
            [d[4], d[5], d[6], d[7], d[8], d[9]],
            sel,
            0,
        );
        Model { out, dec }
    })
    .map(TopocentricP::from_array)
}

/// Calculates `spa_topocentric` for numbers with an uncertainty. Pass one [`Measured`] for
/// each of `right_ascension`, `declination`, `radius_vector` and `apparent_sidereal_time`,
/// and a [`SiteU`] for the site.
///
/// The model is the plain function on numbers with derivatives. The ranges are those of
/// [`spa_topocentric`]. All result angles are degrees.
///
/// # Usage
///
/// Use it to place one geocentric instant, with its uncertainty, at one site.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the errors of [`spa_topocentric`]; other variants name a bad
/// `std_dev` or input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::Site;
/// use ricemath_solar::position::SiteU;
/// use ricemath_solar::spa_topocentric::spa_topocentric_u;
/// use ricemath_solar::uncertain::Measured;
/// let site = Site { latitude: 39.74, longitude: -105.18, elevation: 1830.0, pressure: 820.0,
///     temperature: 11.0, atmospheric_refraction: 0.5667 };
/// let r = spa_topocentric_u(
///     Measured::new(202.0, 0.01)?, Measured::exact(-9.3), Measured::exact(0.996),
///     Measured::exact(318.0), &SiteU::exact(&site))?;
/// let _ = r.zenith;
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`spa_topocentric`] is the plain call; [`spa_topocentric_propagate`] is the other uncertain form.
pub fn spa_topocentric_u(
    right_ascension: Measured<f64>,
    declination: Measured<f64>,
    radius_vector: Measured<f64>,
    apparent_sidereal_time: Measured<f64>,
    site: &SiteU,
) -> Result<TopocentricU, UncertainError> {
    let all = [
        right_ascension,
        declination,
        radius_vector,
        apparent_sidereal_time,
        site.latitude,
        site.longitude,
        site.elevation,
        site.pressure,
        site.temperature,
        site.atmospheric_refraction,
    ];
    spa_topocentric_with(
        &all.map(|m| m.value()),
        &all.map(|m| m.std_dev()),
        None,
        false,
    )
    .map(TopocentricP::into_outputs)
}

/// Calculates `spa_topocentric` from arrays of values and standard deviations, with an
/// optional correlation matrix. The order is `right_ascension`, `declination`,
/// `radius_vector`, `apparent_sidereal_time`, `latitude`, `longitude`, `elevation`,
/// `pressure`, `temperature`, `atmospheric_refraction`.
///
/// # Usage
///
/// Use it when the inputs are correlated or when you need the gradients.
///
/// # Errors
///
/// [`UncertainError`] for a bad `std_dev` or correlation;
/// [`UncertainError::Plain`] for the errors of [`spa_topocentric`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::spa_topocentric::spa_topocentric_propagate;
/// let v = [202.0, -9.3, 0.996, 318.0, 39.74, -105.18, 1830.0, 820.0, 11.0, 0.5667];
/// let u = [0.01, 0.0, 0.0, 0.0, 0.01, 0.01, 0.0, 0.0, 0.0, 0.0];
/// let r = spa_topocentric_propagate(&v, &u, None)?;
/// let _ = r.zenith;
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`spa_topocentric`] is the plain call; [`spa_topocentric_u`] is the other uncertain form.
pub fn spa_topocentric_propagate(
    values: &[f64; 10],
    std_devs: &[f64; 10],
    correlation: Correlation<'_, f64, 10>,
) -> Result<TopocentricP<10>, UncertainError> {
    spa_topocentric_with(values, std_devs, correlation, true)
}
