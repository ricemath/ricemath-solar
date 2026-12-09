# pyrmathsolar wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each row in this table.
Each wheel is an abi3 wheel for Python 3.11 and later.
Its Python tag is `cp311` and its ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux` |
| Linux | x86_64 | `ubuntu-24.04` | `musllinux_1_2` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `musllinux_1_2` |
| macOS | x86_64 | `macos-15-intel` | `macosx` |
| macOS | arm64 | `macos-15` | `macosx` |
| Windows | amd64 | `windows-2022` | `win_amd64` |

The workflow sets `manylinux: auto` for the manylinux wheels and `manylinux: musllinux_1_2` for the musllinux wheels.
The workflow does not set a minimum glibc version.
For the macOS wheels, the workflow sets `MACOSX_DEPLOYMENT_TARGET`.
The value is `10.12` for x86_64 and `11.0` for arm64.
The `pyproject.toml` file does not set a minimum glibc version or a minimum macOS version.

A wheel file name has this form: `pyrmathsolar-<version>-cp311-abi3-<platform tag>.whl`.

## What is inside a wheel

The gate builds a wheel for version 0.1.1 and checks its name.
That wheel holds these parts:

- The compiled pyo3 module `pyrmathsolar._native_pyo3`.
  On Linux, the file is `pyrmathsolar/_native_pyo3.abi3.so`.
- The ctypes layer: `_native.py`, `_functions.py` and `_errors.py`.
- The package files `__init__.py` and `_names.py`.
- The marker file `py.typed`.
- The stub file `__init__.pyi`.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE` in the folder `dist-info/licenses`.
- The wheel metadata, with a software bill of materials of the pyo3 module.

The wheel does not hold the C library of `capi/`.
At import time, the package uses the compiled module when it is present.
If the module is missing, the package uses the ctypes layer over the C library.
Both give the same function names, parameters and error classes.

## Dependencies

The wheel has no runtime dependency (`dependencies = []`).
The wheel does not need NumPy.

## Source distribution

The workflow builds no source distribution.
[docs/python-install.md](python-install.md) shows how to build from source.

## What the workflow tests

After each build, the workflow installs the wheel with `--no-deps --no-index`.
The two musllinux builds have `test: false`, so they have no test.
The other builds run `python/tests/test_replay.py` against the installed wheel.
The variable `RICEMATH_SOLAR_REQUIRE_PYO3=1` makes the test fail if the package does not use the compiled module.
The workflow keeps each wheel as a workflow artifact named `wheels-<name>`.

## How a version is released

The workflow `wheels.yml` starts on a push of a tag that matches `py-v*`, for example `py-v0.1.1`.
A Rust tag `v*` does not start it.
When you start the workflow by hand (`workflow_dispatch`), it builds and tests the wheels only.
On a `py-v*` tag, the job `publish` runs after the job `wheels`.
It downloads all `wheels-*` artifacts into `dist`.
It stops with an error if the version in `python/pyproject.toml` is not the tag without `py-v`.
It stops with an error if a file in `dist` does not start with `pyrmathsolar-`.
Then it uploads `dist` to PyPI.

The publish job uses PyPI trusted publishing (OpenID Connect).
It has the permission `id-token: write`.
It uses no token and no secret.
It runs in the GitHub environment `pypi`.
[docs/python-release.md](python-release.md) tells how to make a release.
