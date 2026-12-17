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
