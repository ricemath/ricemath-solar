# Transpose irradiance to a tilted plane

Compute plane-of-array (POA) irradiance in W/m² from direct normal, diffuse horizontal and global horizontal irradiance with isotropic sky or Hay and Davies sky diffuse, beam projection and ground reflection.

## Sum beam, sky diffuse and ground reflection

This complete test body returns `Result<(), Error>`. Use one sky model in each total; the example compares both.

```rust
use ricemath_solar::{
    Error, beam_component, ground_diffuse, hay_davies_sky_diffuse, isotropic_sky_diffuse,
};
let tilt = 30.0_f64; // Degrees from horizontal.
let azimuth = 180.0_f64; // Degrees eastward from north.
let beam = beam_component(tilt, azimuth, 60.0, 180.0, 600.0)?;
let ground = ground_diffuse(tilt, 500.0, 0.2)?; // GHI W/m²; albedo fraction.
let isotropic = isotropic_sky_diffuse(tilt, 200.0)?; // DHI W/m².
let hay = hay_davies_sky_diffuse(tilt, azimuth, 60.0, 180.0, 600.0, 200.0, 1361.0)?;
println!("Isotropic POA: {}; Hay-Davies POA: {} W/m²", beam + isotropic + ground, beam + hay + ground);
assert!(beam + hay + ground > 0.0);
assert_eq!(ground_diffuse(0.0_f64, 500.0, 0.2)?, 0.0);
assert_eq!(isotropic_sky_diffuse(0.0_f64, 200.0)?, 200.0);
assert_eq!(beam_component(180.0_f64, 0.0, 0.0, 0.0, 600.0)?, 0.0);
Ok::<(), Error>(())
```

## Inputs

All inputs must be finite, using `f32` or `f64` consistently per call. See the [spec](../../spec/transposition.yaml) and [rustdoc](../../src/transposition.rs).

| Input | Unit | Valid range |
|---|---|---|
| `surface_tilt`, `solar_zenith` | ° | [0, 180] |
| `surface_azimuth`, `solar_azimuth` | °, eastward from north | [−360, 360] |
| `dni`, `dhi`, `ghi` | W/m² | ≥ 0 |
| `dni_extra` | W/m², normal | > 0 |
| `albedo` | dimensionless fraction | [0, 1] |

## Handle errors

Propagate errors with `?`. `InvalidInput { name, reason }` identifies the first nonfinite or out-of-range input. `NoValue` means a component is nonfinite; handle it as unavailable. A beam behind the plane is zero, not an error.

## Accuracy

The [report](../validation-report.json) records `worst` for `f64` / `f32`: isotropic sky 0.3585 / 0.2912; ground 0.3013 / 0.2506; beam 0.3356 / 0.2900; Hay-Davies 4.213 / 5.228. These are errors divided by `eps × scale` ([PLAN](../../PLAN.md)), not W/m² uncertainty or physical model accuracy.

## Pitfalls

DNI is normal to the Sun; DHI and GHI are horizontal. Sum beam, ground and only one sky diffuse estimate. Hay-Davies uses a solar-zenith cosine floor of 0.01745. Supply albedo as a fraction. Surface tilt is measured from horizontal; solar zenith is measured from vertical.

## Related

[Erbs](erbs-irradiance-decomposition.md) supplies components from GHI; [clear sky](clear-sky-irradiance.md) estimates them without clouds. Use POA for [temperature](photovoltaic-cell-temperature.md), and incidence angle for [optical modifiers](incidence-angle-modifiers.md). Return to the [guide index](index.md).
