//! Incidence angle modifiers (IAM): the ASHRAE model, the Martin and Ruiz model and the
//! physical (Fresnel and absorption) model.
//!
//! Status: planned. Row `INCIDENCE-ANGLE-MODIFIERS` writes this module and its test file
//! `tests/iam.rs`, and sets `status: implemented` in `spec/iam.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn ashrae_iam<T: Float>(aoi: T, b0: T) -> Result<T, Error>
//! pub fn martin_ruiz_iam<T: Float>(aoi: T, a_r: T) -> Result<T, Error>
//! pub fn physical_iam<T: Float>(aoi: T, n: T, extinction: T, thickness: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, checked in the order of the arguments: `aoi` (the angle of incidence, degrees) in
//! `[0, 180]`; `b0` in `[0, T::MAX]`; `a_r` finite and greater than 0; `n` (refractive index)
//! in `[1, T::MAX]`; `extinction` (1/m) and `thickness` (m) in `[0, T::MAX]`.
//!
//! Method (keep the operation order: the fixture tolerances were measured for it,
//! `tools/oracle/formulas.py`):
//!
//! ```text
//! every model: aoi >= 90: 0
//! ashrae_iam:      t = radians(aoi), s = sin(t / 2);  max(1 - b0 * (2 * (s * s)) / cos(t), 0)
//! martin_ruiz_iam: ct = cos(radians(aoi));  exp_m1(-(ct / a_r)) / exp_m1(-(1 / a_r))
//! physical_iam:    aoi == 0: 1; else
//!   t = radians(aoi), tr = asin(sin(t) / n)
//!   sm = sin(tr - t), sp = sin(tr + t), tm = tan(tr - t), tp = tan(tr + t)
//!   rs = (sm * sm) / (sp * sp);  rp = (tm * tm) / (tp * tp)
//!   sh = sin(tr / 2)
//!   absorb = exp(-(extinction * thickness) * (2 * (sh * sh)) / cos(tr))
//!   n1 = n + 1
//!   absorb * (1 - (rs + rp) / 2) * ((n1 * n1) / (4 * n))
//! ```
//!
//! The form `2 sin^2(t / 2) / cos t` is the stable form of `1 / cos t - 1`; in
//! `physical_iam` the absorption ratio `exp(-K L / cos tr) / exp(-K L)` and the normal
//! transmission `1 - ((n - 1) / (n + 1))^2 = 4 n / (n + 1)^2` are written in their stable
//! forms. Each value goes through `crate::error::value`.
