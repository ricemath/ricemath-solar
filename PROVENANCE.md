# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| fluids (`fluids.optional.spa`) | 1.3.1 | MIT | documentation | route X values of the solar position functions: called, source not read |
| Reda, I. and Andreas, A., Solar position algorithm for solar radiation applications, Solar Energy 76 (2004) | as published | paper (cite, no text copied) | text | the SPA; named by the plan row BUILD-4; not read for the seed (`read: none`), not on the machine of the seed session |
| The papers of the other models (Haurwitz; Ineichen and Perez; Erbs, Klein and Duffie; Hay and Davies; Kasten and Young; Spencer; Martin and Ruiz; King, Boyson and Kratochvil; Faiman; the PVsyst documentation) | as published | papers (cite, no text copied) | text | cited in `spec/*.yaml` with `read: none`; not read for the seed |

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
