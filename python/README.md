# pyrmathsolar

Python package of the `ricemath-solar` Rust crate: solar position (Reda-Andreas SPA), clear-sky
irradiance, decomposition, transposition, incidence angle modifiers and photovoltaic cell
temperature. Each platform wheel holds the C library of the crate and calls it through
standard-library ctypes; the package has no runtime dependency.

```sh
pip install pyrmathsolar
```

```python
import pyrmathsolar as solar

print(solar.__version__)
```

The environment variable `RICEMATH_SOLAR_LIB` names a different C library to load. Documentation:
<https://github.com/ricemath/ricemath-solar-rust/blob/main/docs/python.md>.

Licence: MIT OR Apache-2.0.
