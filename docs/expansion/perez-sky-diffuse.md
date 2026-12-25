# Perez sky diffuse (Rust)

Date: 2026-12-24. Result: `perez_sky_diffuse`, `perez_components`, and the uncertain forms of the first.

## Search

Searched `src/` by name (`perez`). Only `ineichen_perez` (clear sky) existed. No Perez 1990 transposition
was present. The code is written from the equations in the task text (Sandia PV Performance Modeling
Collaborative page "Perez Sky Diffuse Model", Tables 1 and 6 of Perez et al., Solar Energy 44 (1990) 271).
No source code of another library was read.

## New signatures (module `transposition`)

```rust
pub struct PerezComponents<T> { pub isotropic: T, pub circumsolar: T, pub horizon: T }

pub fn perez_components<T: Float>(surface_tilt: T, surface_azimuth: T, solar_zenith: T,
    solar_azimuth: T, dni: T, dhi: T, dni_extra: T, airmass_absolute: T)
    -> Result<PerezComponents<T>, Error>

pub fn perez_sky_diffuse<T: Float>(surface_tilt: T, surface_azimuth: T, solar_zenith: T,
    solar_azimuth: T, dni: T, dhi: T, dni_extra: T, airmass_absolute: T) -> Result<T, Error>

pub fn perez_sky_diffuse_u<T: Float>(Measured<T> x 8) -> Result<Uncertain<T>, UncertainError>
pub fn perez_sky_diffuse_propagate<T: Float>(values: &[T; 8], std_devs: &[T; 8],
    correlation: Option<&[[T; 8]; 8]>) -> Result<Propagated<T, 8>, UncertainError>
```

Units: degrees for angles, W/m² for `dni`, `dhi`, `dni_extra` and the result, no unit for
`airmass_absolute`. Ranges: tilt and zenith `[0, 180]`, azimuths `[-360, 360]`, `dni`, `dhi` and
`airmass_absolute` at least 0, `dni_extra` above 0. Errors: `Error::InvalidInput` (first bad argument in
order) and `Error::NoValue` for a nonfinite result. `dhi = 0` gives 0. The three parts add up to the result
before the clamp: a sum below 0 gives 0 in `perez_sky_diffuse`. The model jumps where the clearness `e`
crosses a bin bound (a value equal to a bound is in the higher bin). `f32` and `f64` share one generic code.

## Measured accuracy

`tests/perez_sky_diffuse.rs` replays about 600 rows for each type from `tests/data/perez_sky_diffuse.tsv`
and `perez_sky_diffuse_f32.tsv` (made by `tools/oracle/gen_perez.py`: mpmath at 70 digits, and a numpy
mirror that shares no code with the crate). Every row passes `|y - o| <= k eps scale` with `k` a power of
two from 16 up, set from the numpy mirror error. The rows include each of the eight bins, the value at and
just below each bound, a negative sum, `dhi = 0`, and one invalid input for each limited argument.

## What was left out

| Item | Status | Reason |
|---|---|---|
| `perez_components` uncertain forms | left out | It has three outputs; the sum has the forms and covers the useful case. |
| `_f32` named functions | not needed | The functions are generic over `f32` and `f64`, like `reindl_sky_diffuse`. |
| C API, other languages | done later | The task SOLAR-PEREZ-SKY-DIFFUSE-C-BINDINGS added them (see below). |
| Other Perez coefficient sets (1988, Allen) | left out | Not in the task text; no source was read. |

## Languages that have the functions now

The C library (`rm_solar_perez_sky_diffuse`, `rm_solar_perez_components`, each with `_f32`, and the uncertain
forms of the sum), C#, Java, Python, Perl, MATLAB and Octave, R and Fortran have both functions. COBOL has both
in the library and its `_f32` wrapper; its page names `perez_components` as not offered in the replay table.
The Excel XLL has `SOLAR.PEREZ_SKY_DIFFUSE` only: `perez_components` has three outputs and the XLL has no
shape for that. The replay tests of COBOL and the XLL read the WebAssembly function list, which does not hold
the Perez functions; the WebAssembly module is outside this task.

The task SOLAR-PEREZ-SKY-DIFFUSE-NATIVE-PORTS added both functions to Go, Ada, WebAssembly and JavaScript,
and the Excel add-in (`SOLAR.PEREZ_SKY_DIFFUSE` returns one number; `SOLAR.PEREZ_COMPONENTS` returns one row of three).
