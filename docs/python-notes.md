# pyrmathsolar: notes for Python users

## Number types

A numeric argument is a Python float or a Python int.
A function without a suffix uses f64.
An `_f32` function converts each input to f32.
Both forms return Python floats, also in the fields of a result.
Six functions have no `_f32` form: `julian_day`, `unix_to_julian_day`, `solar_position`, `spa_geocentric`, `spa_topocentric` and `sun_rise_transit_set`.

```python
import pyrmathsolar as solar

print(solar.relative_air_mass(60))
print(solar.relative_air_mass(60.1))
print(solar.relative_air_mass_f32(60.1))
```

The program prints `1.9942928525292494`, `2.0002995520943365` and `2.0002994537353516`.
An argument that must be an int, such as the year of `julian_day`, does not accept a float.

## Results

A function returns a float, or a frozen dataclass when the result has several fields.
The dataclasses are `Components`, `Geocentric`, `Topocentric`, `SunTimes`, `AnalyticPosition` and `TrackerSurface`.
You also give a frozen dataclass, `Site`, as an input.
You cannot change a field of these objects.

```python
import pyrmathsolar as solar

result = solar.erbs(500.0, 40.0, 1361.0)
print(result.ghi, round(result.dni, 3))
```

The program prints `500.0` and `195.313`.

## Sequences and buffers

A function with a slice input, such as `table_iam`, takes a list, a tuple or an `array.array`.
The compiled module reads a buffer of C doubles (`d`) directly.
Both layers give the same result for each of these types.

```python
import array
import pyrmathsolar as solar

angles = array.array("d", [0.0, 30.0, 60.0, 90.0])
values = [1.0, 1.0, 0.9, 0.5]
print(solar.table_iam(45.0, angles, values))
```

The program prints `0.95`.
NumPy is not a dependency.

## NaN and infinity

A value that is not finite raises `InvalidInputError`.
This is true for NaN and for infinity.
The exception names the argument.

```python
import pyrmathsolar as solar

try:
    solar.relative_air_mass(float("nan"))
except solar.InvalidInputError as error:
    print(error.name, error.reason)
```

The program prints `zenith must be finite and in its stated interval`.

## Errors

A failed call raises a subclass of `SolarError`.
`InvalidInputError` is also a `ValueError`.
`NoValueError` is also an `ArithmeticError`.
A valid input can have no finite result.
Then the function raises `NoValueError`, and the field `name` is empty.
The other classes are `NullPointerError`, `PanicError` and `UnknownError`.
They follow the status kinds 3, 4 and 5 of the C library.

```python
import pyrmathsolar as solar

try:
    solar.relative_air_mass(90.5)
except solar.NoValueError as error:
    print(error.status, error.kind_name, error.position, repr(error.name))
    print(isinstance(error, ArithmeticError))
```

The program prints `2 no_value None ''` and `True`.
The field `position` is the zero-based C argument of an invalid input, or `None`.
An argument of a wrong Python type raises `TypeError` in the compiled module.
The ctypes layer raises `ctypes.ArgumentError` for the same mistake.

## Keyword arguments

Each function has fixed parameter names.
You can give each argument by position or by keyword.
No function has a default value.

```python
import pyrmathsolar as solar

print(solar.relative_air_mass(zenith=60))
```

The program prints `1.9942928525292494`.
A missing argument raises `TypeError`.

## Threads and the GIL

The compiled module runs the Rust calculation with the GIL released.
The ctypes layer calls the C library through ctypes, which releases the GIL during the C call.
`python/tests/test_threads.py` compares calls from several threads with serial calls.

## Which layer is in use

`import pyrmathsolar` uses the compiled module `pyrmathsolar._native_pyo3` when it is present.
Otherwise it uses the ctypes layer over the C library.
Both layers give the same names, signatures, dataclasses and error classes.
The version of the package is in `pyrmathsolar.__version__`.

## Differences from the Rust API

The Rust crate `ricemath-solar` has one generic function for f32 and f64 in most cases.
The Python package has two names: for example `relative_air_mass` and `relative_air_mass_f32`.
A Rust `Result` becomes a return value or an exception.
A Rust struct, such as `Site` or `Topocentric`, becomes a frozen dataclass.
A Rust slice becomes a Python sequence.
Angles are in degrees, and pressure is in mbar for `Site` and in Pa for `absolute_air_mass`.

## Source package and free-threaded wheels

The workflow job `sdist` builds a source package with `maturin sdist`; the package holds the Rust sources of the root crate, `capi/` and `python/pyo3/`, and no built C library.
The pyo3 module keeps every exported C function (the list `python/pyo3/src/keep.rs` comes from `tools/gen_keep.py`), so the ctypes layer loads the C functions from the module file when no other library exists.
The job `freethreaded` builds wheels for Python 3.14t with `--no-default-features --features free-threaded`, which turns off abi3 and declares that the module does not need the GIL; the artifacts of both jobs are named `extra-...`, so `publish` does not take them.
