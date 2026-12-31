# Assistant catalogue

`functions.json` describes the plain public functions exported by `pyrmathsolar`. Each function
appears once, in name order; separately named precision and uncertainty forms appear in `forms`.
Python accepts uncertain inputs through the plain names, so they do not add separate entries.

Units and meanings come from the input and result tables in `README.md`, the function pages in
`docs/pages/functions.md`, the specs, and the Python record documentation. A unit of `1` means a
pure number. Record inputs use `per field` or `see fields`; their meanings describe the record,
and their example arguments show every field. The pressure of `Site` is in hPa, whereas
`absolute_air_mass` takes Pa.

`source` is a work key from `docs/bibliography/`, `derivation`, or `definition`. When no work is
registered for a method, it is the function key in `docs/bibliography/functions.toml`; that entry
explains the missing publication rather than inventing one. Bulk helpers use the registered
definition of the bulk call or function lookup. They introduce no solar formula.

Examples use the documented worked arguments. Records are JSON objects, lists represent arrays,
and `options` and `statistics` hold the optional keyword arguments of the bulk helpers. The
checker constructs records and buffers before calling the package. `call_batch` returns null
and writes its results into the supplied buffers; `call_array` returns the results and status.
The checker writes example results, never oracle fixtures.

Run from the repository root with the compiled C library available:

```sh
PYTHONPATH=python RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" \
  python3 tools/check_assistant.py pyrmathsolar --write
```

Review changed results against the function pages. Without `--write`, the tool checks coverage,
example results, the package copy, and every question's first three search results. `--self-test`
checks that a missing function, an incorrect result and an unmatched question are rejected.
Improve summaries or aliases if a question fails; preserve the question's wording.

`tools/gate.d/15-assistant.sh` also checks `importlib.resources.files("pyrmathsolar")` in the
installed wheel and runs the checker with that wheel's compiled backend. The focused Rust tests
live in `tests/support/assistant.rs` and run independently of the full gate.
