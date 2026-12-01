# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and fluids (the oracle Python of the owner's
machine; no new virtual environment). The gate does not run them; it checks their output with
`tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: each method of the crate written once over a backend (mpmath at 70 digits for route O; numpy float64 and float32 for the float mirror that sets the tolerance factor `k`), route S (an independent mpmath calculation: the SPA term sums in reverse order and the coordinates by rotations of unit vectors, the vector form of the angle of incidence, the textbook forms at 100 digits) and route X (the fluids solar position functions, called; numpy float64 of the textbook forms). |
| `spa_terms.py` | The periodic term tables of the SPA (L, B, R and the nutation), written from memory and checked by values against fluids. |
| `gen_fixtures.py` | The grids, the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv`, `src/generated/spa_terms.rs` and `MANIFEST`. It stops when routes O and S differ, when the mirror gives no finite value where the oracle has one, or when a fluids value is farther than 1e-6 degrees from route O. |

Run from the repository root (about 15 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `spa_terms.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the
gate fails until the generator is run again. Function rows do not run it and do not edit this directory.
