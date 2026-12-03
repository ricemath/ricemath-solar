# Changelog

## Unreleased

- Python package `python/ricemath_solar` using ctypes, with fixture replay, thread checks and a checked example; see [docs/python.md](docs/python.md).

- WebAssembly module `wasm/` and private JavaScript wrapper, with declarations, fixture replay and a checked Node example; see [docs/wasm.md](docs/wasm.md).

- C library `capi/` (static and shared library, generated header `capi/include/ricemath_solar.h`, every function in f64 and the 20 generic ones also in f32, not published).

## 0.1.0 (not yet published)

Functions of release 0.1 (25), each in its module and re-exported at the crate root:

- Time and geometry: `julian_day`, `unix_to_julian_day`, `cos_angle_of_incidence`, `relative_air_mass`,
  `absolute_air_mass`, `extraterrestrial_irradiance`.
- Solar position (`f64`): `spa_geocentric`, `spa_topocentric`, `solar_position`.
- Clear sky and decomposition: `haurwitz_ghi`, `ineichen_perez`, `clearness_index`,
  `erbs_diffuse_fraction`, `erbs`.
- Transposition: `isotropic_sky_diffuse`, `ground_diffuse`, `beam_component`, `hay_davies_sky_diffuse`.
- Incidence angle modifiers: `ashrae_iam`, `martin_ruiz_iam`, `physical_iam`.
- Temperature: `sandia_module_temperature`, `sandia_cell_temperature`, `faiman_temperature`,
  `pvsyst_temperature`.

Validation report: `examples/validation_report.rs` writes the rows, error rows and largest route O error
of each function and type to `docs/validation-report.json`; the gate compares the committed file.

History:

- Repository seeded from the ricemath-ht-hx seed (gate, rules, licences) with lint standard v1.
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, `Site`,
  `Geocentric`, `Topocentric` and `Components`.
- `julian_day`, `unix_to_julian_day`, `cos_angle_of_incidence`, `relative_air_mass`, `absolute_air_mass`
  and `extraterrestrial_irradiance`, with unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 19 functions; the generated SPA term tables; fixtures for all
  functions with an mpmath oracle, an independent mpmath route and fluids or numpy values; fixture,
  spec and lint checks in the gate.
