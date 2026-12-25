# PLAN: ricemath-solar

Status 2026-12-01: all rows of release 0.1 are done; the owner publishes
(`docs/release-checklist-0.1.md`). The
rows below were drafted for the SkyBuild project `solar` of this repository; a row key is written here by its
tail (the service adds the project prefix `SOLAR-`). Nothing is published. Plan source: the owner's
`ricemathplan` directory (domains/build-heat-building-physics.md row BUILD-4; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md section 1).

## Scope of release 0.1

- Time: the Julian day of a calendar date (Julian calendar before 1582-10-15, Gregorian after) and of a
  Unix time. `f64` only.
- The solar position algorithm (SPA) of Reda and Andreas (2004), from the equations of the paper (not from
  the NREL C code): the geocentric part (heliocentric coordinates, nutation, obliquity, aberration,
  apparent sidereal time, right ascension, declination, equation of time), the topocentric part (parallax,
  hour angle, elevation, refraction, zenith, azimuth) and both in one call. `f64` only.
- For `f32` and `f64`: the cosine of the angle of incidence, the Kasten and Young relative air mass, the
  absolute air mass, the extraterrestrial irradiance (Spencer); clear sky (Haurwitz; Ineichen and Perez);
  the clearness index and the Erbs decomposition; transposition (isotropic and Hay-Davies sky diffuse,
  ground-reflected, beam); incidence angle modifiers (ASHRAE, Martin and Ruiz, physical); module and cell
  temperature (Sandia module and cell, Faiman, PVsyst).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate; dependency `libm` only, no dev-dependency; lint
standard v1 from the first commit.

Adjustments to the plan row BUILD-4 (2026-12-01, owner may change):

1. Transposition: Hay-Davies, not Perez. The Perez model needs its table of brightness coefficients (several
   published sets), and no source text was on the machine of the seed. Perez is a later row that reads and
   cites the coefficient table.
2. Decomposition: Erbs only. DISC needs its empirical polynomial tables (same reason). DISC is later.
3. The single-diode PV model is not in 0.1: it needs a solver for the implicit diode equation and the
   parameter models (De Soto and others). It is a later release (or a crate of its own).
4. The SPA is `f64` only: a Julian day near 2.45e6 in `f32` has a resolution of 0.25 day. `delta_t` is an
   input of the SPA; the function `delta_t(year)` (row SOLAR-DELTA-T-RS) gives a model value.
5. The Ineichen and Perez model is without the Perez enhancement factor and takes the Linke turbidity as an
   input: there is no Linke turbidity climatology (a data file) in 0.1.
6. The plan row says "verify spa crates first": no crate registry was searched (no network in the seed
   session). The owner may check this before the first publish.
7. pvlib is not installed where the fixtures were made: route X of the solar position is the Python
   package fluids (MIT, its SPA functions called for values, source not read); route X of the other
   functions is numpy float64 of the textbook forms; route S (an independent mpmath calculation) is the
   main second route.

Later, not in 0.1: Perez transposition and DISC decomposition (with their tables), the other
parameter models (the single-diode model with the De Soto parameters is in `src/single_diode.rs`), a Linke turbidity climatology,
spectral and soiling models, the Python package (its own repository), calculator pages, other
languages, a comparison with pvlib or printed tables, the platform matrix of the owner decision of
2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `DEG_TO_RAD`, `RAD_TO_DEG`, `NAN`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations the functions need (`abs`, `min`, `max`, `floor`, `sqrt`, `powf`, `exp`, `exp_m1`, `ln`, `ln_1p`, the trigonometric functions, `radians`, `degrees`, conversions `from_f64`, `to_f64`). All transcendental operations go through `libm`. |
| C2 | Units: angles in degrees (zenith from the vertical; azimuth eastward from north, the SPA azimuth in `[0, 360)`); irradiance in W/m^2; temperature in degrees Celsius; wind speed in m/s; pressure in Pa for `absolute_air_mass`, in millibar for `Site::pressure` (as the paper has it); time as a Julian day in UT and `delta_t = TT - UT` in seconds. The SPA functions are `f64` only (adjustment 4). |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` (the name of the argument or struct field) and `NoValue { reason }` (the inputs are valid but no finite value exists, for example the air mass at a zenith above 90 degrees). Input rules are checked first, in the order of the arguments; each stub doc gives its rules. Helpers: `crate::error::{check_finite, check_range, check_half_open, check_positive, value}`. |
| C4 | Plain structs with public fields, `Clone`, `Copy`, `Debug`, `Default`, `PartialEq`: `Site { latitude, longitude, elevation, pressure, temperature, atmospheric_refraction }`, `Geocentric` (11 fields), `Topocentric { hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth }`, `Components<T> { ghi, dni, dhi }` (`src/types.rs`). |
| C5 | The functions are free functions with unique names, so the crate root can re-export all of them. One public module per row, declared in the seed. A stub holds only its doc (row, signatures, input rules, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |
| C6 | The SPA periodic terms are generated data (`src/generated/spa_terms.rs`, from `tools/oracle/spa_terms.py`): `L_TERMS` (6 powers), `B_TERMS` (2), `R_TERMS` (5) as `[a, b, c]` rows and 63 nutation rows `[y0, y1, y2, y3, y4, a, b, c, d]`. The module is private, declared at the end of `src/spa_geocentric.rs` with `#[path]`; its `dead_code` expect attribute goes away with the row `SPA-GEOCENTRIC`, so no function row edits `src/lib.rs`. |
| C7 | Stable forms. Each stub doc states the method to write, step by step, in the order of operations of the oracle mirror. Where the textbook form cancels, the method does not: `cos^2(b / 2)` and `sin^2(b / 2)` for `(1 +- cos b) / 2`; `2 sin^2(t / 2) / cos t` for `1 / cos t - 1`; `exp_m1` in Martin and Ruiz; the normal transmission `4 n / (n + 1)^2`; `dhi = ghi q` in Ineichen and Perez; the clamp of the cosine of the angle of incidence to `[-1, 1]`. |
| C8 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale` is `|o|` (Julian day); `max(|o|, floor) + |jd do/djd|` for the SPA fields (`floor` 360 for the angles in `[0, 360)`, 90 for the others in degrees, 1 for the radius vector, 20 for the equation of time, 0.01 for the nutation and 0.001 for the heliocentric latitude; the second term is the rounding of `jd`); `|o| + sum |a do/da|` (a relative rounding of each input) for the other functions, with a smooth form at the kinks of a `max` and an absolute part `eps dhi` or `eps ghi albedo` for the half-angle forms. `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/formulas.py`, numpy, same type), at least 16, per function and variant. In the seed `k = 16` except: `erbs` 512 (dni: the division by `cos z` near 87 degrees), `relative_air_mass` and `erbs_diffuse_fraction` 64, `spa_geocentric` up to 128 (equation of time), `solar_position` up to 64, `hay_davies_sky_diffuse` 32, `ineichen_perez` 32 (f32). |
| C9 | Fixtures: one file pair `tests/fixtures/values.tsv` (2941 rows) and `values_f32.tsv` (1994 rows, no SPA and no time rows) for all 25 functions, columns `function variant a1 .. a10 error o o_dec scale k x mono`. Grids: 28 calendar dates (with the calendar reform, leap days, the years -2000 to 6000), 8 Unix times; 14 instants from -2000 to 6000 with their `delta_t` at 6 sites (equator, a high latitude, 89.99 degrees, a site at 3640 m, a site below sea level); angle grids with the ends 0, 90 and 180 degrees and the hard cases below; input error rows for every argument. |
| C10 | The crate is `no_std` without the default feature `std`; tests in `src/` use only `core` and the `Float` trait. Lint standard v1: two exceptions in the seed, both in `tools/lint/baseline.txt`: the narrowing cast of `f64` to `f32` in `src/float.rs`, and the `dead_code` of the generated tables in `src/spa_geocentric.rs` (removed by `SPA-GEOCENTRIC`, which also removes its baseline line). |
| C11 | Test helpers: `tests/common/mod.rs` reads a fixture file and replays one function through a closure `|variant, args| -> Result<T, Error>`; for a struct result the test file picks the field named by `variant`. `replay` returns `(rows, error_rows, largest error in units of eps scale)`. |
| C12 | Route X of the SPA: the functions of `fluids.optional.spa` (called), all within 1e-6 degrees of route O; the replay check is `|y - x| <= k eps scale + |x - o|`. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites its paper with
`read: none` and no locator. The SPA term tables were written from memory and checked by values (see
`PROVENANCE.md`). No code of another solar library was read or copied.

| Route | What | Where |
|---|---|---|
| O | The method of each function in mpmath at 70 digits (`tools/oracle/formulas.py`, the same text as the float mirror over another backend) | the `o` column |
| S | An independent mpmath calculation: the SPA term sums in reverse order and the equatorial and horizon coordinates by rotations of unit vectors; the vector form of the angle of incidence; the textbook forms at 100 digits (the half-angle forms, the expanded Erbs polynomial, `ghi - dni cos z`); an independent day count for the Julian day. The generator stops when O and S differ by more than 1e-45 relative (largest difference: 1.07e-69) | the generator only |
| X | The fluids SPA functions (called) for the solar position; numpy float64 of the textbook forms for the other functions where a textbook form exists (an `x` farther than 1e-6 scale from `o` is dropped) | the `x` column |
| P | Properties: the `mono` column (monotonic groups), sums of components (`ghi = dni cos z + dhi`), limits (horizontal and vertical planes, aoi 0 and 90 degrees, zero irradiance), symmetries, f32 against f64 | `tests/common/`, the test files |

Hard cases in the fixtures: a tilt of 1e-6 degrees (ground-reflected: the textbook form loses all digits)
and of 179.9999 degrees (isotropic sky diffuse); an angle of incidence of 1e-6 degrees (ASHRAE); a zenith
near 87 and 90 degrees (Erbs, air mass); clearness indices next to the Erbs breakpoints 0.22 and 0.8 (no row
on a breakpoint); the calendar reform (1582-10-04 and 1582-10-15), year 0 and negative years; the ends of the
SPA time range (-2000 and 6000) with a large `delta_t`; a site at latitude 89.99 degrees. `tests/replay_guard.rs`
proves that the textbook ground-reflected form fails the bounds.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `src/generated/` or `tests/common/`. The tolerances
of the stub functions are set from a float mirror of the stated method, not from the code of the row. If a
row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (variant, arguments), the largest measured error in units of
the fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `time`, `geometry`, SPA tables, oracle, fixtures, stubs, specs, gate | - |
| SPA-GEOCENTRIC | `spa_geocentric`: 1 function | - |
| SPA-TOPOCENTRIC | `spa_topocentric`: 1 function | - |
| CLEAR-SKY | `clearsky`: 2 functions | - |
| DECOMPOSITION-ERBS | `decomposition`: 3 functions | - |
| TRANSPOSITION-HAY-DAVIES | `transposition`: 4 functions | - |
| INCIDENCE-ANGLE-MODIFIERS | `iam`: 3 functions | - |
| CELL-TEMPERATURE | `cell_temperature`: 4 functions | - |
| SOLAR-POSITION | `position`: 1 function | the two SPA rows |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 25 functions (20 also in f32), error details, generated header, C test, fixture replay through C, input checks, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -5 | WebAssembly module `wasm/`, JavaScript wrapper and declarations, fixture replay, docs/wasm.md and checked Node example | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python package `python/ricemath_solar` using ctypes over the C library, fixture replay, thread checks, docs/python.md and checked example | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so the seven
rows without a dependency run in parallel without conflicts. Every row text says: this crate follows lint
standard v1 (`tools/lint/`); new code passes it, and no row weakens `tools/lint/` or the lint tables.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses the C library of the host for the transcendental functions, the crate uses `libm`; the factor 4
  covers the difference.
- The SPA term tables are from memory, checked by values against fluids (largest difference 1.4e-7
  degrees over all rows, from the float64 rounding of fluids at far dates); the paper was not read.
- No comparison with pvlib or with printed tables (not installed, not read, nothing downloaded).
- The Python lint baseline (`tools/lint/ruff-baseline.toml`) lists findings of the two generator files
  (long lines, many arguments, complex functions); the gate files are clean. A later tools row may shrink it.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
