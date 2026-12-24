# Find sunrise, sunset and day length

Find sunrise, solar noon and sunset as fractions of a UT day with `sun_rise_transit_set`, and the length of daylight in degrees of hour angle with `sunset_hour_angle`. `delta_t` estimates the TT − UT correction that the first function needs.

## Find sunrise, transit and sunset

This complete test body returns `Result<(), Error>`. The functions live in modules, not at the crate root. Times are fractions of a UT day after the supplied UT midnight, so 0.25 is 06:00 UT.

```rust
use ricemath_solar::delta_t::delta_t;
use ricemath_solar::position::{sun_rise_transit_set, sunset_hour_angle};
use ricemath_solar::time::julian_day;
use ricemath_solar::{Error, Site};
let midnight = julian_day(2024, 6, 21.0)?; // 0h UT: the Julian day ends in .5.
let dt = delta_t(2024.5_f64)?; // TT minus UT, seconds.
let site = Site {
    latitude: 40.0,
    pressure: 1013.25, // Millibar (hPa).
    ..Site::default()
};
let t = sun_rise_transit_set(midnight, dt, &site)?;
let half_day = sunset_hour_angle(40.0_f64, 23.44)?; // Degrees; declination in degrees.
println!(
    "Sunrise {}; transit {}; sunset {} (UT days); half day {half_day} deg",
    t.sunrise, t.transit, t.sunset
);
assert!(t.sunrise < t.transit && t.transit < t.sunset);
assert_eq!(sunset_hour_angle(80.0_f64, 23.44)?, 180.0);
let polar = Site {
    latitude: 80.0,
    ..site
};
assert!(matches!(
    sun_rise_transit_set(midnight, dt, &polar),
    Err(Error::NoValue { .. })
));
Ok::<(), Error>(())
```

## Inputs

All inputs are finite. See the [position rustdoc](../../src/position.rs) and the [delta-T rustdoc](../../src/delta_t.rs).

| Input | Unit | Valid range |
|---|---|---|
| `jd_0h_ut` | Julian days, UT midnight | [990557.5, 3912880.5], ending in `.5` |
| `delta_t` | s, TT − UT | [−8000, 8000] |
| `site` | as for `solar_position` | same checks; `pressure` must be > 0 even though it does not move the times |
| `latitude` | ° north | [−90, 90] |
| `declination` | ° | [−24, 24] |
| `year` (`delta_t`) | decimal year | [−2000, 6000] |

## Handle errors

Use `?` to propagate errors. `InvalidInput { name, reason }` names the first bad argument, including a Julian day that is not at midnight. `NoValue` from `sun_rise_transit_set` means the Sun does not cross the horizon that day (polar day or night).

## Accuracy

Rise and set times use one correction step and a fixed apparent horizon of −0.8333°. The rustdoc of `sun_rise_transit_set` states the bound: below 0.002° of Sun angle in the reference cases. Site elevation, pressure and temperature are checked but do not move the times. `delta_t` after the present is a prediction.

## Pitfalls

Results are UT day fractions, not clock times: add your time zone offset yourself, and expect an event near UT midnight to fall below 0 or above 1. `sunset_hour_angle` gives 180 for polar day and 0 for polar night, while `sun_rise_transit_set` returns an error there. The day count must be midnight, not the current instant.

## Related

[Solar position](solar-position-spa.md) gives the Sun's direction at one instant. [Julian day](julian-day-from-calendar-date.md) builds the midnight value. Return to the [guide index](index.md).
