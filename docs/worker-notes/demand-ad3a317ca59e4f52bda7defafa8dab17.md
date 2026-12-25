start: resolve merge conflicts in 17 files keeping both sides, then check single-diode bindings state.
resolved all conflict markers; next: check leftovers (Rust KEEP counts, EXPORTS, pyo3 perez fns, regenerate, run tests)
capi+java tests pass after merge; checking python/perl/csharp single-diode coverage
python tests pass; perl untestable (no FFI::Platypus); next: pyo3 build, csharp, pages/docs checks, feature file
done: conflicts resolved, tests green (capi, java, csharp, python, docs); perl unrunnable here (no FFI::Platypus); full gate not run
