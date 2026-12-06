# Post-0.1 expansion scope

This is a proposal, not a change to PLAN.md or authorization to implement a row.
Inputs read: AGENTS.md, PLAN.md (scope, C1–C12, adjustments and later list),
PROVENANCE.md, docs/sverif/dod.md, src/lib.rs and the existing spec/ files.
The done bar requires numerical validation, errors, both precisions where supported,
no_std, documentation and binding parity; a scalar Rust wrapper alone is not done.

SKIPPED: upstream downloads and adjacent-module docstrings. This session permits no
network access. No upstream package, source code or paper text was opened. Names and
motivations below come from repository specs and PLAN.md, not a verified upstream
inventory. In particular pvlib is not an oracle or a source for this proposal.
The previous done-bar inventory says 29 specs; the current spec/ has 19 files.
Its count is not used as an expansion requirement.

## Sources, licences and sizing

R means repository mathematics, under MIT OR Apache-2.0; write new implementations,
never translate upstream code. H means Hay and Davies (1980), as published, paper
citation only; S means Reda and Andreas (2004), as published, paper citation only;
K means King, Boyson and Kratochvil (2004), as published, report citation only.
These are named in PROVENANCE.md; their text is unread here. No permission to copy
paper tables or redistribute datasets is inferred from citation permission.
U means PLAN.md names the topic but the exact publication, version and licence
are unresolved: a source/licence check and an approved provenance entry must precede
research. No claim of a completed licence check is made for U.

O = independent mpmath 1.4.1 (BSD-3-Clause), 70 digits; X = numpy 2.5.5
(BSD-3-Clause) float64 textbook calculation or fluids 1.3.1 (MIT) values only for SPA;
P = properties. These pinned versions and licences come from PROVENANCE.md.
Every proposed function needs O, X and P; X plans below are not existing fixtures.
No numerical reference values or datasets are added here.

Sizes count medium rows, each limited to 40 minutes of implementation plus test work.
A scalar core/spec row plus an independent oracle/generator/fixture row is 2m.
B = 6m additional surface rows: C, wasm, Go pure, Go cgo, Python ctypes and pyo3.
Pyo3 is requested in the expansion sizing, not established as a shipped surface by
this input; its packaging and dependencies need owner approval before scheduling.
Each surface row includes fixture/error replay, docs and parity checks. Grouping
functions may reduce later estimates; these estimates do not assume such savings.
The done bar also mentions Perl, MATLAB, Excel and XLL: budget up to 4m more per
candidate if those are required. No binding is silently declared out of scope.

## Candidates

Signature sketches omit `pub fn` and use `T: Float`; all return crate Error on failure.
Units follow PLAN.md C2. Sketch types in the needs column require separate API approval.
No new runtime dependency is proposed. BUILD-4 is the only supplied catalog identifier;
other catalog identifiers must be obtained from the owner, not invented.

| ID | Kind / owner | Name and Rust signature sketch | User reason and its source | Source / licence | Oracle routes | Size | Needs / exclusion reason today |
|---|---|---|---|---|---|---|---|
| E01 | Convenience / BUILD-4 | `angle_of_incidence<T>(tilt:T, surface_azimuth:T, zenith:T, solar_azimuth:T) -> Result<T,Error>` | Users feeding IAM need degrees rather than a cosine (spec/geometry.yaml and spec/iam.yaml input forms). | R; O/X packages above | O acos of vector dot product; X numpy vectors; P normal, grazing, opposite normals | 2m+B=8m | No tools or data; choose endpoint accuracy bounds and root-export row. |
| E02 | Convenience / BUILD-4 | `solar_position_unix(seconds:f64, delta_t:f64, site:&Site) -> Result<Topocentric,Error>` | Timestamp users otherwise repeat the time conversion before every SPA call (spec/time.yaml and spec/position.yaml). | R, S; fluids 1.3.1 MIT values only | O independent epoch conversion plus SPA; X fluids; P equivalence to explicit composition | 2m+B=8m | No tools/data; define conversion overflow and epoch rounding policy. |
| E03 | Convenience / BUILD-4 | `poa_hay_davies<T>(tilt:T, surface_azimuth:T, zenith:T, solar_azimuth:T, dni:T, dhi:T, ghi:T, dni_extra:T, albedo:T) -> Result<T,Error>` | Plane-of-array temperature inputs need the sum of beam, sky and ground (spec/transposition.yaml and spec/cell_temperature.yaml). | R, H; O/X packages above | O independent three-term sum; X numpy textbook sum; P component sum and zero irradiance | 2m+B=8m | No data; nine-argument API may need an approved input struct and separate shared-API row. |
| E04 | Convenience / BUILD-4 | `sandia_cell_from_module<T>(module_temperature:T, poa_global:T, delta_t:T) -> Result<T,Error>` | A measured module temperature should not require re-estimating it from ambient weather (spec/cell_temperature.yaml formula). | R, K; O/X packages above | O affine correction; X numpy; P zero irradiance and inverse correction | 2m+B=8m | No tools/data; settle name, finite-output rule and validation order. |
| E05 | Sibling / BUILD-4 | `perez_sky_diffuse<T>(tilt:T, aoi:T, zenith:T, dni:T, dhi:T, dni_extra:T, air_mass:T) -> Result<T,Error>` | Users need the catalog's anisotropic sky model (PLAN.md adjustment 1). | U: exact Perez paper/coefficient edition and table terms unresolved | O coefficient-bin equations; X independent numpy; P night/zero and bin boundaries | 4m+B=10m | Read and cite selected table, check reuse terms, generate tables; original missing-table reason still holds. Split table/oracle/core/edges rows. |
| E06 | Sibling / BUILD-4 | `disc<T>(ghi:T, zenith:T, dni_extra:T, pressure:T) -> Result<Components<T>,Error>` | Users need the catalog's alternative to Erbs (PLAN.md adjustment 2). | U: DISC publication and empirical-table terms unresolved | O polynomial model; X independent numpy; P closure, caps and branch boundaries | 4m+B=10m | Read polynomial tables, select pressure/air-mass conventions and low-sun policy; original missing-table reason still holds. Split research/oracle/core/edges. |
| E07 | Sibling / BUILD-4 | `estimate_delta_t(year:f64) -> Result<f64,Error>` | SPA callers need TT minus UT when they do not have an observation (PLAN.md adjustment 4). | U: model publication, version and coefficient terms unresolved | O published piecewise model; X independent numpy; P interval joins and errors | 3m+B=9m | Pick date span and error budget; research/coefficient, oracle and core rows. Original explicit-input decision still holds; never silently substitute estimates. |
| E08 | Sibling / BUILD-4 | `linke_turbidity(latitude:f64, longitude:f64, day:f64, grid:&LinkeGrid) -> Result<f64,Error>` | Clear-sky users need a turbidity input provider (PLAN.md adjustment 5). | U: climatology dataset/version, attribution and redistribution terms require owner check | O interpolation on generated synthetic grids; X numpy; P knots, seams and poles | 4m+B=10m | LinkeGrid and external data ownership undecided; no bundled data or runtime I/O. Original absent-data reason still holds; split data policy/API/oracle/core. |
| E09 | Sibling / BUILD-4, possible separate PV crate | `single_diode_mpp<T>(photocurrent:T, saturation_current:T, resistance_series:T, resistance_shunt:T, n_vth:T) -> Result<(T,T),Error>` | A temperature/irradiance pipeline needs DC operating power (PLAN.md adjustment 3 and catalog scope). | U: implicit-equation and parameter-model publications/terms unresolved | O mpmath root plus independent maximum; X numpy bracketed solve; P residuals, bounds, zero light | 6m+B=12m | Solver/bracketing/convergence contract and crate owner decision; no new dependency. Original solver/parameter-model reason still holds; split research, solver, oracle, core, failures, parameter interface. Parameter models are scoped separately as E13. |
| E10 | Convenience / BUILD-4 | `sun_events_at_elevation(jd_0h_ut:f64, delta_t:f64, site:&Site, elevation:f64) -> Result<SunTimes,Error>` | Twilight users need a configurable horizon instead of the shipped fixed one (spec/sun_times.yaml). | R, S; fluids 1.3.1 MIT only for underlying SPA values | O independent event roots; X numpy roots from fluids SPA values; P event order and polar NoValue | 3m+B=9m | Define geometric versus apparent horizon and event precision; oracle/core/polar-edge rows. Sunrise itself is already implemented, so its old deferral no longer holds. |
| E11 | Adjacent / proposed PV-performance shelf, catalog ID needs owner | `spectral_factor<T>(absolute_air_mass:T, precipitable_water:T, coefficients:&[T]) -> Result<T,Error>` | Electrical yield users need spectral response after broadband irradiance (PLAN.md later list). | U: spectral model paper and coefficient/data terms require owner check | O selected model; X independent numpy; P normalization and model-domain errors | 4m+B=10m | Choose model, coefficient layout and owning crate; original later status holds. Research, API, oracle and core rows; no dependency on another crate. |
| E12 | Adjacent / proposed PV-loss shelf, catalog ID needs owner | `soiling_factor<T>(deposition:T, elapsed_days:T, cleaning_fraction:T) -> Result<T,Error>` | Yield estimates need attenuation between cleanings (PLAN.md later list). | U: model paper and environmental-data terms require owner check | O selected model; X independent numpy; P no deposition, cleaning and bounded loss | 4m+B=10m | Signature is only a placeholder until model chosen; original later status holds. Research, API, oracle and core rows; caller owns weather data and state. |

| E13 | Sibling / BUILD-4, same ownership decision as E09 | `desoto_parameters<T>(irradiance:T, cell_temperature:T, reference:&DesotoReference<T>) -> Result<DiodeParameters<T>,Error>` | Measured weather must become diode parameters before the solver can predict power (PLAN.md adjustment 3). | U: De Soto publication, reference-parameter database and data terms require owner check | O parameter equations; X independent numpy; P reference-condition recovery and physical parameter ranges | 4m+B=10m | Choose model edition, Kelvin/Celsius conversion and parameter structs; no bundled module database. Original parameter-model deferral still holds; research/API/oracle/core rows. |
| E14 | Sibling / BUILD-4 | `ineichen_perez_enhanced<T>(zenith:T, air_mass_absolute:T, linke_turbidity:T, altitude:T, dni_extra:T) -> Result<Components<T>,Error>` | Clear-sky comparisons may need the optional enhancement omitted from the existing model (PLAN.md adjustment 5). | R; Ineichen and Perez paper as published, citation only; exact enhancement formula/terms unread | O selected enhancement equations; X independent numpy; P closure and low-sun limits | 3m+B=9m | Read approved paper and verify formula, choose enhancement limits; original explicit omission still holds. Research/oracle/core rows; caller still supplies turbidity. |

The Python package and several language surfaces already exist; calculator pages,
platform verification and comparisons from the later list are delivery/verification
work rather than mathematical candidates. They are not counted as new functions.
Batch forms are deferred until output-buffer/error semantics and binding demand are
known; a slice API would add ABI design work without a new mathematical capability.

## Draft contracts and delivery constraints

Drafts E01–E04 live in proposed/ and mirror the existing spec field names with
`status: proposed`. Their fixture paths and test names describe future artifacts;
none is created by this row. Formulas derive from repository specs, not unread papers.
Implementers must first assign independent oracle and fixture work to an authorized
row: ordinary function rows cannot edit tools/, tests/common/ or generated fixtures.
Likewise root re-exports, shared types and bindings need their own authorized rows.
Bounds must be established from independent rounded-input mirrors before Rust replay,
using PLAN.md C8 and generated per-row tolerances; never widen a test to fit code.
D45 precision policy follows the existing operation/model distinction. Both types,
non-finite inputs, validation order, finite-result overflow and no_std need coverage.
Every new test runs under one minute. No whole-board read, Petri change, runtime file
access, new dependency, publication or change to the release plan is authorized.

## Ranked list and decisions before work starts

1. E04 — [sandia_cell_from_module](proposed/sandia_cell_from_module.yaml): approve name, error order and oracle/generator row; smallest useful input-form gap.
2. E02 — [solar_position_unix](proposed/solar_position_unix.yaml): approve conversion rounding, error naming and binding parity scope.
3. E01 — [angle_of_incidence](proposed/angle_of_incidence.yaml): approve conditioning-aware endpoint tolerances and export placement.
4. E03 — [poa_hay_davies](proposed/poa_hay_davies.yaml): choose nine scalars versus shared input struct and confirm overflow policy.
5. E10 — decide horizon convention, polar behavior and root-versus-interpolation accuracy.
6. E05 — select coefficient edition and confirm table reuse terms before research rows.
7. E06 — approve DISC source/tables, pressure convention and low-sun limits.
8. E07 — choose delta-T model, supported years and estimation-error disclosure.
9. E09 — choose solar versus separate PV crate, solver contract and parameter-model scope.
10. E13 — select De Soto edition, parameter types and reference-data policy alongside E09.
11. E14 — verify enhancement formula and approve low-sun limits.
12. E08 — approve data licence, grid API and owner-supplied dataset policy.
13. E11 — identify catalog owner and spectral paper/coefficient terms.
14. E12 — identify catalog owner, deposition/cleaning model and data terms.
