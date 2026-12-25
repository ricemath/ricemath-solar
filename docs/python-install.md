# Install pyrmathsolar

## Install from PyPI

Use pip to install the package:

```sh
pip install pyrmathsolar
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The package has no runtime dependency.
Each wheel is an abi3 wheel with the tag `cp311-abi3`.
One wheel works with Python 3.11 and with all later versions on the same platform.
[docs/python-wheels.md](python-wheels.md) lists the platforms.

## Use a virtual environment

On Linux and macOS, make and use a virtual environment as follows:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathsolar
```

On Windows, use these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathsolar
```

## Check the install

Run this program. It uses the same functions as the example in the package readme:

```python
import pyrmathsolar as solar

site = solar.Site(
    latitude=39.742476,
    longitude=-105.1786,
    elevation=1830.14,
    pressure=820,
    temperature=11,
    atmospheric_refraction=0.5667,
)
jd = solar.julian_day(2003, 10, 17 + 70230 / 86400)
position = solar.solar_position(jd, 67, site)
print(f"zenith {position.zenith:.4f} azimuth {position.azimuth:.4f}")
```

The program prints this line:

```text
zenith 50.1116 azimuth 194.3402
```

## Build from source

Build from source when no wheel matches your platform.
The workflow builds no source distribution, so use a copy of the repository.
Use the Rust toolchain of `rust-toolchain.toml`.
That file selects the `stable` channel with the components `clippy` and `rustfmt`.
Install `maturin` as well (`maturin>=1.7,<2`).

The gate builds the wheel with this command:

```sh
cd python
CARGO_TARGET_DIR="$PWD/../target/pyo3-wheel" maturin build --quiet --release --offline --locked --out ../target/wheels
```

Remove `--offline` when the build must download crates.
Install the wheel that the command writes to `target/wheels`:

```sh
pip install target/wheels/pyrmathsolar-0.1.2-cp311-abi3-*.whl
```

## Point the package at your own C library

The compiled module needs no C library.
The ctypes layer needs the C library of `capi/`.
The package uses the ctypes layer only when the compiled module is missing.
This happens, for example, when you set `PYTHONPATH=python` in a repository copy.

First, build the C library:

```sh
cargo build --release -p ricemath-solar-capi
```

The ctypes layer loads the C library in this order:

1. The file that the environment variable `RICEMATH_SOLAR_LIB` names.
2. The file in the package folder `pyrmathsolar/_lib/`, when that file exists.
3. The file in `target/release/` of a repository copy.

When `RICEMATH_SOLAR_LIB` is set, the package tries only that file.
Set the variable to the full path of your own build:

```sh
export RICEMATH_SOLAR_LIB=/full/path/of/libricemath_solar_capi.so
```

The file is `libricemath_solar_capi.dylib` on macOS and `ricemath_solar_capi.dll` on Windows.

## Error: library not found

When the ctypes layer cannot load the library, the import raises `LibraryNotFoundError`.
The message names the variable and the three paths that the package knows.
The message has this form:

```text
Cannot load RICEMATH_SOLAR_LIB=<value>; wheel library: <path>; repository library: <path>; pyo3 module file: <path>
```

To fix the error, build the C library and set `RICEMATH_SOLAR_LIB`.

## Uninstall

Use pip to remove the package:

```sh
pip uninstall pyrmathsolar
```
