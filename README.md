# ricemath-solar

Solar resource relations in Rust: the solar position algorithm (SPA) of Reda and Andreas (2004) in `f64`,
and for `f32` and `f64` the clear-sky irradiance (Haurwitz, Ineichen and Perez), the decomposition of global
horizontal irradiance (clearness index, Erbs), the transposition to a tilted plane (isotropic and
Hay-Davies sky diffuse, ground-reflected, beam), the incidence angle modifiers (ASHRAE, Martin and Ruiz,
physical) and the module and cell temperature (Sandia, Faiman, PVsyst). `no_std`, no allocation, no unsafe
code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the Julian day, the angle of incidence, the air mass, the
extraterrestrial irradiance, the oracle fixtures of every planned function and the gate. The SkyBuild
factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

Every function is checked against an mpmath oracle at 70 digits (two independent calculations that must
agree), against an independent value (the solar position functions of the Python package fluids, or numpy
in float64), and by properties (bounds, monotonic groups, sums of components). Each tolerance is measured
for the stated method and is tight enough that the textbook forms fail where they cancel.

```rust
use ricemath_solar::{cos_angle_of_incidence, julian_day, relative_air_mass};

let jd = julian_day(2000, 1, 1.5).unwrap(); // 2451545.0 (J2000.0)
let am = relative_air_mass(48.2_f64).unwrap(); // 1.4997... (Kasten and Young)
let c = cos_angle_of_incidence(30.0_f64, 180.0, 40.0, 180.0).unwrap(); // cos 10 degrees
```

Units: angles in degrees (zenith from the vertical, azimuth eastward from north), irradiance in W/m^2,
temperatures in degrees Celsius, pressure in Pa for the air mass and in millibar for the SPA site (as the
paper has it), wind speed in m/s, time as a Julian day (UT) and `delta_t = TT - UT` in seconds given by the
caller.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
