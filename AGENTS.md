# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points C1 to C12, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: mpmath and numpy for the oracle, and the Python
   package fluids, which is called for values only). To add a source: check its licence, then add a row to
   `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL and any other GPL or LGPL code, the NREL SPA C code (its licence forbids a derived work), and
   the source of pvlib-python. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
3. No upstream code is ported. Write the Rust code new from the mathematics in the spec and the stub doc.
   The solar position algorithm comes from the paper of Reda and Andreas (2004); the stub docs give each
   step. The Python package fluids (MIT) is called for route X values only: its source was not read, and
   a row does not read it or write its code from memory.
4. Dependencies of the library: `libm` only (owner decision 2026-11-28). No other dependency, no
   dev-dependency and no other ricemath crate without the owner's approval. Tests may call `libm`.
   Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`):
   the checked copy in `vendor/generated/num-core/`, written only by the factory import step, with
   `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency.
5. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py` and `tools/oracle/spa_terms.py`. Never type a fixture value. The generator
   also writes `src/generated/spa_terms.rs` (the periodic term tables of the SPA): never edit that file.
2. Rows may not change `tests/fixtures/`, `src/generated/`, `tools/` or `tests/common/`. If a fixture looks
   wrong, or a tolerance cannot be met with a correct method, report it in the commit message as `PLAN.md`
   ("Fixture rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file, of the generator sources and of
   `src/generated/spa_terms.rs`. `tools/check_fixtures.py` (standard library, in the gate) finds a hand
   edit.
4. A validation route must not call the code under test. Route O and route S (mpmath at 70 digits) and
   route X (fluids, or numpy in float64) share no code with the crate. Route P is defined in the helpers of
   `tests/common/` and in the test files.
5. The fixture header names the generator, its version, the Python, mpmath, numpy and fluids versions, the
   date and the precision. The tolerance of each row is in the row; the rules are in the header and in the
   helper docs of `tests/common/`, not in a function test.
6. The generator needs mpmath, numpy and fluids. The gate does not run it and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<module>.yaml`). It adds nothing to
   `src/lib.rs`, `src/float.rs`, `src/error.rs`, `src/types.rs`, `src/time.rs`, `src/geometry.rs`,
   `src/generated/`, `tests/common/`, `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`. It may call the
   crate-internal helpers of those files and the functions of the modules that its row depends on.
   One exception, named in its stub: the row `SPA-GEOCENTRIC` removes the line `src/spa_geocentric.rs 1`
   of `tools/lint/baseline.txt` (its own lint exception goes away; the list only shrinks).
2. The stub module doc gives the signatures and the method to write. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no `allow`
   of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary and the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `unsafe_code = "forbid"`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the
   row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait or `libm`, not the
   float methods of `std` (`powi`, `sqrt`, `abs` of a concrete float). Test files in `tests/` may use `std`.
9. An Ada row edits only its own files under `ada/src/` and `ada/tests/src/`; it does not edit `tools/gate.sh`,
   `ada/*.gpr`, `ada/alire.toml` or `ada/gnatcheck.rules`. A lint exception in Ada is a `pragma Annotate` or
   `SPARK_Mode => Off` on the unit, with a one-line reason in the same line or the line above. A bare switch
   off, with no reason, fails review.

SIMD exception: feature `simd` permits documented intrinsics only in `src/simd/` under the exception on `mod simd`.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A missing
   locator is written `missing`. In the seed every citation is `read: none`: no paper was on the machine of
   the seed session. The formulas are written as the solar energy literature gives them, and the SPA
   tables were checked by values against fluids (route X).

## 5. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. This crate follows lint standard v1 (`tools/lint/`): the lint tables of `Cargo.toml`, `.cargo/config.toml`
   and the files of `tools/lint/`. New code passes it, and no row weakens `tools/lint/` or the lint tables.
   An exception is `#[expect(<lint>, reason = "...")]` on the smallest item, never `#[allow]`; each one has
   its count in `tools/lint/baseline.txt`, and that list only shrinks.
3. The crate is `no_std` without the default feature `std`. It allocates nothing. All transcendental math
   goes through `libm` (through the `Float` trait), so results are bit-identical on every platform.
4. Every public function has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` and the test file of the spec.
5. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked`. Its initial prerequisite check reports every missing tool, target or module with
   `MISSING TOOL: name` and exits 1 before running any gate step. All listed tools are required.
6. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
7. Do not publish, push, or create remote repositories. The owner does the first publish.
8. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.

9. The Perl dist `perl/` (Math::RiceMath::Solar) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

10. The MATLAB/Octave functions (`ricemath.solar`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

11. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `SOLAR`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

12. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

13. Java binding rows edit `java/`, the Java steps of `tools/gate.sh`, and the user pages and page checker named by the row. They may add at most 30 files and use the standard Java FFM API without third-party packages.

14. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in
   `docs/methods/`, or a line in `docs/missing-citations.txt`. `python3 -I tools/bibliography.py --check`
   (in the gate) fails otherwise; `--write` makes the generated files. See `docs/bibliography/README.md`.

## 6. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, routes, rows, later work |
| `src/float.rs`, `src/error.rs`, `src/types.rs` | The shared API: the float trait, the error type and input checks, the result and site structs (seed; rows do not edit) |
| `src/time.rs`, `src/geometry.rs` | Julian day, angle of incidence, air mass, extraterrestrial irradiance (seed) |
| `src/generated/spa_terms.rs` | The periodic terms of the SPA (generated) |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures and method |
| `tests/common/` | Fixture reader and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The oracle formulas (mpmath), the float mirror, the SPA term tables and the fixture generator |
| `tools/lint/` | Lint standard v1 (configuration, `check_lints.py`, baselines) |
| `spec/` | One spec per function module |
| `docs/` | Generated reports (made by rows) |

## C library error details

- Each C function that can fail takes `detail: *mut RmSolarErrorDetail` as its last argument. Null is allowed and means no details.
- `rm_solar_error_kind`, `rm_solar_error_kind_name` and `rm_solar_version` cannot fail and do not take it.
- The helper `run` returns `Result<(), Fault>`; `Fault` is small, not the detail struct. `finish` writes the struct and returns the code.
- Write order: null checks, conversions, core call, outputs on success, `detail`, return. `finish` writes the whole struct once and never reads it.
- The code gives the C argument; `field` gives the core name (for example `latitude`). Numbers are valid only if their bit in `set` is set.
- The library stores no error state between calls: no `thread_local`, no `static mut`, no lock.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.

## Kotlin, PHP, Swift and Visual Basic folders

- Each of `kotlin/`, `php/`, `swift/` and `vb/` has its package, its tests, its page and its own `gate.sh`. A task of one language changes only its folder and its generator in `tools/`.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.
A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR), because `cargo test --offline` must pass in a fresh clone where `tools/parts.py --write` never ran: no `include_str!` and no read_to_string of a joined file. A test that reads files outside of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
