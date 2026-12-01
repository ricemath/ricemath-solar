# Compute incidence angle, air mass and extraterrestrial irradiance

Compute the angle-of-incidence cosine (dimensionless), Kasten and Young (1989) relative optical air mass, pressure-corrected absolute air mass, and Spencer (1971) extraterrestrial direct normal irradiance in W/m² with the root geometry functions.

## Compute air mass and beam geometry

This complete test body returns `Result<(), Error>`; use that return type in an application function. Example angles are degrees; pressure is Pa.

```rust
use ricemath_solar::{
    Error, absolute_air_mass, cos_angle_of_incidence, extraterrestrial_irradiance,
    relative_air_mass,
};
let cosine = cos_angle_of_incidence(0.0_f64, 180.0, 0.0, 90.0)?;
let relative = relative_air_mass(60.0_f64)?; // Apparent zenith, degrees.
let absolute = absolute_air_mass(relative, 101_325.0)?; // Pressure, Pa.
let extra = extraterrestrial_irradiance(1.0_f64, 1361.0)?; // Day of year; W/m².
println!(
    "AOI cosine: {cosine}; relative AM: {relative}; absolute AM: {absolute}; DNI extra: {extra} W/m²"
);
assert_eq!(cosine, 1.0);
assert!(absolute.is_finite() && extra > 0.0);
assert!(matches!(
    relative_air_mass(180.0_f64),
    Err(Error::NoValue { .. })
));
Ok::<(), Error>(())
```

## Inputs

All inputs must be finite and have the same type, `f32` or `f64`, per call. Ranges and conventions: [geometry spec](../../spec/geometry.yaml) and [rustdoc](../../src/geometry.rs).

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `surface_tilt`, `solar_zenith` / `zenith` | ° | [0, 180] | `InvalidInput` |
| `surface_azimuth`, `solar_azimuth` | °, same convention | [−360, 360] | `InvalidInput` |
| `relative_air_mass` | dimensionless | > 0 | `InvalidInput` |
| `pressure` | Pa | > 0 | `InvalidInput` |
| `day_of_year` | day, fractions allowed | [1, 367) | `InvalidInput` |
| `solar_constant` | W/m² | > 0 | `InvalidInput` |

## Handle errors

Use `?` to propagate errors or display `Error`. `InvalidInput { name, reason }` identifies the argument to correct. `relative_air_mass` returns `NoValue` above 90°; skip models that need air mass when the Sun is below the horizon. Exactly 90° has a value. Nonfinite computed results also return `NoValue`. Include a fallback arm when matching the non-exhaustive enum.

## Accuracy

The [report](../validation-report.json) records the following `worst` values:

| Function | f64 | f32 |
|---|---|---|
| `cos_angle_of_incidence` | 0.5844 | 0.3270 |
| `relative_air_mass` | 13.50 | 9.436 |
| `absolute_air_mass` | 0.2844 | 0.1458 |
| `extraterrestrial_irradiance` | 0.7224 | 0.3969 |

These are errors divided by `eps × scale` ([PLAN](../../PLAN.md)), not physical model accuracy or universal relative error. `f32` and `f64` have different epsilons.

## Pitfalls

Use degrees, not radians, and apparent zenith from vertical, not elevation. A negative AOI cosine means the Sun is behind the plane. Day of year is not JD; 1 means January 1 at 0 h. Extraterrestrial irradiance is normal, not horizontal. Pressure is Pa here, unlike SPA's millibar. Choose `f64` to retain more precision.

## Related

Get angles from [SPA](solar-position-spa.md); use air mass and extraterrestrial DNI for [clear sky](clear-sky-irradiance.md). [`beam_component`](../../src/transposition.rs) projects DNI and clips back-side illumination; [`clearness_index`](../../src/decomposition.rs) uses extraterrestrial DNI to normalize GHI. See also [calendar JD](julian-day-from-calendar-date.md).
