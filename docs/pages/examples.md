# Worked examples

Each example is a short task from daily solar work. Each one shows the Rust code, the same code in Python, and the printed result.

## Find the height and direction of the Sun at 18:00 UT in Golden, Colorado

The site is at latitude 39.742476 degrees and longitude -105.1786 degrees. The pressure is 820 millibar. The date is 21 June 2026, and the time is 18:00 UT, which is 0.75 day after midnight.

```rust
use ricemath_solar::{Error, Site, julian_day, solar_position};

fn main() -> Result<(), Error> {
    let site = Site {
        latitude: 39.742_476,
        longitude: -105.1786,
        pressure: 820.0,
        ..Site::default()
    };
    let jd = julian_day(2026, 6, 21.75)?;
    let sun = solar_position(jd, 67.0, &site)?;
    println!("zenith {:.4} degrees", sun.zenith);
    println!("azimuth {:.4} degrees", sun.azimuth);
    Ok(())
}
```

```python
from pyrmathsolar import Site, julian_day, solar_position

site = Site(latitude=39.742476, longitude=-105.1786, pressure=820.0)
jd = julian_day(2026, 6, 21.75)
sun = solar_position(jd, 67.0, site)
print(f"zenith {sun.zenith:.4f} degrees")
print(f"azimuth {sun.azimuth:.4f} degrees")
```

The program prints:

```text
zenith 20.9862 degrees
azimuth 136.3080 degrees
```

The zenith angle is the angle from straight up. A zenith of 21 degrees means the Sun is high, and the azimuth of 136 degrees (measured from north) means it is in the southeast. A panel that faces the Sun gets strong light at this hour.

## Estimate the clear-sky global horizontal irradiance when the zenith angle is 30 degrees

The Sun is 30 degrees from straight up. The Haurwitz model gives the global irradiance on a flat surface under a clear sky. The result is in watts per square metre (W/m²).

```rust
use ricemath_solar::{Error, haurwitz_ghi};

fn main() -> Result<(), Error> {
    let ghi = haurwitz_ghi(30.0)?;
    println!("clear-sky GHI {:.2} W/m2", ghi);
    Ok(())
}
```

```python
from pyrmathsolar import haurwitz_ghi

ghi = haurwitz_ghi(30.0)
print(f"clear-sky GHI {ghi:.2f} W/m2")
```

The program prints:

```text
clear-sky GHI 888.27 W/m2
```

This value is the clear-sky irradiance at this angle from the Haurwitz model. A cloudy day gives less light on the same flat surface.

## Find the angle-of-incidence factor for a panel at 60 degrees

The light hits the panel at 60 degrees from the normal. The ASHRAE model gives a factor between 0 and 1. The factor is 1 when the light is straight on. The constant b0 is 0.05.

```rust
use ricemath_solar::{Error, ashrae_iam};

fn main() -> Result<(), Error> {
    let factor = ashrae_iam(60.0, 0.05)?;
    println!("IAM factor {:.4}", factor);
    Ok(())
}
```

```python
from pyrmathsolar import ashrae_iam

factor = ashrae_iam(60.0, 0.05)
print(f"IAM factor {factor:.4f}")
```

The program prints:

```text
IAM factor 0.9500
```

The factor is the share of the light that gets through the glass at this angle. A factor of 0.95 means that the panel keeps 95 percent of the light that it would keep at normal incidence.
