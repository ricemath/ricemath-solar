//! Regression checks for mutants of `src/geometry.rs` and `src/spa_geocentric.rs`.
use ricemath_solar::{Error, spa_geocentric};

/// The SPA apparent longitude is the geocentric longitude `L + 180` plus the nutation in
/// longitude and the aberration correction `-20.4898 / (3600 R)` (Reda and Andreas 2004).
/// For a heliocentric longitude below 180 degrees, `L + 180` is already in `[0, 360)`, so it is
/// one correctly rounded addition. A path through `L - 180` and a wrap by 360 rounds twice.
#[test]
fn apparent_longitude_uses_one_rounding_for_the_geocentric_longitude() -> Result<(), Error> {
    let mut checked = 0_u32;
    // Given UT Julian days over about 27 years from 2000-01-01, every 0.37 day.
    for step in 0_u32..27_000 {
        let jd = 2_451_545.0 + f64::from(step) * 0.37;
        // When the geocentric part is computed,
        let g = spa_geocentric(jd, 64.0)?;
        if g.heliocentric_longitude >= 180.0 {
            continue;
        }
        checked += 1;
        // then the apparent longitude has the bits of the documented sum.
        let geocentric_longitude = g.heliocentric_longitude + 180.0;
        let aberration = -20.4898 / (3600.0 * g.radius_vector);
        let expected = geocentric_longitude + g.nutation_longitude + aberration;
        assert_eq!(
            g.apparent_longitude.to_bits(),
            expected.to_bits(),
            "jd {jd}"
        );
    }
    assert!(checked > 10_000);
    Ok(())
}
