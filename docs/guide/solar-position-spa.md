# Compute solar zenith, azimuth and equation of time with SPA

Compute solar zenith and azimuth in degrees with the Reda and Andreas (2004) Solar Position Algorithm (SPA). `solar_position` returns the apparent position at a site; `spa_geocentric` also returns the equation of time in minutes.

## Compute solar position at a site

This complete test body returns `Result<(), Error>`; use the same return type in an application function. The caller supplies delta-T, defined as TT minus UT.

```rust
use ricemath_solar::{Error, Site, julian_day, spa_geocentric, spa_topocentric};
let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?; // UT date.
let site = Site {
    latitude: 39.742_476,
    longitude: -105.1786, // Degrees, north/east positive.
    elevation: 1830.14,
    pressure: 820.0, // Metres and millibar (hPa).
    temperature: 11.0,
    atmospheric_refraction: 0.5667, // Celsius and degrees.
};
let geo = spa_geocentric(jd, 67.0)?; // delta-T in seconds.
let sun = spa_topocentric(&geo, &site)?;
println!(
    "Zenith: {} deg; azimuth: {} deg; equation of time: {} min",
    sun.zenith, sun.azimuth, geo.equation_of_time
);
assert!((0.0..360.0).contains(&sun.azimuth));
assert_eq!(sun, ricemath_solar::solar_position(jd, 67.0, &site)?);
Ok::<(), Error>(())
```

## Inputs

All inputs are finite `f64`. Ranges: [geocentric spec](../../spec/spa_geocentric.yaml), [site spec](../../spec/spa_topocentric.yaml), [position rustdoc](../../src/position.rs).

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `jd` | Julian days, UT | [990557.5, 3912880.5] | `InvalidInput` |
| `delta_t` | s, TT − UT | [−8000, 8000] | `InvalidInput` |
| `latitude`, `longitude` | °, north/east positive | [−90, 90], [−180, 180] | `InvalidInput` |
| `elevation` | m above sea level | ≥ −6500000 | `InvalidInput` |
| `pressure` | mbar (hPa) | (0, 5000] | `InvalidInput` |
| `temperature` | °C | [−273, 6000] | `InvalidInput` |
| `atmospheric_refraction` | ° | [−5, 5] | `InvalidInput` |

## Handle errors

Propagate errors with `?`, or display them. `InvalidInput { name, reason }` identifies the first invalid time input or site field; correct it before retrying. `NoValue` means a computed field is nonfinite. Handle this as unavailable output. Use a fallback arm if matching the non-exhaustive `Error` enum.

## Accuracy

The [report](../validation-report.json) gives `worst` values of 20.27 for `spa_geocentric`, 2.667 for `spa_topocentric`, and 8.775 for `solar_position`. These are errors divided by `eps × scale`, not degrees or physical accuracy. [PLAN](../../PLAN.md) defines the scales, including time sensitivity for geocentric and combined position fields. Struct fields count separately in the report.

## Pitfalls

Zenith is measured from vertical; azimuth runs eastward from north in [0, 360)°. Pressure uses millibar here, while absolute air mass takes Pa. `Site::default()` has zero pressure, which is invalid. Use `f64`; `f32` JD loses time resolution. The crate supplies no delta-T model or sunrise/sunset calculation ([PLAN](../../PLAN.md)).

## Related

[Convert dates to JD](julian-day-from-calendar-date.md), then compute [air mass](air-mass-and-extraterrestrial-irradiance.md) or [clear-sky irradiance](clear-sky-irradiance.md). See [`solar_position`](../../src/position.rs) for one call; reuse [`spa_geocentric`](../../src/spa_geocentric.rs) across sites with [`spa_topocentric`](../../src/spa_topocentric.rs).
