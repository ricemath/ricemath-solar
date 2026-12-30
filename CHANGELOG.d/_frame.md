# Release notes

Optional `simd` no longer runs AVX2 or NEON kernels: they were slower than the scalar loop in all measured rows. The batch functions use the scalar kernel; scalar bits and errors are preserved.

## Unreleased

<!-- parts -->
- CI: the GitHub check runs with corrected tool versions.

- Python: `notebooks/first_steps.ipynb`, a first-steps notebook made by `tools/gen_notebook.py` from `notebooks/first_steps.md`, with its outputs stored. `tools/check_notebook.py` runs it against the package and compares each stored output and five anchor values with the fixtures. The gate runs both. The Colab link in `python/README.md` was not opened.
- Gate: the Ada package build and AUnit test steps fail with a `gprbuild` install instruction when `gprbuild` is missing, so the Ada tests cannot be silently skipped. The test runner output reports the AUnit test count.

- R: the install section of `r/README.md` works as written. The build command of the C library comes first, then `R CMD INSTALL r` with no variable in a checkout; a folder elsewhere sets the two variables with full paths. The gate installs with those commands into a temporary library, with neither variable set.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page that says the package is in preparation; the Languages line links to them.
- C library: the shared library names itself by its file name (SONAME on Linux, install name on macOS), so a program that links with it still starts when the library is installed in another folder. Test: `capi/tests/soname.rs`.
- C archives: every public header of `capi/include/` is in each archive (`ricemath_solar_bulk.h` was missing). The release workflow compiles each header alone and all together in C99 and C++11, and checks that each header is in the archive list. Test: `capi/tests/c_release_workflow.rs`.
- Packages: NOTICE now holds the licence texts of the crates that the compiled packages contain (`tools/third_party_notices.py`, checked by the gate). The wheel carries LICENSE-MIT, LICENSE-APACHE and NOTICE. NOTICE gives libm as MIT only.
- C, WebAssembly, Python, Java, MATLAB and both Excel add-ins: `panel_energy_day` returns the clear-sky energy of a panel for one local day. Excel returns nine cells; an absent peak hour is 0. There is no measured form. Excel tests compare every result with native Rust or C bits, including polar night.
- Go, Ada, JavaScript (WebAssembly) and the Excel add-in: `airmass_kasten1966`, `disc_kn` and `disc` (DISC model, Maxwell 1987), with pages and tests that replay the reference files.
- Rust: `whole_task::panel_energy_day`, the clear-sky energy of a panel in one day in one call, with the records `Panel`, `ClearSky` and `PanelEnergyDay`. It is not at the crate root and has no form for uncertain numbers. Test: `tests/whole_task.rs`.
- Gate and release CI: the crate package is unpacked in a new folder and its tests run there (gate: `tools/ci/package_test.sh` with only cargo and the C tools on PATH; release-ci: jobs native, Alpine and emulated). Tests that read files outside the package or start python3 stay in the repository and out of `include`.
- JavaScript (WebAssembly) and C#: statistics in the bulk call. JavaScript: `module.bulk(name, inputs, options)` with `summary`, `limits`, `histogram`, `groups`, `groupIds` and `firstRow`, a result field `stats`, and `module.mergeStats` and `module.freeStats`, over the new exports `rm_solar_wasm_bulk_call_stats`, `rm_solar_wasm_stats_*`. C#: optional named parameters on `Bulk.Call` (the same names), a `BulkStats` result and `Bulk.Merge`. The library calculates the statistics in the same pass; a call with no statistics is as before. Ada, Perl, COBOL and Excel list the statistics as missing. Tests: `wasm/tests/bulk.mjs`, `csharp/tests/BulkTests.cs`.
- R, MATLAB and Fortran: statistics in the bulk call, as optional arguments (R `summary`, `limits`, `histogram`, `first_row`, `values` and `bulk_stats_merge`; MATLAB name-value arguments and `ricemath_solar_bulk_merge`, MEX commands `bulk_stats` and `bulk_merge`; Fortran optional argument `stats`, `rm_solar_stats_setup` and `rm_solar_stats_merge`). The C library calculates them; a call with no statistics is as before. Groups are not in this part. Go, Java, JavaScript and C# follow below.
- Python: `call_array` and `call_batch` take the optional keywords `summary`, `limits`, `histogram`, `groups`, `values` (only `call_array`), `first_row` and `statistics`, and give a `Statistics` object with named fields and `merge`; the library calculates it in the same pass over the C function `rm_solar_bulk_call_stats`. A call with no such keyword is unchanged. New guide part "Statistics in the same call" with an example that the gate runs.
- Gate: the Ada gnatcheck step runs when the tool is in `$HOME/.local/opt/gnatcheck/gate-bin` (that folder is now put first on PATH); a finding or an unknown rule makes the gate red. `ada/gnatcheck.rules` has the four rules with the limit 20. The AUnit tests run when gprbuild is found; a missing AUnit is an error.
- C: `rm_solar_bulk_call_stats` and `rm_solar_bulk_call_stats_f32` run a bulk call with statistics (summary, limits, histogram, a summary for each group) through a `rm_solar_bulk_stats` structure whose first field is its size; NULL means none. `rm_solar_bulk_stats_merge` merges two structures. `first_row` keeps whole-file row numbers over chunks, and the result column may be absent. The statistics describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges. The calls that exist do not change. Tests: `capi/tests/bulk_stats.rs`.
- Rust: `bulk::call_batch_stats` and `call_batch_stats_f32` run a bulk call and fill `BulkStatistics` (summary, limits, histogram, a summary for each group) of the shared crate in the same pass. The result array may be absent (`None`), and a first row number keeps whole-file row numbers over chunks. Statistics from parts of the rows merge. The statistics describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges. The present calls do not change. C and Python parts follow in later tasks.
- Rust API change (for release 0.2.0; the package version does not change): `uncertain::Measured` is now the type of the shared crate `ricemath-core` (alias `num_core`), used in common by the ricemath libraries. Its fields are private: read `value()` and `std_dev()`. `Measured::new` gives the shared `num_core::measured::UncertainError`, which converts with `?` into the local `UncertainError` with the same texts. `uncertain::Fraction` is exported for `Measured::from_fraction`. Results, warnings, error texts and the C, WebAssembly and Python interfaces do not change.
- Go, Ada, JavaScript (WebAssembly) and the Excel add-in: the six single-diode functions `desoto_parameters`, `current_at_voltage`, `voltage_at_current`, `open_circuit_voltage`, `short_circuit_current` and `max_power_point`; the tests replay `tests/data/single_diode.tsv` and `single_diode_f32.tsv`. Present results do not change.
- CI: the GitHub `gate` workflow runs for pushes to `main`, `dev-*` and `release/**` and for tags, and for pull requests, not for each `task/...` branch push; a newer push cancels the older run of the same ref except for tags and `release/` refs.
- JavaScript (WebAssembly): bulk call `module.bulk(name, inputs)` with `Float64Array` columns, over the new exports `rm_solar_wasm_bulk_*` (one boundary crossing for a whole column; same table, codes and constant-input rule as Rust, C and Python). Docs: the guide `docs/guide/bulk-data.md` has a section for R, MATLAB, Go, JavaScript, Java, C# and Fortran; `docs/bulk-facts.json` lists these languages. Ada, Perl, COBOL and Excel list the bulk call as missing.
- C library: `rm_solar_airmass_kasten1966_u`, `rm_solar_airmass_kasten1966_f32_u`, `rm_solar_perez_components_u` and the two `_propagate` calls for `airmass_kasten1966` and `perez_components`. The gate fails when a Rust `_u` or `_propagate` function whose plain function is in the C header has no call in `ricemath_solar_uncertain.h`.
- Go: `PerezComponentsU` and `PerezComponentsPropagate`. `airmass_kasten1966` stays in the Go list of functions without a plain Go form.
- R: `airmass_kasten1966` and `perez_components` take classed uncertain arguments. Perl: `perez_components` takes `{ value, std_dev }` records; `airmass_kasten1966` does as well.
- Java and C#: `airmassKasten1966` / `AirmassKasten1966` for measured inputs. `perez_components` has three outputs and these two languages have no multi-output measured form yet.
- Go, Java and C#: bulk calls. Go has `BulkCall` in the pure Go package (40 of the 48 functions; the port lacks `airmass_kasten1966`, `disc_kn`, `disc`, `delta_t` and the four single-diode solvers) and in `solarcgo` (one C call for the whole column, all 48 functions). Java has `Bulk.call` and C# has `Bulk.Call`, each with one call of `rm_solar_bulk_call`. Same function table, row codes (0 ok, 1 invalid input, 2 no value, 3 other) and rule for an input of length 1 as the Rust, C and Python bulk calls; a failed row is NaN. The directories `go/`, `java/` and `csharp/` all exist, so no language is skipped. The shared docs and the other languages follow in later tasks.
- R, MATLAB and Fortran: bulk calls over the C library, one C call for a whole column (R `bulk_call`; MATLAB `ricemath_solar_bulk` and the MEX commands `bulk` and `bulk_calls`; Fortran module `ricemath_solar_bulk` with `rm_solar_bulk_column`). Same function table, row codes (0 ok, 1 invalid input, 2 no value) and rule for an input of length 1 as the Rust, C and Python bulk calls; a failed row is `NA` in R and NaN in MATLAB and Fortran. The directories `r/`, `matlab/` and `fortran/` all exist, so no language is skipped. The shared docs and the other languages follow in later tasks.
- Docs: guide `docs/guide/bulk-data.md` for the bulk call (examples that the gate runs), a bulk table in `docs/benchmarks.md` (command `tools/bench/bulk_bench.py`, bench `bulk_rows`) and `docs/bulk-facts.json` for the website; the user pages link to the guide.
- C and Python: bulk calls. C has `rm_solar_bulk_function_id`, `rm_solar_bulk_call` and `rm_solar_bulk_call_f32` (an input length of 1 is used for every row; the function numbers and row codes are those of the Rust table). Python has `call_batch` (buffer protocol, no package needed), `call_array` (lists, NumPy arrays and pandas columns; the optional extra `numpy`) and `bulk_function_id`, in the ctypes layer and the compiled module. The interpreter lock is released during the call. Plain calls do not change.
- Tests: tests that start another program (`python3`, `cc`, `c++`, `cobc`) now skip with a `SKIP:` line when it is missing, so `cargo test` needs only Rust. With `RICEMATH_REPO_TESTS=1` (set by `tools/gate.sh`) a missing program is an error.
- Rust: module `bulk` with the table `FUNCTIONS` (48 functions with real inputs and one real result), `call_batch` and `call_batch_f32` (one call for many rows, a status code for each row, an input of length 1 for every row), and the gate check `tools/check_bulk_table.py`. Plain calls and the `*_batch` functions do not change. C and Python forms follow in later tasks.
- C#: `Measured` and `UncertainResult`; an overload of `Solar` with the same name takes `Measured` arguments, and the class `Uncertain` has the `Propagate` methods over spans. Plain calls do not change. `SolarErrorKind` has the new kinds `InvalidStdDev`, `Unavailable` and `SeamJump`.
- Go: `U` and `Propagate` forms for `BolandDiffuseFraction`, `MaskingAngle`, `UnixToJulianDay`, `TrackerIdealRotation`, `AnalyticSunPosition` and `TrackerSurface`, and a coverage test that compares the C header with go/. Plain calls do not change. `SpaGeocentric` and `SunRiseTransitSet` still lack a form.
- Python: workflow jobs `sdist` (source package, installs with no built C library) and `freethreaded` (wheels for Python 3.14t); feature `free-threaded` of the pyo3 module; both build `extra-` artifacts that `publish` does not take.
- Excel XLL: `SOLAR.PEREZ_COMPONENTS` (three cells in one row); the replay test covers it. Its `_U` form is not offered: the C header has none.
- Rust: DISC decomposition `disc`, `disc_kn` and `airmass_kasten1966` (Maxwell 1987) in `decomposition`. Present results do not change.
- Rust: `transposition::perez_sky_diffuse` and `perez_components` (Perez 1990 sky diffuse model, eight clearness bins).
- Go, Ada, WebAssembly and JavaScript, and the Excel add-in: `perez_sky_diffuse` and `perez_components` (Perez 1990 sky diffuse model).
- Languages: the Perez functions in the C library, C#, Java, Python, Perl, MATLAB and Octave, R, Fortran and COBOL, and `perez_sky_diffuse` in the Excel XLL.
- Rust: module `single_diode` with `desoto_parameters`, `current_at_voltage`, `voltage_at_current`, `open_circuit_voltage`, `short_circuit_current` and `max_power_point` (single-diode model, De Soto parameters). New names only.
- C library, Python, C#, Java and Perl: the six `single_diode` functions, for `double` and `f32` (`rm_solar_desoto_parameters` and five more).
- MATLAB and Octave, R, Fortran, COBOL and the Excel XLL: the six `single_diode` functions, with tests that replay `tests/data/single_diode.tsv`.
- COBOL: user page `cobol/README.md`; `tools/gate.sh` now builds and runs the COBOL tests (fixture replay, errors, examples) and needs `cobc`. The f32 calls go through the generated C file `cobol/src/rmsolar_f32.c`, because GnuCOBOL passes a `COMP-1` value `BY VALUE` as a double. `delta_t` was already in COBOL; no function was missing.
- COBOL: copybook RMSOLAR-UNCERTAIN and program `cobol/src/rmsolar_u.cob` with one `-U` entry for every C `_propagate` function (value, standard deviation, note, optional gradient and correlation) and `RM-NOTE-TEXT-U`. Plain calls do not change.
- C release: archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows); the normal archives stay baseline. Each archive is replayed against the baseline results before packing.

- Excel: both add-ins have a `_U` function beside each function that has a measured form. The arguments are the inputs, then one standard deviation for each input; the result is a row of value, std_dev and note for each output. Existing formulas do not change.
- Fortran: module ricemath_solar_uncertain with measured types and same-name generic interfaces for every function that has a C _propagate function. Plain calls do not change.

- Python: every f64 function with a `_propagate` export accepts caller-owned uncertain scalars (objects with `nominal` and `std_dev`). Plain calls are unchanged. Multi-field results are `Uncertain*` records with `None` for unavailable fields and an `unavailable` mapping. `NearLimitWarning` reports near-limit results. The stubs have the plain signature first and an uncertain overload second.
- Java: `Solar` has `Measured` overloads with the same name for the in-scope functions; they return `UncertainResult` with value, standard deviation, gradient and warnings. A corner or input limit gives the result with a `near_limit` warning; a jump or a C error throws `SolarException` with the reason. Plain calls do not change. `ReferenceTest` replays `tests/data/uncertain_reference.tsv`.
- Ada: the user page `docs/ada.md` lists every function that has a `Measured` overload, with one plain call and one call with `Measured` inputs (written by `tools/gen_ada_uncertain_docs.py`). `tools/check_ada_uncertainty_coverage.py` compares the C header with `ada/`.
- Ada: the seven cell temperature models have `Measured` overloads with `Value`, `Std_Dev`, gradients, optional correlation and `Image` for notes. Plain calls do not change.

- Rust: `hour_angle`, `sunset_hour_angle`, `daily_extraterrestrial_horizontal`, `analytic_sun_position`, `spa_geocentric`, `solar_position` and `sun_rise_transit_set` have `_u` and `_propagate` forms for numbers with an uncertainty.
- JavaScript/TypeScript expose `deltaT`; both Excel add-ins expose `SOLAR.DELTA_T`.
- MATLAB and Octave expose `ricemath.solar.delta_t` for double and single inputs.
- Perl exposes `delta_t` and `delta_t_f32` as qualified calls over the C library.
- Python exposes `delta_t` and `delta_t_f32` through ctypes and the compiled module.
- `delta_t` gives delta-T (TT minus UT, seconds) for a decimal year with the NASA polynomials by year range. Values for future years are predictions.
- More Rust functions are available through their module paths. These calculate sunrise and sunset,
  simple Sun directions, daily sunlight energy, tracker movement and shade between panel rows.
- More models split sunlight into direct and scattered parts. New helpers combine measured sunlight
  parts or calculate a missing part.
- More models estimate scattered light on sloped panels, light entry losses and cell temperature.
- Go users can install the standard-library package with `go get ricemath.com/solar@latest`
  (v0.1.2 is released), or build it from a checkout. See [the Go guide](docs/go.md).
- C users can build static and shared libraries from a checkout. See [the C guide](docs/c-api.md).
- Perl, MATLAB and Octave, and Excel users can build the bindings from a checkout.
  See the [Perl](docs/perl.md), [MATLAB and Octave](docs/matlab.md),
  and [Excel](docs/excel.md) guides. These bindings have no package-registry release.

## Rust 0.1.2 and Python 0.1.2 — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Python 0.1.1 — 2026-12-11

- Install `pyrmathsolar` from PyPI to calculate Sun position, sunlight and panel temperature in Python.
- The Python interface provides the solar models with named inputs and errors.
  See [the Python guide](docs/python.md).

## JavaScript 0.1.1 — 2026-12-10

- Install `@ricemath/solar` from npm to use the solar models in JavaScript or TypeScript.
- The package includes WebAssembly calculations and TypeScript declarations.
  See [the JavaScript guide](wasm/js/README.md).

## Rust 0.1.1 — 2026-12-08

- Available on crates.io as `ricemath-solar` 0.1.1.
- Provides the Sun position, sunlight and temperature API described below.
  See [the Rust page](README.md) for installation and use.

## Rust 0.1.0 — 2026-12-08

The first Rust release provides 25 functions at the crate root:

- Convert dates and Unix time with `julian_day` and `unix_to_julian_day`.
- Find the Sun position with `spa_geocentric`, `spa_topocentric` and `solar_position`.
- Calculate panel alignment, air path and sunlight outside the atmosphere with
  `cos_angle_of_incidence`, `relative_air_mass`, `absolute_air_mass`
  and `extraterrestrial_irradiance`.
- Estimate clear-sky sunlight with `haurwitz_ghi` and `ineichen_perez`.
- Split sunlight into direct and scattered light with `clearness_index`,
  `erbs_diffuse_fraction` and `erbs`.
- Calculate sunlight on a sloped panel with `isotropic_sky_diffuse`, `ground_diffuse`,
  `beam_component` and `hay_davies_sky_diffuse`.
- Estimate light entry losses with `ashrae_iam`, `martin_ruiz_iam` and `physical_iam`.
- Estimate panel and cell temperature with `sandia_module_temperature`,
  `sandia_cell_temperature`, `faiman_temperature` and `pvsyst_temperature`.

Sun position and time use `f64`. The other functions accept `f32` or `f64`.
Errors identify invalid inputs or a result that has no finite value.
The library can run without the Rust standard library. It allocates no memory.
- Go uncertainty (smooth functions): core types, cell temperature and five smooth functions in go/. See docs/go.md.
- Review gate: `tools/gate.sh` with SKYBUILD_REVIEW_BASE runs only the steps of the languages that the change touches (tools/gate_scope.py). The merge gate runs every step.
