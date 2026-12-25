Plan: read AGENTS.md, then pyo3 features, keep.rs, gen_keep.py, sdist script, workflow, docs.
edited Cargo.toml, lib.rs, keep.rs, gen_keep.py; next cargo check
committed step 1-4c
sdist builds with exclude LICENSE in pyproject (root licences dedupe); next: sdist_install_check.sh, gate, workflow, docs
- 2026-12-25T05:03:40Z launcher: no commit for 60 s; 459 s elapsed. Files changed so far: docs/python-install.md, docs/worker-notes/demand-cb1e78eee6bf41e2af0f70f1875e1b68.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyproject.toml, python/pyrmathsolar/_native.py, python/tests/test_threads_four.py, tools/gen_keep.py, tools/python/build_sdist.sh, tools/python/sdist_install_check.sh.
sdist scripts work (32s). next: gate.sh, wheels.yml, docs
workflow, gate, docs written; next run test_threads_four + gate pieces
- 2026-12-25T05:05:46Z launcher: no commit for 60 s; 585 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/python-install.md, docs/python-notes.md, docs/worker-notes/demand-cb1e78eee6bf41e2af0f70f1875e1b68.md, python/README.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyproject.toml, python/pyrmathsolar/_native.py.
- 2026-12-25T05:08:55Z launcher: no commit for 62 s; 774 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, CHANGELOG.md, docs/python-install.md, docs/python-notes.md, docs/worker-notes/demand-cb1e78eee6bf41e2af0f70f1875e1b68.md, python/README.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyproject.toml.
gate running after lint fixes (shebang removed, mjs tests updated); if it fails, read target/gate.log
