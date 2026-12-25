//! Maximum power point of a module at 800 W/m^2 and 50 degrees C (De Soto parameters).
use std::io::Write;

use ricemath_solar::single_diode::{desoto_parameters, max_power_point};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let p = desoto_parameters(
        800.0_f64,
        50.0,
        0.003,
        1.8,
        6.0,
        1e-10,
        300.0,
        0.3,
        1.121,
        -0.000_267_7,
    )?;
    let m = max_power_point(p.il, p.i0, p.a, p.rs, p.rsh)?;
    writeln!(std::io::stdout(), "{m:?}")?;
    Ok(())
}
