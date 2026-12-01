# Changelog

## Unreleased

- Repository seeded from the ricemath-ht-hx seed (gate, rules, licences) with lint standard v1.
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, `Site`,
  `Geocentric`, `Topocentric` and `Components`.
- `julian_day`, `unix_to_julian_day`, `cos_angle_of_incidence`, `relative_air_mass`, `absolute_air_mass`
  and `extraterrestrial_irradiance`, with unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 19 functions; the generated SPA term tables; fixtures for all
  functions with an mpmath oracle, an independent mpmath route and fluids or numpy values; fixture,
  spec and lint checks in the gate.
