//! The solar position of a site at an instant: the two parts of the solar position algorithm
//! in one call.
//!
//! Status: planned. Row `SOLAR-POSITION` writes this module and its test file
//! `tests/position.rs`, and sets `status: implemented` in `spec/position.yaml`. That row
//! depends on the rows `SPA-GEOCENTRIC` and `SPA-TOPOCENTRIC`. Nothing else is in this file
//! yet.
//!
//! Function to write (keep the signature exactly; `f64` only, design point C2 of `PLAN.md`):
//!
//! ```text
//! pub fn solar_position(jd: f64, delta_t: f64, site: &Site) -> Result<Topocentric, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, function `solar_position`, one row per field of
//! [`crate::Topocentric`]. The arguments `a1` .. `a8` are `jd`, `delta_t` and the six fields of
//! [`crate::Site`] in their order.
//!
//! Method: `crate::spa_topocentric::spa_topocentric(&crate::spa_geocentric::spa_geocentric(jd,
//! delta_t)?, site)`. The inputs are checked by the two parts (first `jd` and `delta_t`, then
//! the site). Route X of the fixture rows is the Python package fluids (its functions of the
//! same algorithm, called for values; its source was not read).
