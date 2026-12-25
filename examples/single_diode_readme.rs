//! Prints one call of each single-diode function (the values of the README examples).
use ricemath_solar::single_diode::*;
fn main() {
    println!(
        "{:?}",
        desoto_parameters(
            800.0_f64, 50.0, 0.003, 1.8, 6.0, 1e-10, 300.0, 0.3, 1.121, -0.0002677
        )
    );
    println!(
        "{:?}",
        current_at_voltage(30.0_f64, 6.0, 1e-10, 1.8, 0.3, 300.0)
    );
    println!(
        "{:?}",
        voltage_at_current(3.0_f64, 6.0, 1e-10, 1.8, 0.3, 300.0)
    );
    println!(
        "{:?}",
        open_circuit_voltage(6.0_f64, 1e-10, 1.8, 0.3, 300.0)
    );
    println!(
        "{:?}",
        short_circuit_current(6.0_f64, 1e-10, 1.8, 0.3, 300.0)
    );
    println!("{:?}", max_power_point(6.0_f64, 1e-10, 1.8, 0.3, 300.0));
}
