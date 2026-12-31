I will inspect the failing root export index test and the merged number types change.
The reported failure is likely because public type exports are checked against the README function index.
I will trace the intended README conventions, then make the smallest allowed documentation or test adjustment.
I will run the affected test and applicable lint checks; the whole gate is prohibited for this run.
The index test also asserts that every re-export is a function; number:: exports are public types, so I excluded that module in the existing type-module skip list.
Next I will run the failing doc index test and number type test, then fmt/clippy and lint checker.
The number unit tests (4) and README root-index test (1) pass; the downstream consumer test was also run and passes.
I ran cargo fmt --check, clippy with -D warnings, and tools/lint/check_lints.py successfully.
The package helper contains rm commands, which the task explicitly forbids; I did not run it or the whole gate.
Final review confirms the only source diff is the number-module exclusion in tests/doc_examples.rs; no generated or fixture files changed.
