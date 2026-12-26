# Use numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-solar/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-solar/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-solar/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-solar/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-solar/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-solar/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-solar/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-solar/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-solar/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-solar/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-solar/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-solar/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-solar/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/under-construction.md#vb)

Use this page when your inputs come from measurements and you want to know how large the error of the result is. If you do not need that, skip this page: the plain calls in the other guides do the whole job.

In Rust, the type `Measured` is shared by the ricemath libraries (`ricemath_core::measured::Measured`); read it with `value()` and `std_dev()`.

## When to use it

Use an uncertain call when you know the error of an input, for example a pyranometer with an error of 5 W/m². The result then has a value and a `std_dev`.

`std_dev` is the standard deviation of a number. About two thirds of the likely true values are within one `std_dev` of the value. It has the unit of the input. For a temperature it is a difference in °C. A `std_dev` of 0 means the input is exact.

The result has the same value as the plain call, to the last bit. The library finds the `std_dev` of the result from the slope of the formula at the value (a first order method).

## Without uncertainty nothing changes

The plain call keeps its signature, its types, its error messages and its speed. It takes no new argument. You install nothing more. A caller who does not use uncertain numbers sees no change.

## The plain call and the uncertain call

The example is `faiman_temperature`, the module temperature for 800 W/m² of irradiance, 25 °C air and 2 m/s wind. The uncertain call takes one measured number (value, `std_dev`) for each input, in the order of the plain call.

Rust, plain:

```rust
use ricemath_solar::cell_temperature::faiman_temperature;

let plain = faiman_temperature(800.0, 25.0, 2.0, 25.0, 6.0_f64).unwrap();
println!("plain:     {plain:.4}");
```

Rust, uncertain (the irradiance has a `std_dev` of 5 W/m²; the other inputs are exact):

```rust
use ricemath_solar::cell_temperature::faiman_temperature_u;
use ricemath_solar::uncertain::Measured;

let r = faiman_temperature_u(
    Measured::new(800.0, 5.0).unwrap(),
    Measured::exact(25.0),
    Measured::exact(2.0),
    Measured::exact(25.0),
    Measured::exact(6.0),
)
.unwrap();
println!("uncertain: {:.4} +/- {:.4}", r.value, r.std_dev);
```

Python, plain and uncertain. Pass any value that has `nominal` and `std_dev` attributes (see the Python README for the small class `Value`):

```python
plain = solar.faiman_temperature(800.0, 25.0, 2.0, 25.0, 6.0)
measured = solar.faiman_temperature(Value(800.0, 5.0), 25.0, 2.0, 25.0, 6.0)
```

Output of both languages:

```text
plain:     46.6216
uncertain: 46.6216 +/- 0.1351
```

C#, plain and uncertain (the type `Measured(Value, StdDev)` gives each input; `Measured.Exact(x)` is exact):

```csharp
double plain = Solar.FaimanTemperature(800.0, 25.0, 2.0, 25.0, 6.0);
UncertainResult r = Solar.FaimanTemperature(
    new Measured(800.0, 5.0), Measured.Exact(25.0), Measured.Exact(2.0), Measured.Exact(25.0), Measured.Exact(6.0));
```

In Java the same call takes `Measured` objects, as in the [function list](../pages/functions.md). In JavaScript, Perl and MATLAB the inputs count as independent: you cannot give a correlation there.

## A warning

A warning is not a failure. When the value plus or minus 2 `std_dev` of an input leaves the range of that input, you get the full result and a `near_limit` warning that names the input. In Rust, `r.warning` holds it:

```text
near_limit: poa_global plus or minus 2 standard deviations leaves its range
```

The other languages show the same words in their own way (a `NearLimitWarning` in Python). A value outside the range is an error, as in the plain call.

Near a corner, where the formula changes but the value does not jump, you get the result with the near_limit warning. The `std_dev` is the larger of the choices, so the `+/-` is never too small.

## An output that is unavailable

Near a jump, where the value of an output changes by a step larger than the error, no `+/-` is right. That output is unavailable, with the reason. The other outputs are normal. A function with one output gives an error that names the reason. Then move the input away from the jump, or use the plain call and decide yourself.

## Correlated inputs

When two inputs share an error, for example two readings from the same sensor, give a correlation matrix with the `_propagate` form. Without a matrix the inputs count as independent. A wrong assumption of independence can make the `std_dev` too small or too large.

## Limits of the method

The method is first order. It is good when the error is small against the range over which the formula curves. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-solar/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
