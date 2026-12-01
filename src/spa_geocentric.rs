//! The geocentric part of the solar position algorithm (SPA) of Reda and Andreas (2004).
//!
//! Status: planned. Row `SPA-GEOCENTRIC` writes this module and its test file
//! `tests/spa_geocentric.rs`, and sets `status: implemented` in `spec/spa_geocentric.yaml`.
//! Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly; `f64` only, design point C2 of `PLAN.md`):
//!
//! ```text
//! pub fn spa_geocentric(jd: f64, delta_t: f64) -> Result<Geocentric, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, function `spa_geocentric`, one row per field of
//! [`crate::Geocentric`] (the column `variant` names the field).
//!
//! Inputs, checked in this order with `crate::error::check_range`: `jd` (the Julian day, UT)
//! in `[990_557.5, 3_912_880.5]` (from -2000-01-01 to 6001-01-01, the range of the
//! algorithm), name `"jd"`; `delta_t` (TT - UT in seconds) in `[-8000, 8000]`, name
//! `"delta_t"`.
//!
//! The periodic terms are in the private child module `spa_terms` declared at the end of this
//! file (`L_TERMS`, `B_TERMS`, `R_TERMS`, `NUTATION`; the file `src/generated/spa_terms.rs`
//! is generated: do not edit it). This row removes the `dead_code` expect attribute of that
//! declaration (the tables are no longer dead code) and the line `src/spa_geocentric.rs 1` of
//! `tools/lint/baseline.txt` (the list of lint exceptions only shrinks): that one line is the
//! only change outside the file set of the row.
//!
//! Method (all `f64` through the `Float` trait; keep the operation order: the fixture
//! tolerances were measured for it, `tools/oracle/formulas.py` function `spa_geocentric`):
//!
//! ```text
//! limit(x)  = x - 360 * floor(x / 360)
//! poly(x, [c0, c1, .., cn]) = Horner: t = 0; for c from cn down to c0: t = t * x + c
//! series(T) = Horner over the powers: t = 0; for i from the last table down to 0:
//!             t = t * jme + S_i, S_i = sum of a * cos(b + c * jme) over the rows in order
//!             (start 0); result t / 1e8
//! jde = jd + delta_t / 86400
//! jc  = (jd - 2451545) / 36525;  jce = (jde - 2451545) / 36525;  jme = jce / 10
//! L = limit(degrees(series(L_TERMS)));  B = degrees(series(B_TERMS));  R = series(R_TERMS)
//! theta = limit(L + 180);  beta = -B
//! X0 = poly(jce, [297.85036, 445267.111480, -0.0019142, 1 / 189474])
//! X1 = poly(jce, [357.52772, 35999.050340, -0.0001603, -(1 / 300000)])
//! X2 = poly(jce, [134.96298, 477198.867398, 0.0086972, 1 / 56250])
//! X3 = poly(jce, [93.27191, 483202.017538, -0.0036825, 1 / 327270])
//! X4 = poly(jce, [125.04452, -1934.136261, 0.0020708, 1 / 450000])
//! for each row [y0, y1, y2, y3, y4, a, b, c, d] of NUTATION in order:
//!     arg = 0; arg = arg + y_i * X_i for i = 0..4;  r = radians(arg)
//!     dpsi = dpsi + (a + b * jce) * sin(r);  deps = deps + (c + d * jce) * cos(r)
//! dpsi = dpsi / 36000000;  deps = deps / 36000000
//! eps = poly(jme / 10, [84381.448, -4680.93, -1.55, 1999.25, -51.38, -249.67, -39.05,
//!                       7.12, 27.87, 5.79, 2.45]) / 3600 + deps
//! dtau = -20.4898 / (3600 * R);  lambda = theta + dpsi + dtau
//! nu0 = limit(280.46061837 + 360.98564736629 * (jd - 2451545)
//!             + jc * jc * (0.000387933 - jc / 38710000))
//! e = radians(eps);  nu = nu0 + dpsi * cos(e)
//! l = radians(lambda), b = radians(beta)
//! alpha = limit(degrees(atan2(sin(l) * cos(e) - tan(b) * sin(e), cos(l))))
//! delta = degrees(asin(sin(b) * cos(e) + cos(b) * sin(e) * sin(l)))
//! M = limit(poly(jme, [280.4664567, 360007.6982779, 0.03032028, 1 / 49931, -(1 / 15300),
//!                      -(1 / 2000000)]))
//! E = 4 * (M - 0.0057183 - alpha + dpsi * cos(e));  E > 20: E - 1440;  E < -20: E + 1440
//! ```
//!
//! A fraction `1 / n` is the `f64` division of the two literals. The result fields:
//! `heliocentric_longitude` L, `heliocentric_latitude` B, `radius_vector` R,
//! `nutation_longitude` dpsi, `nutation_obliquity` deps, `true_obliquity` eps,
//! `apparent_longitude` lambda, `apparent_sidereal_time` nu, `right_ascension` alpha,
//! `declination` delta, `equation_of_time` E (minutes). Each field must be finite (else
//! `Error::NoValue` through `crate::error::value`).

#[expect(
    dead_code,
    reason = "row SPA-GEOCENTRIC reads these tables and removes this attribute"
)]
#[path = "generated/spa_terms.rs"]
mod spa_terms;
