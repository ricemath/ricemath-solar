# ricemath-solar

Solar resource relations in Rust: the solar position algorithm (SPA) of Reda and Andreas (2004) in `f64`,
and for `f32` and `f64` the clear-sky irradiance (Haurwitz, Ineichen and Perez), the decomposition of global
horizontal irradiance (clearness index, Erbs), the transposition to a tilted plane (isotropic and
Hay-Davies sky diffuse, ground-reflected, beam), the incidence angle modifiers (ASHRAE, Martin and Ruiz,
physical) and the module and cell temperature (Sandia, Faiman, PVsyst). `no_std`, no allocation, no unsafe
code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner, nothing published

Version 0.1.0 holds the 25 functions of the table below, and release 0.1 is ready for the owner
(`docs/release-checklist-0.1.md`). Nothing is on crates.io yet; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 70 digits (two independent calculations that must
agree), where one exists against an independent value (the solar position functions of the Python package
fluids, or numpy in float64), and by properties (bounds, monotonic groups, sums of components). Each tolerance is measured
for the stated method and is tight enough that the textbook forms fail where they cancel.

```rust
use ricemath_solar::{cos_angle_of_incidence, julian_day, relative_air_mass};

let jd = julian_day(2000, 1, 1.5).unwrap(); // 2451545.0 (J2000.0)
let am = relative_air_mass(48.2_f64).unwrap(); // 1.4997... (Kasten and Young)
let c = cos_angle_of_incidence(30.0_f64, 180.0, 40.0, 180.0).unwrap(); // cos 10 degrees
```

The position of the Sun at a site, then the clear-sky irradiance there:

```rust
use ricemath_solar::{
    Site, absolute_air_mass, extraterrestrial_irradiance, ineichen_perez, julian_day,
    relative_air_mass, solar_position,
};

let site = Site {
    latitude: 39.742_476,
    longitude: -105.1786,
    elevation: 1830.14,       // m
    pressure: 820.0,          // mbar
    temperature: 11.0,        // degrees Celsius
    atmospheric_refraction: 0.5667,
};
let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0).unwrap(); // 19:30:30 UT
let sun = solar_position(jd, 67.0, &site).unwrap(); // zenith 50.11, azimuth 194.34 degrees

// The absolute air mass takes the pressure in Pa; day of year 290; Linke turbidity 3.
let am = absolute_air_mass(relative_air_mass(sun.zenith).unwrap(), 82_000.0).unwrap();
let dni_extra = extraterrestrial_irradiance(290.0, 1361.0).unwrap();
let sky = ineichen_perez(sun.zenith, am, 3.0, site.elevation, dni_extra).unwrap();
assert!(sky.ghi > 0.0 && sky.dni > 0.0 && sky.dhi > 0.0);
```

Units: angles in degrees (zenith from the vertical, azimuth eastward from north), irradiance in W/m^2,
temperatures in degrees Celsius, pressure in Pa for the air mass and in millibar for the SPA site (as the
paper has it), wind speed in m/s, time as a Julian day (UT) and `delta_t = TT - UT` in seconds given by the
caller.

## Functions

The two error columns are the largest route O error (against the mpmath oracle) that
`docs/validation-report.json` records, in units of `eps * scale` of the fixture row (`eps = 2^-52` for
`f64`, `2^-23` for `f32`; `PLAN.md`, design point C8), rounded to four digits. `-` means that the function
has no `f32` rows. Angles are in degrees. An input outside the range is an error; the full rules are in
`spec/`.

| Function | What it gives | Stated range (short) | f64 | f32 |
|---|---|---|---|---|
| `julian_day` | Julian day of a calendar date | year [-2000, 6000], month [1, 12], day [1, 32) | 0 | - |
| `unix_to_julian_day` | Julian day of a Unix time | seconds finite | 0 | - |
| `cos_angle_of_incidence` | cosine of the angle of incidence on a tilted plane | tilt, zenith [0, 180]; azimuths [-360, 360] | 0.5844 | 0.3270 |
| `relative_air_mass` | Kasten-Young relative air mass | zenith [0, 180]; no value above 90 | 13.50 | 9.436 |
| `absolute_air_mass` | absolute air mass | relative air mass, pressure > 0 | 0.2844 | 0.1458 |
| `extraterrestrial_irradiance` | extraterrestrial irradiance (Spencer) | day of year [1, 367); solar constant > 0 | 0.7224 | 0.3969 |
| `spa_geocentric` | geocentric quantities of the SPA, with the equation of time | jd of years -2000 to 6000; delta_t [-8000, 8000] s | 20.27 | - |
| `spa_topocentric` | topocentric position of the Sun for a site | latitude [-90, 90]; longitude [-180, 180]; pressure (0, 5000] mbar | 2.667 | - |
| `solar_position` | topocentric position of the Sun at an instant (both SPA parts) | the rules of the two SPA parts | 8.775 | - |
| `haurwitz_ghi` | Haurwitz clear-sky global horizontal irradiance | zenith [0, 180] | 0.4868 | 0.5965 |
| `ineichen_perez` | Ineichen-Perez clear-sky GHI, DNI and DHI | zenith [0, 180]; air mass > 0; turbidity >= 1; altitude [-1000, 10000] m; dni_extra > 0 | 2.539 | 2.607 |
| `clearness_index` | clearness index | ghi >= 0; zenith [0, 180]; dni_extra > 0 | 0.2468 | 0.2224 |
| `erbs_diffuse_fraction` | Erbs diffuse fraction | clearness index [0, 1] | 13.03 | 8.987 |
| `erbs` | Erbs decomposition of GHI into DNI and DHI | ghi >= 0; zenith [0, 180]; dni_extra > 0 | 82.17 | 70.56 |
| `isotropic_sky_diffuse` | isotropic sky diffuse on a tilted plane | tilt [0, 180]; dhi >= 0 | 0.3585 | 0.2912 |
| `ground_diffuse` | ground-reflected irradiance on a tilted plane | tilt [0, 180]; ghi >= 0; albedo [0, 1] | 0.3013 | 0.2506 |
| `beam_component` | beam irradiance on a tilted plane | tilt, zenith [0, 180]; azimuths [-360, 360]; dni >= 0 | 0.3356 | 0.2900 |
| `hay_davies_sky_diffuse` | Hay-Davies sky diffuse on a tilted plane | angles as `beam_component`; irradiances >= 0; dni_extra > 0 | 4.213 | 5.228 |
| `ashrae_iam` | ASHRAE incidence angle modifier | aoi [0, 180]; b0 >= 0 | 0.4232 | 0.3544 |
| `martin_ruiz_iam` | Martin-Ruiz incidence angle modifier | aoi [0, 180]; a_r > 0 | 0.5000 | 0.4521 |
| `physical_iam` | physical (Fresnel and absorption) incidence angle modifier | aoi [0, 180]; n >= 1; extinction, thickness >= 0 | 2.000 | 1.014 |
| `sandia_module_temperature` | Sandia module temperature | poa, wind speed >= 0; temp_air, a, b finite | 0.3181 | 0.2609 |
| `sandia_cell_temperature` | Sandia cell temperature | as the module; delta_t finite | 0.2785 | 0.2685 |
| `faiman_temperature` | Faiman module temperature | poa, wind speed >= 0; u0 > 0; u1 >= 0 | 0.3748 | 0.1546 |
| `pvsyst_temperature` | PVsyst cell temperature | poa, wind speed >= 0; u_c > 0; u_v >= 0; efficiency [0, 1); absorption [0, 1] | 0.3519 | 0.1701 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
