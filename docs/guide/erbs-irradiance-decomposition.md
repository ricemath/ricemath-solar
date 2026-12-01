# Decompose global horizontal irradiance with Erbs

Decompose global horizontal irradiance (GHI) into direct normal irradiance (DNI) and diffuse horizontal irradiance (DHI), in W/m², with the Erbs, Klein and Duffie correlation.

## Estimate DNI and DHI from GHI

This complete test body returns `Result<(), Error>`. Use that return type in an application function.

```rust
use ricemath_solar::{Error, clearness_index, erbs, erbs_diffuse_fraction};
let ghi = 500.0_f64; // W/m², measured global horizontal irradiance.
let zenith = 60.0_f64; // Degrees from vertical.
let extra = 1361.0_f64; // Extraterrestrial DNI, W/m², supplied for this example.
let kt = clearness_index(ghi, zenith, extra)?;
let fraction = erbs_diffuse_fraction(kt)?;
let c = erbs(ghi, zenith, extra)?;
println!("Clearness index: {kt}; diffuse fraction: {fraction}");
println!("GHI: {}; DNI: {}; DHI: {} W/m²", c.ghi, c.dni, c.dhi);
assert_eq!(c.ghi, ghi);
assert!((c.dni * 0.5 + c.dhi - ghi).abs() < 1e-10);
let horizon = erbs(ghi, 87.0, extra)?;
assert_eq!(horizon.dni, 0.0);
assert_eq!(horizon.dhi, ghi);
assert!(matches!(erbs(-1.0_f64, zenith, extra), Err(Error::InvalidInput { .. })));
Ok::<(), Error>(())
```

## Inputs

All inputs must be finite, with the same `f32` or `f64` type per call. See the [spec](../../spec/decomposition.yaml) and [rustdoc](../../src/decomposition.rs).

| Input | Unit | Valid range |
|---|---|---|
| `ghi` | W/m² | ≥ 0 |
| `zenith` | ° from vertical | [0, 180] |
| `dni_extra` | W/m², normal | > 0 |
| `clearness_index` for `erbs_diffuse_fraction` | dimensionless | [0, 1] |

## Handle errors

Use `?` to propagate errors. `InvalidInput { name, reason }` identifies the first argument to correct. `NoValue` means a computed result is nonfinite; treat it as unavailable. Validation still applies at night.

## Accuracy

The [report](../validation-report.json) records `worst` for `f64` / `f32`: clearness index 0.2468 / 0.2224; diffuse fraction 13.03 / 8.987; Erbs components 82.17 / 70.56. These are errors divided by `eps × scale` ([PLAN](../../PLAN.md)), not W/m² uncertainty or physical model accuracy.

## Pitfalls

Use normal extraterrestrial irradiance, not its horizontal projection. The clearness index uses a cosine floor of 0.065 and is capped at 1. At zenith ≥ 87°, Erbs sets DNI to zero and DHI to GHI. Do not infer measured direct irradiance from that nighttime convention.

## Related

[Spencer irradiance](air-mass-and-extraterrestrial-irradiance.md) supplies extraterrestrial DNI; [SPA](solar-position-spa.md) supplies zenith. [Clear sky](clear-sky-irradiance.md) estimates cloud-free irradiance. [Transposition](irradiance-on-a-tilted-plane.md) uses the components on a tilted surface. Return to the [guide index](index.md).
