# Compute photovoltaic module and cell temperature

Estimate photovoltaic (PV) module and cell temperature in °C from plane-of-array irradiance, ambient air temperature and wind speed with Sandia, Faiman or PVsyst thermal models.

## Estimate temperature from irradiance and wind

This complete test body returns `Result<(), Error>`. Coefficients illustrate the API; supply coefficients for your module and mounting.

```rust
use ricemath_solar::{
    Error, faiman_temperature, pvsyst_temperature, sandia_cell_temperature,
    sandia_module_temperature,
};
let poa = 800.0_f64; // W/m² on the module plane.
let air = 25.0_f64; // Ambient air temperature, °C.
let wind = 2.0_f64; // m/s.
let module = sandia_module_temperature(poa, air, wind, -3.56, -0.075)?;
let cell = sandia_cell_temperature(poa, air, wind, -3.56, -0.075, 3.0)?;
let faiman = faiman_temperature(poa, air, wind, 25.0, 6.84)?;
let pvsyst = pvsyst_temperature(poa, air, wind, 29.0, 0.0, 0.2, 0.9)?;
println!("Sandia module: {module}; cell: {cell}; Faiman module: {faiman}; PVsyst cell: {pvsyst} °C");
assert!(cell > module);
assert_eq!(faiman_temperature(0.0_f64, air, wind, 25.0, 6.84)?, air);
assert!(matches!(faiman_temperature(poa, air, wind, 0.0, 6.84), Err(Error::InvalidInput { .. })));
Ok::<(), Error>(())
```

## Inputs

All inputs must be finite, using `f32` or `f64` consistently per call. See the [spec](../../spec/cell_temperature.yaml) and [rustdoc](../../src/cell_temperature.rs).

| Input | Unit | Valid range |
|---|---|---|
| `poa_global` | W/m² | ≥ 0 |
| `temp_air` | °C | finite |
| `wind_speed` | m/s | ≥ 0 |
| Sandia `a`, `b` | dimensionless exponent `a + b × wind_speed` | finite |
| Sandia `delta_t` | °C at 1000 W/m² | finite |
| Faiman `u0`, PVsyst `u_c` | W/(m²·K) | > 0 |
| Faiman `u1`, PVsyst `u_v` | W/(m²·K) per m/s | ≥ 0 |
| PVsyst `module_efficiency` | dimensionless | [0, 1) |
| PVsyst `alpha_absorption` | dimensionless | [0, 1] |

## Handle errors

Propagate errors with `?`. `InvalidInput { name, reason }` identifies the first invalid argument. `NoValue` means a computed temperature is nonfinite, for example from exponential overflow. Treat that result as unavailable and check your inputs and coefficients.

## Accuracy

The [report](../validation-report.json) records `worst` for `f64` / `f32`: Sandia module 0.3181 / 0.2609; Sandia cell 0.2785 / 0.2685; Faiman 0.3748 / 0.1546; PVsyst 0.3519 / 0.1701. These are errors divided by `eps × scale` ([PLAN](../../PLAN.md)), not °C uncertainty or physical model accuracy.

## Pitfalls

Use POA irradiance, not GHI. Sandia and Faiman module temperatures differ from cell temperature. Sandia cell `delta_t` is a thermal difference, not SPA delta-T in seconds. With ordinary finite coefficients, zero irradiance gives air temperature. The crate supplies no coefficient table.

## Related

[Transposition](irradiance-on-a-tilted-plane.md) supplies POA irradiance. [Erbs](erbs-irradiance-decomposition.md) splits measured GHI before transposition. [IAM](incidence-angle-modifiers.md) describes optical angular losses. Return to the [guide index](index.md).
