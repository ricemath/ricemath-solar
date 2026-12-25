//! Prints one call of each single-diode function (the values of the README examples).
use std::io::Write;

use ricemath_solar::single_diode::{
    current_at_voltage, max_power_point, open_circuit_voltage, short_circuit_current,
    voltage_at_current,
};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout();
    writeln!(
        out,
        "{:?}",
        current_at_voltage(30.0_f64, 6.0, 1e-10, 1.8, 0.3, 300.0)
    )?;
    writeln!(
        out,
        "{:?}",
        voltage_at_current(3.0_f64, 6.0, 1e-10, 1.8, 0.3, 300.0)
    )?;
    writeln!(
        out,
        "{:?}",
        open_circuit_voltage(6.0_f64, 1e-10, 1.8, 0.3, 300.0)
    )?;
    writeln!(
        out,
        "{:?}",
        short_circuit_current(6.0_f64, 1e-10, 1.8, 0.3, 300.0)
    )?;
    writeln!(
        out,
        "{:?}",
        max_power_point(6.0_f64, 1e-10, 1.8, 0.3, 300.0)
    )?;
    Ok(())
}
