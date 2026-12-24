Plan: edit c-release.yml (matrix, arch choice, levels, replay step, cpu check, count 10), add tests/c-archives/cpu.rs, docs table, workflow test, CHANGELOG.
Replay uses PYTHONPATH=python so the pyo3 module is absent; a check asserts ctypes backend.
Edits done; running gate.
Gate needs fpm, absent here. Done.
