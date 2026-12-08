# Release 0.1.0: checklist for the owner

Nothing is published. The crate has `publish = false`. Only the owner does these steps.

## Steps for the first publish

1. Remove the line `publish = false` (and its comment) from `Cargo.toml`, and commit.
2. Run `tools/gate.sh`. Its last line must be `GATE GREEN`.
3. Run `cargo package --offline --locked --list`. Compare it with the file list below.
4. Run `cargo publish --dry-run`.
5. Run `cargo publish`.
6. Make the tag `v0.1.0` on the published commit.

## Package file list

**The output of `cargo package --offline --locked --list --allow-dirty` is not recorded here.** The session
that wrote this file was refused permission to run it. The list below is NOT output of cargo. It is an
expectation made from `git ls-files`, because `Cargo.toml` has no `include` or `exclude` key. Run the
command and replace this list with its output before step 1.

Expected:

- `.cargo/config.toml`, `.gitignore`
- `AGENTS.md`, `CHANGELOG.md`, `CITATION.cff`, `CLAUDE.md`, `LICENSE-APACHE`, `LICENSE-MIT`, `NOTICE`,
  `PLAN.md`, `PROVENANCE.md`, `README.md`
- `Cargo.lock`, `Cargo.toml`, `deny.toml`, `rust-toolchain.toml`
- `docs/release-checklist-0.1.md`, `docs/validation-report.json`, every tracked file of `docs/worker-notes/`
- `examples/validation_report.rs`
- `spec/`: `cell_temperature.yaml`, `clearsky.yaml`, `decomposition.yaml`, `geometry.yaml`, `iam.yaml`,
  `position.yaml`, `spa_geocentric.yaml`, `spa_topocentric.yaml`, `time.yaml`, `transposition.yaml`
- `src/`: `cell_temperature.rs`, `clearsky.rs`, `decomposition.rs`, `error.rs`, `float.rs`,
  `generated/spa_terms.rs`, `geometry.rs`, `iam.rs`, `lib.rs`, `position.rs`, `spa_geocentric.rs`,
  `spa_topocentric.rs`, `time.rs`, `transposition.rs`, `types.rs`
- `tests/`: `cell_temperature.rs`, `clearsky.rs`, `common/mod.rs`, `decomposition.rs`,
  `fixtures/MANIFEST`, `fixtures/values.tsv`, `fixtures/values_f32.tsv`, `geometry.rs`, `iam.rs`,
  `position.rs`, `replay_guard.rs`, `spa_geocentric.rs`, `spa_topocentric.rs`, `time.rs`,
  `transposition.rs`
- `tools/`: `check_fixtures.py`, `check_specs.py`, `gate.sh`, `lint/` (`baseline.txt`, `check_lints.py`,
  `clang-tidy.yaml`, `clippy.toml`, `ruff-baseline.toml`, `ruff.toml`, `tsconfig.lint.json`), `oracle/`
  (`README.md`, `formulas.py`, `gen_fixtures.py`, `spa_terms.py`)

Cargo also adds files of its own (for example `Cargo.toml.orig`).

Expected, to be confirmed by the command:

- `tests/fixtures/`: in the package. The fixture files are about 0.7 MB. The owner decides if the package
  holds them.
- `tools/`: in the package.
- `src/generated/`: in the package. The library needs it to compile.

The owner may also decide if `CLAUDE.md`, `AGENTS.md` and `docs/worker-notes/` belong in the package.

## Open points

From `PLAN.md`, "Not measured or not done in the seed":

- The SPA term tables are from memory, checked by values against fluids; the paper was not read.
- No comparison with pvlib or with printed tables.
- The Python lint baseline (`tools/lint/ruff-baseline.toml`) lists findings of the two generator files.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; there was no 1.85 toolchain
  build.
- There is no CI workflow file; adding one is an owner step.
- Speed is not measured.

The first point of that list (the tolerances were not yet met by crate code) is closed: the functions
exist, and `docs/validation-report.json` records their replay of the fixtures.

Owner point (`PLAN.md`, adjustment 6): verify other spa crates. No crate registry was searched.

## crates.io package

The `include` key of `Cargo.toml` limits the package to the Rust crate and its release files. The gate
step `crates.io package: file list and size` fails on any other path, on a missing required file, and on
an archive larger than 5000000 bytes.

Output line of the gate step: NOT YET RECORDED (the authoring session could not run a command; the next
run writes the line here).

Extra paths of the `include` list, and what reads each (tuple `EXTRA` in `tools/gate.sh`):

- `docs/guide/` (folder): `tests/doc_examples.rs` reads the guide pages and lists the folder.
- `docs/go.md`: `tests/doc_examples.rs` (`include_str!`).
- `docs/validation-report.json`: `examples/validation_report.rs` (`include_str!`).
- `docs/sverif/report.md`, `docs/sverif/dod.md`, `docs/sverif/followups.md`: `tests/sverif.rs`
  (`include_str!`).

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate settings of `ricemath-solar`, Trusted Publishing: add repository
   `ricemath/ricemath-solar-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings: add the environment `crates-io` with required reviewers.
3. Later versions: set the version in `Cargo.toml`, merge, push the tag `v<version>`. The workflow
   `.github/workflows/release.yml` publishes nothing for a version that is on crates.io.

Proof (run once, not a gate step): `cargo package --allow-dirty --offline`, then `cargo test --offline` in
a copy of `package/ricemath-solar-0.1.0/` of the cargo target folder, outside the repository.

- Last line of `cargo package --allow-dirty --offline`: NOT YET RUN.
- Last line of `cargo test --offline` in the copy: NOT YET RUN.
