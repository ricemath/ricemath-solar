//! Writes the validation report (JSON) to the path that is the first argument.
//!
//! For each public function and each float type of its fixture rows, the report replays all
//! rows with the helper of the tests and gives the number of rows, the number of error rows
//! and the largest route O error in units of `eps * scale`. The helper panics on a failed row,
//! so a written report means that every row passed. The order and the number form are fixed:
//! two runs give the same bytes.

#[path = "../tests/common/mod.rs"]
mod common;

use ricemath_solar::{
    Components, Error, Float, Geocentric, Site, Topocentric, absolute_air_mass, ashrae_iam,
    beam_component, clearness_index, cos_angle_of_incidence, erbs, erbs_diffuse_fraction,
    extraterrestrial_irradiance, faiman_temperature, ground_diffuse, haurwitz_ghi,
    hay_davies_sky_diffuse, ineichen_perez, isotropic_sky_diffuse, julian_day, martin_ruiz_iam,
    physical_iam, pvsyst_temperature, relative_air_mass, sandia_cell_temperature,
    sandia_module_temperature, solar_position, spa_geocentric, spa_topocentric, unix_to_julian_day,
};

/// Replays one function for one type and adds its line to the report.
fn entry<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
    lines: &mut Vec<String>,
    name: &str,
    f: F,
) {
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let (rows, error_rows, worst) = common::replay::<T, _>(name, f);
    lines.push(format!(
        "{{\"name\": \"{name}\", \"type\": \"{kind}\", \"rows\": {rows}, \
         \"error_rows\": {error_rows}, \"worst\": {worst:.3e}}}"
    ));
}

/// The two entries of a generic function: f64, then f32.
macro_rules! both {
    ($lines:ident, $name:literal, $f:expr) => {
        entry::<f64, _>($lines, $name, $f);
        entry::<f32, _>($lines, $name, $f);
    };
}

/// The year and the month of the column `variant` of a `julian_day` row (`year/month`).
fn year_month(variant: &str) -> Result<(i32, u32), Error> {
    let parts = variant
        .split_once('/')
        .and_then(|(y, m)| Some((y.parse().ok()?, m.parse().ok()?)));
    parts.ok_or(Error::InvalidInput {
        name: "variant",
        reason: "expected year/month",
    })
}

fn geocentric_field(variant: &str, g: &Geocentric) -> f64 {
    match variant {
        "heliocentric_longitude" => g.heliocentric_longitude,
        "heliocentric_latitude" => g.heliocentric_latitude,
        "radius_vector" => g.radius_vector,
        "nutation_longitude" => g.nutation_longitude,
        "nutation_obliquity" => g.nutation_obliquity,
        "true_obliquity" => g.true_obliquity,
        "apparent_longitude" => g.apparent_longitude,
        "apparent_sidereal_time" => g.apparent_sidereal_time,
        "right_ascension" => g.right_ascension,
        "declination" => g.declination,
        "equation_of_time" => g.equation_of_time,
        _ => f64::NAN,
    }
}

fn topocentric_field(variant: &str, t: &Topocentric) -> f64 {
    match variant {
        "hour_angle" => t.hour_angle,
        "right_ascension" => t.right_ascension,
        "declination" => t.declination,
        "elevation_uncorrected" => t.elevation_uncorrected,
        "elevation" => t.elevation,
        "zenith" => t.zenith,
        "azimuth" => t.azimuth,
        _ => f64::NAN,
    }
}

/// A field of a clear-sky or decomposition result. The `erbs` rows have no `ghi` variant.
fn pick<T: Float>(variant: &str, c: Components<T>) -> T {
    match variant {
        "ghi" => c.ghi,
        "dni" => c.dni,
        "dhi" => c.dhi,
        _ => T::NAN,
    }
}

/// The site of six arguments, in the order of the fields of [`Site`].
fn site(a: &[f64]) -> Site {
    Site {
        latitude: a[0],
        longitude: a[1],
        elevation: a[2],
        pressure: a[3],
        temperature: a[4],
        atmospheric_refraction: a[5],
    }
}

/// Time, geometry and the solar position.
fn sun(lines: &mut Vec<String>) {
    entry::<f64, _>(lines, "julian_day", |v, a| {
        let (y, m) = year_month(v)?;
        julian_day(y, m, a[0])
    });
    entry::<f64, _>(lines, "unix_to_julian_day", |_, a| unix_to_julian_day(a[0]));
    both!(lines, "cos_angle_of_incidence", |_, a| {
        cos_angle_of_incidence(a[0], a[1], a[2], a[3])
    });
    both!(lines, "relative_air_mass", |_, a| relative_air_mass(a[0]));
    both!(lines, "absolute_air_mass", |_, a| absolute_air_mass(
        a[0], a[1]
    ));
    both!(lines, "extraterrestrial_irradiance", |_, a| {
        extraterrestrial_irradiance(a[0], a[1])
    });
    entry::<f64, _>(lines, "spa_geocentric", |v, a| {
        spa_geocentric(a[0], a[1]).map(|g| geocentric_field(v, &g))
    });
    entry::<f64, _>(lines, "spa_topocentric", |v, a| {
        let g = Geocentric {
            right_ascension: a[0],
            declination: a[1],
            radius_vector: a[2],
            apparent_sidereal_time: a[3],
            ..Geocentric::default()
        };
        spa_topocentric(&g, &site(&a[4..])).map(|t| topocentric_field(v, &t))
    });
    entry::<f64, _>(lines, "solar_position", |v, a| {
        solar_position(a[0], a[1], &site(&a[2..])).map(|t| topocentric_field(v, &t))
    });
}

/// Clear sky, decomposition and transposition.
fn irradiance(lines: &mut Vec<String>) {
    both!(lines, "haurwitz_ghi", |_, a| haurwitz_ghi(a[0]));
    both!(lines, "ineichen_perez", |v, a| {
        ineichen_perez(a[0], a[1], a[2], a[3], a[4]).map(|c| pick(v, c))
    });
    both!(lines, "clearness_index", |_, a| clearness_index(
        a[0], a[1], a[2]
    ));
    both!(lines, "erbs_diffuse_fraction", |_, a| {
        erbs_diffuse_fraction(a[0])
    });
    both!(lines, "erbs", |v, a| {
        erbs(a[0], a[1], a[2]).map(|c| pick(v, c))
    });
    both!(lines, "isotropic_sky_diffuse", |_, a| {
        isotropic_sky_diffuse(a[0], a[1])
    });
    both!(lines, "ground_diffuse", |_, a| ground_diffuse(
        a[0], a[1], a[2]
    ));
    both!(lines, "beam_component", |_, a| {
        beam_component(a[0], a[1], a[2], a[3], a[4])
    });
    both!(lines, "hay_davies_sky_diffuse", |_, a| {
        hay_davies_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
    });
}

/// Incidence angle modifiers and cell temperature.
fn module(lines: &mut Vec<String>) {
    both!(lines, "ashrae_iam", |_, a| ashrae_iam(a[0], a[1]));
    both!(lines, "martin_ruiz_iam", |_, a| martin_ruiz_iam(a[0], a[1]));
    both!(lines, "physical_iam", |_, a| {
        physical_iam(a[0], a[1], a[2], a[3])
    });
    both!(lines, "sandia_module_temperature", |_, a| {
        sandia_module_temperature(a[0], a[1], a[2], a[3], a[4])
    });
    both!(lines, "sandia_cell_temperature", |_, a| {
        sandia_cell_temperature(a[0], a[1], a[2], a[3], a[4], a[5])
    });
    both!(lines, "faiman_temperature", |_, a| {
        faiman_temperature(a[0], a[1], a[2], a[3], a[4])
    });
    both!(lines, "pvsyst_temperature", |_, a| {
        pvsyst_temperature(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
    });
}

fn main() -> std::io::Result<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "no output path argument")
    })?;
    let mut lines = Vec::new();
    sun(&mut lines);
    irradiance(&mut lines);
    module(&mut lines);
    std::fs::write(path, format!("[\n{}\n]\n", lines.join(",\n")))
}
