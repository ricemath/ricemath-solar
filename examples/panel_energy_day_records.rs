//! Native Rust records for the MATLAB transport test, separate from oracle fixtures.
use ricemath_solar::Site;
use ricemath_solar::whole_task::{ClearSky, Panel, panel_energy_day};
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for (month, tilt, turbidity, steps, latitude) in [
        (6, 30.0, 3.0, 1440, 48.0),
        (12, 60.0, 2.5, 1440, 48.0),
        (6, 30.0, 3.0, 288, 48.0),
        (12, 30.0, 3.0, 1440, 85.0),
    ] {
        let site = Site {
            latitude,
            longitude: 11.0,
            elevation: 500.0,
            pressure: 954.6,
            temperature: 12.0,
            atmospheric_refraction: 0.5667,
        };
        let panel = Panel {
            tilt,
            azimuth: 180.0,
            area_m2: 10.0,
            efficiency: 0.2,
        };
        let sky = ClearSky {
            linke_turbidity: turbidity,
            albedo: 0.2,
            solar_constant: 1361.0,
            delta_t: 69.2,
        };
        let result = panel_energy_day(2026, month, 21, 1.0, &site, &panel, &sky, steps)?;
        let args = [
            2026.0,
            f64::from(month),
            21.0,
            1.0,
            latitude,
            11.0,
            500.0,
            954.6,
            12.0,
            0.5667,
            tilt,
            180.0,
            10.0,
            0.2,
            turbidity,
            0.2,
            1361.0,
            69.2,
            f64::from(steps),
        ];
        let values = [
            result.beam,
            result.sky_diffuse,
            result.ground_reflected,
            result.plane_energy,
            result.horizontal_energy,
            result.peak_irradiance,
            result.peak_hour.unwrap_or(f64::NAN),
            result.sun_hours,
            result.output_kwh,
            f64::from(u8::from(result.peak_hour.is_some())),
        ];
        for value in args.iter().chain(&values) {
            write!(out, "{:016x} ", value.to_bits())?;
        }
        writeln!(out)?;
    }
    out.flush()?;
    Ok(())
}
