//! Writes the Perez sky diffuse irradiance and its three parts for one sky.
use ricemath_solar::transposition::{perez_components, perez_sky_diffuse};
use std::io::Write;

fn main() -> std::io::Result<()> {
    let mut out = std::io::stdout();
    let sum = perez_sky_diffuse(30.0_f64, 180.0, 40.0, 170.0, 800.0, 150.0, 1361.0, 1.3);
    writeln!(out, "{sum:?}")?;
    let parts = perez_components(30.0_f64, 180.0, 40.0, 170.0, 800.0, 150.0, 1361.0, 1.3);
    writeln!(out, "{parts:?}")
}
