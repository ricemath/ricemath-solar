//! The topocentric part of the solar position algorithm (SPA) of Reda and Andreas (2004):
//! parallax, refraction, zenith and azimuth for a site.
//!
//! Status: planned. Row `SPA-TOPOCENTRIC` writes this module and its test file
//! `tests/spa_topocentric.rs`, and sets `status: implemented` in `spec/spa_topocentric.yaml`.
//! Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly; `f64` only, design point C2 of `PLAN.md`):
//!
//! ```text
//! pub fn spa_topocentric(geocentric: &Geocentric, site: &Site) -> Result<Topocentric, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, function `spa_topocentric`, one row per field of
//! [`crate::Topocentric`] (the column `variant` names the field). The arguments `a1` .. `a10`
//! are `right_ascension`, `declination`, `radius_vector`, `apparent_sidereal_time` of the
//! [`crate::Geocentric`] (the test sets the other fields to 0 with `Geocentric::default()`)
//! and the six fields of [`crate::Site`] in their order.
//!
//! The function reads only these four fields of `geocentric`. Inputs, checked in this order
//! (names as the fields): `right_ascension` finite; `declination` in `[-90, 90]`;
//! `radius_vector` finite and greater than 0; `apparent_sidereal_time` finite; `latitude` in
//! `[-90, 90]`; `longitude` in `[-180, 180]`; `elevation` at least `-6_500_000` and finite;
//! `pressure` greater than 0 and at most 5000; `temperature` in `[-273, 6000]`;
//! `atmospheric_refraction` in `[-5, 5]` (`crate::error::check_finite`, `check_range`,
//! `check_positive`).
//!
//! Method (all `f64` through the `Float` trait; keep the operation order: the fixture
//! tolerances were measured for it, `tools/oracle/formulas.py` function `spa_topocentric`):
//!
//! ```text
//! limit(x) = x - 360 * floor(x / 360)
//! (alpha, delta, R, nu) = the four geocentric fields; (phi_deg, sigma, E, P, T, refr) = site
//! H   = limit(nu + sigma - alpha)
//! xi  = radians(8.794 / (3600 * R));  phi = radians(phi_deg)
//! u   = atan(0.99664719 * tan(phi));  he = E / 6378140
//! x   = cos(u) + he * cos(phi);  y = 0.99664719 * sin(u) + he * sin(phi)
//! h = radians(H), d = radians(delta);  sx = x * sin(xi);  den = cos(d) - sx * cos(h)
//! dalpha = atan2(-sx * sin(h), den)                                       (radians)
//! d_t = atan2((sin(d) - y * sin(xi)) * cos(dalpha), den)                  (radians)
//! da = degrees(dalpha);  H_t = H - da;  h_t = radians(H_t)
//! e0  = degrees(asin(sin(phi) * sin(d_t) + cos(phi) * cos(d_t) * cos(h_t)))
//! de  = 0 when e0 < -(0.26667 + refr), else
//!       (P / 1010) * (283 / (273 + T)) * (1.02 / (60 * tan(radians(e0 + 10.3 / (e0 + 5.11)))))
//! e   = e0 + de
//! az  = limit(degrees(atan2(sin(h_t), cos(h_t) * sin(phi) - tan(d_t) * cos(phi))) + 180)
//! ```
//!
//! The result fields: `hour_angle` `H_t`, `right_ascension` alpha + da, `declination`
//! `degrees(d_t)`, `elevation_uncorrected` e0, `elevation` e, `zenith` 90 - e, `azimuth` az
//! (eastward from north). Each field must be finite (else `Error::NoValue`).
