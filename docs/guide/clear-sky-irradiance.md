# Compute clear-sky GHI, DNI and DHI

Compute clear-sky global horizontal irradiance (GHI) in W/m² with Haurwitz (1945), or GHI, direct normal irradiance (DNI) and diffuse horizontal irradiance (DHI) with Ineichen and Perez (2002), without the Perez enhancement factor.

## Estimate clear-sky irradiance

This complete test body returns `Result<(), Error>`; use that return type in an application function. Supply Linke turbidity yourself; the crate has no climatology.

```rust
use ricemath_solar::{
    Error, absolute_air_mass, extraterrestrial_irradiance, haurwitz_ghi, ineichen_perez,
    relative_air_mass,
};
let zenith = 60.0_f64; // Apparent zenith, degrees from vertical.
let am = absolute_air_mass(relative_air_mass(zenith)?, 101_325.0)?; // Pa.
let extra = extraterrestrial_irradiance(1.0_f64, 1361.0)?; // Day; solar constant W/m².
let ghi = haurwitz_ghi(zenith)?;
let c = ineichen_perez(zenith, am, 3.0, 0.0, extra)?; // Linke turbidity; altitude m.
println!(
    "Haurwitz GHI: {ghi} W/m²; Ineichen-Perez GHI: {}, DNI: {}, DHI: {} W/m²",
    c.ghi, c.dni, c.dhi
);
assert!(c.ghi.is_finite() && c.dni.is_finite() && c.dhi.is_finite());
assert_eq!(haurwitz_ghi(90.0_f32)?, 0.0);
assert_eq!(ineichen_perez(90.0_f64, am, 3.0, 0.0, extra)?.ghi, 0.0);
Ok::<(), Error>(())
```

## Inputs

All inputs must be finite, using `f32` or `f64` consistently within each call. Ranges: [clear-sky spec](../../spec/clearsky.yaml) and [rustdoc](../../src/clearsky.rs). Haurwitz takes only `zenith`; Ineichen-Perez takes all five inputs below.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `zenith` | ° from vertical | [0, 180] | `InvalidInput` |
| `air_mass` | absolute, dimensionless | > 0 | `InvalidInput` |
| `linke_turbidity` | dimensionless | ≥ 1 | `InvalidInput` |
| `altitude` | m | [−1000, 10000] | `InvalidInput` |
| `dni_extra` | W/m², normal | > 0 | `InvalidInput` |

## Handle errors

Propagate errors with `?` or display them. `InvalidInput { name, reason }` identifies the first invalid argument; correct it before retrying. `NoValue` means a computed component is nonfinite; handle the result as unavailable. Use a fallback arm when matching the non-exhaustive `Error` enum. Both models return zero at zenith ≥ 90°, after validating every input.

## Accuracy

The [report](../validation-report.json) gives `worst = 0.4868` (`f64`) and `0.5965` (`f32`) for Haurwitz; Ineichen-Perez gives `2.539` and `2.607`, respectively. These are errors divided by `eps × scale` ([PLAN](../../PLAN.md)), not W/m² uncertainty or agreement with measured weather. Component fields count separately. See the [geometry guide](air-mass-and-extraterrestrial-irradiance.md) for helper accuracy.

## Pitfalls

Use absolute air mass after pressure correction in Pa, not relative air mass. Above 90°, `relative_air_mass` returns `NoValue`: branch on nighttime before building that input. Do not pass zero air mass to bypass validation at night. Use apparent zenith, not elevation, and normal extraterrestrial DNI, not GHI. `f32` is supported, but has less precision than `f64`; SPA itself requires `f64`.

## Related

[SPA](solar-position-spa.md) supplies zenith. [Air mass and Spencer irradiance](air-mass-and-extraterrestrial-irradiance.md) supply the other solar inputs. [`erbs`](../../src/decomposition.rs) decomposes measured GHI; [`hay_davies_sky_diffuse`](../../src/transposition.rs) transposes sky diffuse to a tilted plane.
