# Compute incidence angle modifiers

Compute dimensionless incidence angle modifiers (IAM), or photovoltaic angular loss factors, with ASHRAE, Martin and Ruiz, or the physical Fresnel and Beer–Lambert model.

## Choose an optical angular loss model

This complete test body returns `Result<(), Error>`. Coefficients below illustrate the API; supply parameters for your module.

```rust
use ricemath_solar::{Error, ashrae_iam, martin_ruiz_iam, physical_iam};
let aoi = 60.0_f64; // Angle of incidence in degrees, not its cosine.
let ashrae = ashrae_iam(aoi, 0.05)?;
let martin_ruiz = martin_ruiz_iam(aoi, 0.16)?;
let physical = physical_iam(aoi, 1.526, 4.0, 0.002)?; // n; extinction 1/m; thickness m.
println!("IAM: ASHRAE {ashrae}; Martin-Ruiz {martin_ruiz}; physical {physical}");
assert!((0.0..=1.0).contains(&physical));
assert_eq!(ashrae_iam(0.0_f64, 0.05)?, 1.0);
assert_eq!(martin_ruiz_iam(90.0_f64, 0.16)?, 0.0);
assert_eq!(physical_iam(180.0_f64, 1.526, 4.0, 0.002)?, 0.0);
assert!(matches!(martin_ruiz_iam(aoi, 0.0), Err(Error::InvalidInput { .. })));
Ok::<(), Error>(())
```

## Inputs

All inputs must be finite, using `f32` or `f64` consistently per call. See the [spec](../../spec/iam.yaml) and [rustdoc](../../src/iam.rs).

| Input | Unit | Valid range |
|---|---|---|
| `aoi` | ° from surface normal | [0, 180] |
| `b0` (ASHRAE) | dimensionless | ≥ 0 |
| `a_r` (Martin-Ruiz) | dimensionless | > 0 |
| `n` (physical) | refractive index, dimensionless | ≥ 1 |
| `extinction` (physical) | 1/m | ≥ 0 |
| `thickness` (physical) | m | ≥ 0 |

## Handle errors

Use `?` to propagate errors. `InvalidInput { name, reason }` identifies the first invalid argument. `NoValue` means a computed result is nonfinite; handle it as unavailable. Coefficients are checked even when the angle would give zero.

## Accuracy

The [report](../validation-report.json) records `worst` for `f64` / `f32`: ASHRAE 0.4232 / 0.3544; Martin-Ruiz 0.5000 / 0.4521; physical IAM 2.000 / 1.014. These are errors divided by `eps × scale` ([PLAN](../../PLAN.md)), not physical model accuracy or universal relative error.

## Pitfalls

Supply AOI in degrees, not radians, zenith or an incidence cosine. All three models return 1 at normal incidence and zero at AOI ≥ 90°. Select the model whose coefficients you have; do not multiply these alternative modifiers together. No parameter table is supplied.

## Related

[Geometry](air-mass-and-extraterrestrial-irradiance.md) computes the incidence cosine. [Transposition](irradiance-on-a-tilted-plane.md) computes beam irradiance on the surface. [Temperature](photovoltaic-cell-temperature.md) uses POA irradiance. Return to the [guide index](index.md).
