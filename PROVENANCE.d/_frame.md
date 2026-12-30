# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| fluids (`fluids.optional.spa`) | 1.3.1 | MIT | documentation | route X values of the solar position functions: called, source not read |
| Reda, I. and Andreas, A., Solar position algorithm for solar radiation applications, Solar Energy 76 (2004) | as published | paper (cite, no text copied) | text | the SPA; named by the plan row BUILD-4; not read for the seed (`read: none`), not on the machine of the seed session |
| The papers of the other models (Haurwitz; Ineichen and Perez; Erbs, Klein and Duffie; Hay and Davies; Kasten and Young; Spencer; Martin and Ruiz; King, Boyson and Kratochvil; Faiman; the PVsyst documentation) | as published | papers (cite, no text copied) | text | cited in `spec/*.yaml` with `read: none`; not read for the seed |
<!-- parts -->

The Rust code is written new from the mathematical relations. No upstream code is ported. The SPA periodic
term tables (`tools/oracle/spa_terms.py`, written into `src/generated/spa_terms.rs` by the generator) were
written from memory of the published tables in the seed session and checked by values: the heliocentric
longitude agrees with the values of fluids within 1e-10 degrees and the other quantities within about
1e-15; the zenith and azimuth of the example of the paper (2003-10-17 12:30:30 local time, as widely
quoted) come out as 50.11162 and 194.34024 degrees. A row that reads the paper may correct a term; it then
adds the paper as read in the table above first.

The stable forms of the stub docs (the half-angle forms `cos^2(b / 2)`, `sin^2(b / 2)` and
`2 sin^2(t / 2) / cos t`, the `exp_m1` form of Martin and Ruiz, the ratio form of the physical modifier,
`dhi = ghi q` of Ineichen and Perez) were derived in the seed session from these relations and checked
against the oracle.

The Python package fluids (MIT) was called for values only (route X of the solar position fixtures). Its
source was not read, and no code of it was copied or written from memory. pvlib-python is not installed
where the fixtures were made: there is no pvlib route. The NREL SPA C code was not read, run or copied.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code, the NREL SPA C code, the pvlib source. Their existence may be named; their text and code
may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of the NREL SPA code, of pvlib or of fluids while writing this repository. Nothing was
downloaded.

## Citations

The [specs](https://github.com/ricemath/ricemath-solar/blob/main/spec/) record these sources. Every citation has `read: none`: the source text was not read.
Paper and documentation locators are `missing`. No page asserts an equation or page reference.

| Source | Used for | Read |
|---|---|---|
| Reda and Andreas, *Solar position algorithm for solar radiation applications* (2004) | SPA and Julian day | none |
| Kasten and Young, *Revised optical air mass tables and approximation formula* (1989) | Relative air mass | none |
| Spencer, *Fourier series representation of the position of the sun* (1971) | Extraterrestrial irradiance | none |
| Haurwitz, *Insolation in relation to cloudiness and cloud density* (1945) | Clear-sky GHI | none |
| Ineichen and Perez, *A new airmass independent formulation for the Linke turbidity coefficient* (2002) | Clear-sky components | none |
| Erbs, Klein and Duffie, *Estimation of the diffuse radiation fraction for hourly, daily and monthly-average global radiation* (1982) | Erbs decomposition | none |
| Hay and Davies, *Calculation of the solar radiation incident on an inclined surface* (1980) | Tilted-plane sky diffuse | none |
| Martin and Ruiz, *Calculation of the PV modules angular losses under field conditions by means of an analytical model* (2001) | Angular losses | none |
| Fresnel equations and Beer–Lambert law (no specific text recorded) | Physical IAM | none |
| King, Boyson and Kratochvil, *Photovoltaic array performance model*, SAND2004-3535 (2004) | Sandia temperatures | none |
| Faiman, *Assessing the outdoor operating temperature of photovoltaic modules* (2008) | Faiman temperature | none |
| PVsyst user documentation of the thermal model | PVsyst temperature | none |
| Boland, Ridley and Brown (2008); Orgill and Hollands (1977) | Additional module-level decomposition models; see [spec](spec/decomposition_more.yaml) | none |
| NumPy 2.5.5; fluids 1.3.1 (`fluids.optional.spa`) | Route X values; fluids functions called, source not read | none |

## Fetched documents

The polynomial page is retained under `docs/sources/` and is not in the published package
(`Cargo.toml` `include` lists no `docs/sources` path). The supplemental footer scripts were fetched
and inspected as inputs, but their copies are not retained in the repository; their URLs and hashes
below preserve the source record. The NASA eclipse site says that NASA material is not protected by
copyright unless noted, and asks for a credit line: *NASA, Polynomial Expressions for Delta T, Fred Espenak and Jean Meeus,
Five Millennium Canon of Solar Eclipses*. Terms read on 2026-12-22; the fetched page carries no other
restriction.

| Title | Address | Date | sha256 | Terms | Used for |
|---|---|---|---|---|---|
| NASA, Polynomial Expressions for Delta T (Espenak and Meeus) | https://eclipse.gsfc.nasa.gov/SEhelp/deltatpoly2004.html | 2026-12-22 | a6ec749c89057f5324da228cad402e3d08661c369519eeaded10de5edeee9687 | NASA material, no copyright unless noted; credit line | Year ranges and coefficients of `delta_t` (`src/delta_t.rs`); read: direct |
| NASA eclipse site footer script 2 | https://eclipse.gsfc.nasa.gov/style/footer-2.js | 2026-12-22 | 37b18569dad8f9e811de7f9cc0a8e140dcb4f331502d85bec24879951d68650b | same site terms | Read to check the site terms; input copy not retained; nothing used in code |
| NASA eclipse site footer script 1 | https://eclipse.gsfc.nasa.gov/style/footer-1.js | 2026-12-22 | 510a9219dc71a40eff564382511a63f5d461b1255fbb6e817f0046150cb563c2 | same site terms | Read to check the site terms; input copy not retained; nothing used in code |

## CI template input

| Address | Date | sha256 | Retained file |
|---|---|---|---|
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template. <<cut 4 chars by kit>>
