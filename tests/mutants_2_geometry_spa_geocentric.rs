//! Regression checks for mutants of `src/geometry.rs` and `src/spa_geocentric.rs`.
use ricemath_solar::{Error, spa_geocentric};

/// The SPA apparent longitude is the geocentric longitude `L + 180` plus the nutation in
/// longitude and the aberration correction `-20.4898 / (3600 R)` (Reda and Andreas 2004).
/// The method adds 180 to `L` and then wraps the sum into `[0, 360)`. For `L` in `[180, 360)` the
/// sum is in `[360, 540)`, and the wrap subtracts 360 exactly (Sterbenz), so the rounding of the
/// sum stays visible. A path through `L - 180` gives other bits for about half of these dates.
#[test]
fn apparent_longitude_adds_180_then_wraps() -> Result<(), Error> {
    let mut wrapped = 0_u32;
    // Given UT Julian days over about 27 years from 2000-01-01, every 0.37 day.
    for step in 0_u32..27_000 {
        let jd = 2_451_545.0 + f64::from(step) * 0.37;
        // When the geocentric part is computed,
        let g = spa_geocentric(jd, 64.0)?;
        let sum = g.heliocentric_longitude + 180.0;
        let geocentric_longitude = if sum >= 360.0 {
            wrapped += 1;
            sum - 360.0
        } else {
            sum
        };
        // then the apparent longitude has the bits of the documented sum.
        let aberration = -20.4898 / (3600.0 * g.radius_vector);
        let expected = geocentric_longitude + g.nutation_longitude + aberration;
        assert_eq!(
            g.apparent_longitude.to_bits(),
            expected.to_bits(),
            "jd {jd}"
        );
    }
    assert!(wrapped > 10_000);
    Ok(())
}
