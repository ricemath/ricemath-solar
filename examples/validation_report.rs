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

/// The arguments of a row as an array of the length of the signature.
fn take<T: Float, const N: usize>(a: &[T]) -> Result<[T; N], Error> {
    a.try_into().map_err(|_| Error::InvalidInput {
        name: "args",
        reason: "wrong number of arguments",
    })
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

fn topocentric_row(variant: &str, a: &[f64]) -> Result<f64, Error> {
    let [
        ra,
        dec,
        radius,
        sidereal,
        lat,
        lon,
        height,
        p,
        t,
        refraction,
    ] = take(a)?;
    let g = Geocentric {
        right_ascension: ra,
        declination: dec,
        radius_vector: radius,
        apparent_sidereal_time: sidereal,
        ..Geocentric::default()
    };
    let s = Site {
        latitude: lat,
        longitude: lon,
        elevation: height,
        pressure: p,
        temperature: t,
        atmospheric_refraction: refraction,
    };
    spa_topocentric(&g, &s).map(|r| topocentric_field(variant, &r))
}

fn position_row(variant: &str, a: &[f64]) -> Result<f64, Error> {
    let [jd, delta_t, lat, lon, height, p, t, refraction] = take(a)?;
    let s = Site {
        latitude: lat,
        longitude: lon,
        elevation: height,
        pressure: p,
        temperature: t,
        atmospheric_refraction: refraction,
    };
    solar_position(jd, delta_t, &s).map(|r| topocentric_field(variant, &r))
}

/// Time, geometry and the solar position.
fn sun(lines: &mut Vec<String>) {
    entry::<f64, _>(lines, "julian_day", |v, a| {
        let (y, m) = year_month(v)?;
        let [day] = take(a)?;
        julian_day(y, m, day)
    });
    entry::<f64, _>(lines, "unix_to_julian_day", |_, a| {
        let [x] = take(a)?;
        unix_to_julian_day(x)
    });
    both!(lines, "cos_angle_of_incidence", |_, a| {
        let [x, y, z, w] = take(a)?;
        cos_angle_of_incidence(x, y, z, w)
    });
    both!(lines, "relative_air_mass", |_, a| {
        let [x] = take(a)?;
        relative_air_mass(x)
    });
    both!(lines, "absolute_air_mass", |_, a| {
        let [x, y] = take(a)?;
        absolute_air_mass(x, y)
    });
    both!(lines, "extraterrestrial_irradiance", |_, a| {
        let [x, y] = take(a)?;
        extraterrestrial_irradiance(x, y)
    });
    entry::<f64, _>(lines, "spa_geocentric", |v, a| {
        let [jd, delta_t] = take(a)?;
        spa_geocentric(jd, delta_t).map(|g| geocentric_field(v, &g))
    });
    entry::<f64, _>(lines, "spa_topocentric", topocentric_row);
    entry::<f64, _>(lines, "solar_position", position_row);
}

/// Clear sky, decomposition and transposition.
fn irradiance(lines: &mut Vec<String>) {
    both!(lines, "haurwitz_ghi", |_, a| {
        let [x] = take(a)?;
        haurwitz_ghi(x)
    });
    both!(lines, "ineichen_perez", |v, a| {
        let [x, y, z, w, u] = take(a)?;
        ineichen_perez(x, y, z, w, u).map(|c| pick(v, c))
    });
    both!(lines, "clearness_index", |_, a| {
        let [x, y, z] = take(a)?;
        clearness_index(x, y, z)
    });
    both!(lines, "erbs_diffuse_fraction", |_, a| {
        let [x] = take(a)?;
        erbs_diffuse_fraction(x)
    });
    both!(lines, "erbs", |v, a| {
        let [x, y, z] = take(a)?;
        erbs(x, y, z).map(|c| pick(v, c))
    });
    both!(lines, "isotropic_sky_diffuse", |_, a| {
        let [x, y] = take(a)?;
        isotropic_sky_diffuse(x, y)
    });
    both!(lines, "ground_diffuse", |_, a| {
        let [x, y, z] = take(a)?;
        ground_diffuse(x, y, z)
    });
    both!(lines, "beam_component", |_, a| {
        let [x, y, z, w, u] = take(a)?;
        beam_component(x, y, z, w, u)
    });
    both!(lines, "hay_davies_sky_diffuse", |_, a| {
        let [b, c, d, e, f, g, h] = take(a)?;
        hay_davies_sky_diffuse(b, c, d, e, f, g, h)
    });
}

/// Incidence angle modifiers and cell temperature.
fn module(lines: &mut Vec<String>) {
    both!(lines, "ashrae_iam", |_, a| {
        let [x, y] = take(a)?;
        ashrae_iam(x, y)
    });
    both!(lines, "martin_ruiz_iam", |_, a| {
        let [x, y] = take(a)?;
        martin_ruiz_iam(x, y)
    });
    both!(lines, "physical_iam", |_, a| {
        let [x, y, z, w] = take(a)?;
        physical_iam(x, y, z, w)
    });
    both!(lines, "sandia_module_temperature", |_, a| {
        let [x, y, z, w, u] = take(a)?;
        sandia_module_temperature(x, y, z, w, u)
    });
    both!(lines, "sandia_cell_temperature", |_, a| {
        let [b, c, d, e, f, g] = take(a)?;
        sandia_cell_temperature(b, c, d, e, f, g)
    });
    both!(lines, "faiman_temperature", |_, a| {
        let [x, y, z, w, u] = take(a)?;
        faiman_temperature(x, y, z, w, u)
    });
    both!(lines, "pvsyst_temperature", |_, a| {
        let [b, c, d, e, f, g, h] = take(a)?;
        pvsyst_temperature(b, c, d, e, f, g, h)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_rejects_missing_columns_and_bad_rows() {
        assert!(replay_text::<f64, _>("", "relative_air_mass", |_, _| Ok(0.0)).is_err());
        let text = include_str!("../tests/fixtures/values.tsv");
        let missing = text.replace("function\t", "missing\t");
        assert!(replay_text::<f64, _>(&missing, "relative_air_mass", |_, _| Ok(0.0)).is_err());
        let short = text.lines().find(|line| !line.starts_with('#')).unwrap();
        let short = format!("{short}\nrelative_air_mass");
        assert!(replay_text::<f64, _>(&short, "relative_air_mass", |_, _| Ok(0.0)).is_err());
    }

    #[test]
    fn replay_rejects_wrong_results_and_absent_functions() {
        let text = include_str!("../tests/fixtures/values.tsv");
        assert!(replay_text::<f64, _>(text, "relative_air_mass", |_, _| Ok(f64::NAN)).is_err());
        assert!(replay_text::<f64, _>(text, "absent", |_, _| Ok(0.0)).is_err());
    }
}
