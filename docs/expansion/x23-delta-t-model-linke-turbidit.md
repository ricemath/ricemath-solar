# X23: delta-T model, Linke turbidity climatology, spectral and soiling models

Date: 2026-12-15. Result: no function built; nothing else changed.

## Search

Searched `src/` by name (`delta_t`, `linke`, `soiling`, `spectral`). Only `delta_t` as an input of
`solar_position` and `spa_geocentric`, and `linke_turbidity` as an input of `ineichen_perez`
(`src/clearsky.rs`) exist. No model for any of the four items exists. `PLAN.md` (adjustments 4 and 5, and
"Later, not in 0.1") records them as later rows, not as dropped.

## Status of each item

| Item | Status | Reason |
|---|---|---|
| Delta-T model (polynomial fits of TT minus UT) | left out | Needs published coefficient sets by year range. No paper text is on the machine (`AGENTS.md` 4.2: never write a locator or value not read), and a coefficient typed from memory could be wrong. |
| Linke turbidity climatology | left out | It is a gridded data table. `AGENTS.md` 1.1 allows only sources in `PROVENANCE.md`, and the task bars a table with no clear licence. No licence was checked, and no data file is on the machine. |
| Spectral models (air-mass spectral mismatch) | left out | Needs published coefficient sets per module type; none was read. |
| Soiling models | left out | Needs the published model forms and parameters; none was read. |

## Why tests cannot be written now

`AGENTS.md` 2 bars typed fixture values and bars rows from editing `tools/` and `tests/fixtures/`. Independent
reference values (route S, mpmath) come only from `tools/oracle/gen_fixtures.py`. A row that adds one of
these functions needs, first: (1) a row in `PROVENANCE.md` for each paper, with the paper text on the machine;
(2) an oracle formula in `tools/oracle/formulas.py` and regenerated fixtures; (3) a `spec/<module>.yaml`
and a stub with the signatures. Then the function row can follow the usual one-file-set rule.

## Public functions added

None. Later tasks for other languages have nothing to port from this item.

## C ABI and wasm/TypeScript

Date: 2026-12-15. Nothing is built for this item, so `capi/` and `wasm/` get no export for it; no code changed.

## Python

Date: 2026-12-15. Nothing is built for this item, so `python/` (ctypes and pyo3) gets no binding for it; no code changed.

## Go

Date: 2026-12-16. Nothing is built for this item, so `go/` gets no port for it; no code changed.

## Ada and Perl

Date: 2026-12-16. Nothing is built for this item, so `ada/` and `perl/` get no port or binding for it; no code changed.

## MATLAB/Octave and Excel (Office.js and XLL)

Date: 2026-12-16. Nothing is built for this item, so `matlab/`, `excel/` (Office.js) and `excel-xll/` get no port or binding for it; no code changed.

## Delta-T model built (Rust)

Date: 2026-12-22. Row SOLAR-DELTA-T-RS. The delta-T item above is now built; the Linke turbidity, spectral and soiling items stay left out for the reasons in the table.

Source: NASA, Polynomial Expressions for Delta T (Espenak and Meeus), `docs/sources/nasa-delta-t-polynomials.html`, row in `PROVENANCE.md`. Terms: NASA material is not protected by copyright unless noted; credit line kept.

New signature (module `delta_t`, reached by module path `ricemath_solar::delta_t::delta_t`; not re-exported at the crate root):

```text
pub fn delta_t<T: Float>(year: T) -> Result<T, Error>
```

`year` is a decimal year, finite, in `[-2000, 6000]`; the result is seconds, `TT - UT`. Error: `InvalidInput` naming `year`. Values for future years are predictions. `solar_position` still takes `delta_t` as an input and keeps its results.

Left out, with the reason:

| Item | Reason |
|---|---|
| Canon correction `c = -0.000012932 (y - 1955)^2` | It adapts the values to the lunar acceleration of the Canon, not to the observed delta-T; the task asks for the polynomials only. |
| Helper from year and month to decimal year | The page defines `y = year + (month - 0.5) / 12`; the caller computes it. |
| Border year rule | The page does not say which range owns a border year; the range that starts there owns it (steps under 0.3 s, listed in `tests/data/delta_t.tsv`). |

C ABI, wasm, Python, Go, Ada, Perl, MATLAB, Excel, Java: not changed in this row; later tasks read the signature above.

Delta-T language bindings: C, Java and WebAssembly now expose delta-T. Python now exposes
`delta_t` and `delta_t_f32` in both ctypes and pyo3, with reference replay and error checks.
Perl also exposes both precisions as qualified calls, with reference and error tests.
MATLAB and Octave expose `ricemath.solar.delta_t`, including single precision, through
the regenerated MEX table and wrapper. JavaScript/TypeScript also expose `deltaT` in both precisions, and the Excel add-in
exposes `SOLAR.DELTA_T`. The Excel XLL also exposes `SOLAR.DELTA_T`.
R, Fortran, COBOL, Go and Ada delta-T ports remain pending.
