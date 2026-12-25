//! Writes the validation report (JSON) to the path that is the first argument.
//!
//! For each public function and each float type of its fixture rows, the report replays all
//! rows with checked field access and gives the number of rows, the number of error rows
//! and the largest route O error in units of `eps * scale`. Replay rejects a failed row,
//! so a written report means that every row passed. The order and the number form are fixed:
//! two runs give the same bytes.

use std::collections::HashMap;
use std::io;

use ricemath_solar::cell_temperature::{
    generic_linear_temperature, noct_simple_temperature, ross_temperature,
};
use ricemath_solar::decomposition::{
    airmass_kasten1966, boland, boland_diffuse_fraction, clearsky_index, closure_dhi, closure_dni,
    closure_ghi, disc, disc_kn, orgill_hollands, orgill_hollands_diffuse_fraction,
};
use ricemath_solar::delta_t::delta_t;
use ricemath_solar::geometry::{
    masked_sky_view_factor, masking_angle, profile_angle, row_shaded_fraction,
    tracker_ideal_rotation, tracker_rotation, tracker_surface,
};
use ricemath_solar::iam::{sapm_iam, schlick_iam, table_iam};
use ricemath_solar::position::{
    analytic_sun_position, daily_extraterrestrial_horizontal, hour_angle, sun_rise_transit_set,
    sunset_hour_angle,
};
use ricemath_solar::single_diode::{
    current_at_voltage, desoto_parameters, max_power_point, open_circuit_voltage,
    short_circuit_current, voltage_at_current,
};
use ricemath_solar::transposition::{
    king_sky_diffuse, klucher_sky_diffuse, perez_components, perez_sky_diffuse, reindl_sky_diffuse,
};

use ricemath_solar::{
    Components, Error, Float, Geocentric, Site, Topocentric, absolute_air_mass, ashrae_iam,
    beam_component, clearness_index, cos_angle_of_incidence, erbs, erbs_diffuse_fraction,
    extraterrestrial_irradiance, faiman_temperature, ground_diffuse, haurwitz_ghi,
    hay_davies_sky_diffuse, ineichen_perez, isotropic_sky_diffuse, julian_day, martin_ruiz_iam,
    physical_iam, pvsyst_temperature, relative_air_mass, sandia_cell_temperature,
    sandia_module_temperature, solar_position, spa_geocentric, spa_topocentric, unix_to_julian_day,
};

/// Invalid fixture data or a failed validation check.
fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

/// One row with checked access by column name.
struct Row<'a> {
    columns: &'a [&'a str],
    fields: Vec<&'a str>,
}

impl Row<'_> {
    fn field(&self, name: &str) -> io::Result<&str> {
        let index = self
            .columns
            .iter()
            .position(|&column| column == name)
            .ok_or_else(|| invalid(format!("no column {name}")))?;
        self.fields
            .get(index)
            .copied()
            .ok_or_else(|| invalid(format!("missing field {name}")))
    }

    fn number(&self, name: &str) -> io::Result<f64> {
        self.field(name)?
            .parse()
            .map_err(|e| invalid(format!("bad number in {name}: {e}")))
    }

    fn args<T: Float>(&self) -> io::Result<Vec<T>> {
        let mut args = Vec::new();
        for i in 1..=10 {
            let name = format!("a{i}");
            if self.field(&name)? != "-" {
                args.push(T::from_f64(self.number(&name)?));
            }
        }
        Ok(args)
    }
}

/// Last value and bound for each monotonic group, as in the test replay helper.
type Last = HashMap<(String, Vec<String>), (f64, f64)>;

/// Checks routes O and X without changing the order of their arithmetic.
fn value_row<T: Float>(row: &Row<'_>, y: f64, worst: &mut f64) -> io::Result<f64> {
    let o = row.number("o")?;
    let unit = T::EPSILON.to_f64() * row.number("scale")?;
    let bound = row.number("k")? * unit;
    if unit > 0.0 {
        *worst = worst.max((y - o).abs() / unit);
    }
    if (y - o).abs() > bound || y.is_nan() {
        return Err(invalid(format!(
            "route O: got {y:e}, oracle {o:e}, bound {bound:e}"
        )));
    }
    if row.field("x")? != "-" {
        let x = row.number("x")?;
        if (y - x).abs() > bound + (x - o).abs() || y.is_nan() {
            return Err(invalid(format!("route X: got {y:e}, reference {x:e}")));
        }
    }
    Ok(bound)
}

/// Checks the same monotonic groups and step bound as the test replay helper.
fn monotonic_row(row: &Row<'_>, y: f64, bound: f64, last: &mut Last) -> io::Result<()> {
    let way = row.field("mono")?;
    if way != "-" {
        let args = row
            .fields
            .get(3..12)
            .ok_or_else(|| invalid("missing monotonic arguments"))?;
        let key = (
            row.field("variant")?.to_string(),
            args.iter().map(ToString::to_string).collect(),
        );
        if let Some((py, pb)) = last.insert(key, (y, bound)) {
            let step = if way == "up" { py - y } else { y - py };
            if step > 2.0 * bound.max(pb) {
                return Err(invalid(format!("route P: not {way}: {py:e} then {y:e}")));
            }
        }
    }
    Ok(())
}

/// Replays fixture text with checked parsing; invalid data never produces a report.
fn replay_text<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
    text: &str,
    function: &str,
    f: F,
) -> io::Result<(usize, usize, f64)> {
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines
        .next()
        .ok_or_else(|| invalid("no column line"))?
        .split('\t')
        .collect();
    // Check the schema even when there are no matching rows.
    let header = Row {
        columns: &columns,
        fields: columns.clone(),
    };
    for name in [
        "function", "variant", "error", "o", "scale", "k", "x", "mono",
    ] {
        header.field(name)?;
    }
    let (mut rows, mut error_rows, mut worst) = (0, 0, 0.0_f64);
    let mut last = Last::new();
    for line in lines {
        let row = Row {
            columns: &columns,
            fields: line.split('\t').collect(),
        };
        if row.fields.len() != columns.len() {
            return Err(invalid(format!("bad row {line:?}")));
        }
        if row.field("function")? != function {
            continue;
        }
        rows += 1;
        let args = row.args::<T>()?;
        let got = f(row.field("variant")?, &args);
        let want = row.field("error")?;
        if want != "-" {
            error_rows += 1;
            let ok = match want.strip_prefix("InvalidInput:") {
                Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                return Err(invalid(format!("{function}: expected {want}, got {got:?}")));
            }
            continue;
        }
        let y = got
            .map_err(|e| invalid(format!("{function}: unexpected error {e}")))?
            .to_f64();
        let bound = value_row::<T>(&row, y, &mut worst)?;
        monotonic_row(&row, y, bound, &mut last)?;
    }
    if rows == 0 {
        return Err(invalid(format!("no rows of {function}")));
    }
    Ok((rows, error_rows, worst))
}

/// Reads the same type-specific fixture file as the test helper.
fn replay<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> io::Result<(usize, usize, f64)> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    replay_text::<T, _>(&std::fs::read_to_string(path)?, function, f)
}

/// Replays one function for one type and adds its line to the report.
fn entry<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
    lines: &mut Vec<String>,
    name: &str,
    f: F,
) -> io::Result<()> {
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let (rows, error_rows, worst) = replay::<T, _>(name, f)?;
    lines.push(format!(
        "{{\"name\": \"{name}\", \"type\": \"{kind}\", \"rows\": {rows}, \
         \"error_rows\": {error_rows}, \"worst\": {worst:.3e}}}"
    ));
    Ok(())
}

/// The two entries of a generic function: f64, then f32.
macro_rules! both {
    ($lines:ident, $name:literal, $f:expr) => {
        entry::<f64, _>($lines, $name, $f)?;
        entry::<f32, _>($lines, $name, $f)?;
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
fn sun(lines: &mut Vec<String>) -> io::Result<()> {
    entry::<f64, _>(lines, "julian_day", |v, a| {
        let (y, m) = year_month(v)?;
        let [day] = take(a)?;
        julian_day(y, m, day)
    })?;
    entry::<f64, _>(lines, "unix_to_julian_day", |_, a| {
        let [x] = take(a)?;
        unix_to_julian_day(x)
    })?;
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
    })?;
    entry::<f64, _>(lines, "spa_topocentric", topocentric_row)?;
    entry::<f64, _>(lines, "solar_position", position_row)?;
    Ok(())
}

/// Clear sky, decomposition and transposition.
fn irradiance(lines: &mut Vec<String>) -> io::Result<()> {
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
    Ok(())
}

/// Incidence angle modifiers and cell temperature.
fn module(lines: &mut Vec<String>) -> io::Result<()> {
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
    Ok(())
}

/// The column names of a file of `tests/data/`: the line that starts with `function`, or the
/// comment line `# function ...`, as in the test helper `tests/common/data.rs`.
fn data_columns(text: &str) -> io::Result<Vec<&str>> {
    for line in text.lines() {
        if line.starts_with("function\t") {
            return Ok(line.split('\t').collect());
        }
        if let Some(rest) = line.strip_prefix("# function ") {
            let words = rest.split(['(', ';']).next().unwrap_or("");
            let mut out = vec!["function"];
            out.extend(words.split_whitespace());
            return Ok(out);
        }
    }
    Err(invalid("no column line"))
}

/// The difference of two values; an azimuth is compared modulo 360 degrees.
fn gap(function: &str, a: f64, b: f64) -> f64 {
    let d = (a - b).abs();
    if function.ends_with("azimuth") {
        d.min((360.0 - d).abs())
    } else {
        d
    }
}

/// Checks routes O and X of a value row and returns the route O error in units of the row.
/// The unit is `eps * scale`, or `eps * max(|o|, 1)` for a file with the column `tol`.
fn data_value_row<T: Float>(row: &Row<'_>, function: &str, y: f64) -> io::Result<f64> {
    let eps = T::EPSILON.to_f64();
    let o = row.number("o")?;
    let (bound, unit) = if row.columns.contains(&"tol") {
        (row.number("tol")?, eps * o.abs().max(1.0))
    } else {
        let unit = eps * row.number("scale")?;
        (row.number("k")? * unit, unit)
    };
    if gap(function, y, o) > bound || y.is_nan() {
        return Err(invalid(format!(
            "{function}: route O: got {y:e}, oracle {o:e}, bound {bound:e}"
        )));
    }
    if row.field("x")? != "-" {
        let x = row.number("x")?;
        if gap(function, y, x) > bound + gap(function, x, o) {
            return Err(invalid(format!(
                "{function}: route X: got {y:e}, reference {x:e}"
            )));
        }
    }
    Ok(if unit > 0.0 {
        gap(function, y, o) / unit
    } else {
        0.0
    })
}

/// Checks that an error row got the error that it names.
fn data_error_row<T: Float>(function: &str, want: &str, got: &Result<T, Error>) -> io::Result<()> {
    let want = want.strip_prefix("InvalidInput:").unwrap_or(want);
    let ok = match got {
        Err(Error::InvalidInput { name, .. }) => *name == want,
        Err(Error::NoValue { .. }) => want == "NoValue",
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(invalid(format!("{function}: expected {want}, got {got:?}")))
    }
}

/// Replays the rows of one function (the row names `names`) of a file of `tests/data/`.
///
/// Same rules as the test helper `tests/common/data.rs` and the single-diode test: route O is
/// `|y - o| <= k * eps * scale` (or the column `tol`), and route X adds `|x - o|`.
/// The largest route O error is in the unit of `data_value_row`.
fn data_text<T: Float, F: Fn(&str, &str, &[T]) -> Result<T, Error>>(
    text: &str,
    names: &[&str],
    f: F,
) -> io::Result<(usize, usize, f64)> {
    let columns = data_columns(text)?;
    let header = Row {
        columns: &columns,
        fields: columns.clone(),
    };
    let last = header.fields.iter().position(|&c| c == "error");
    let last = last.ok_or_else(|| invalid("no column error"))?;
    let variant = ["variant", "part", "field"]
        .into_iter()
        .find(|name| columns.contains(name));
    let (mut rows, mut error_rows, mut worst) = (0, 0, 0.0_f64);
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let row = Row {
            columns: &columns,
            fields: line.split('\t').collect(),
        };
        if row.fields.len() != columns.len() {
            return Err(invalid(format!("bad row {line:?}")));
        }
        let function = row.field("function")?;
        if !names.contains(&function) {
            continue;
        }
        rows += 1;
        let mut args = Vec::new();
        for (name, field) in columns.iter().zip(&row.fields).take(last).skip(1) {
            if Some(*name) != variant && *field != "-" {
                args.push(T::from_f64(row.number(name)?));
            }
        }
        let variant_value = variant.map_or(Ok("-"), |name| row.field(name))?;
        let got = f(function, variant_value, &args);
        let want = row.field("error")?;
        if want != "-" {
            error_rows += 1;
            data_error_row(function, want, &got)?;
            continue;
        }
        let y = got
            .map_err(|e| invalid(format!("{function}: unexpected error {e}")))?
            .to_f64();
        worst = worst.max(data_value_row::<T>(&row, function, y)?);
    }
    if rows == 0 {
        return Err(invalid(format!("no rows of {names:?}")));
    }
    Ok((rows, error_rows, worst))
}

/// Replays a file of `tests/data/` for one type and adds the line of `name` to the report.
/// The `f32` rows are in the file with the suffix `_f32`.
fn data_entry<T: Float, F: Fn(&str, &str, &[T]) -> Result<T, Error>>(
    lines: &mut Vec<String>,
    name: &str,
    file: &str,
    names: &[&str],
    f: F,
) -> io::Result<()> {
    let (kind, file) = if T::MANTISSA_DIGITS == 53 {
        ("f64", file.to_string())
    } else {
        ("f32", file.replace(".tsv", "_f32.tsv"))
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(file);
    let (rows, error_rows, worst) = data_text::<T, _>(&std::fs::read_to_string(path)?, names, f)?;
    lines.push(format!(
        "{{\"name\": \"{name}\", \"type\": \"{kind}\", \"rows\": {rows}, \
         \"error_rows\": {error_rows}, \"worst\": {worst:.3e}}}"
    ));
    Ok(())
}

/// The two entries of a function with a file in `tests/data/`: f64, then f32.
/// The name of the report and the row names are the same unless the row names are given.
macro_rules! data_both {
    ($lines:ident, $name:literal, $file:literal, $f:expr) => {
        data_both!($lines, $name, $file, [$name], $f);
    };
    ($lines:ident, $name:literal, $file:literal, $rows:expr, $f:expr) => {
        data_entry::<f64, _>($lines, $name, $file, &$rows, $f)?;
        data_entry::<f32, _>($lines, $name, $file, &$rows, $f)?;
    };
}

/// Cell temperature models of the later releases.
fn models(lines: &mut Vec<String>) -> io::Result<()> {
    data_both!(
        lines,
        "ross_temperature",
        "cell_temperature_more.tsv",
        |_, _, a| {
            let [x, y, z] = take(a)?;
            ross_temperature(x, y, z)
        }
    );
    data_both!(
        lines,
        "noct_simple_temperature",
        "cell_temperature_more.tsv",
        |_, _, a| {
            let [b, c, d, e, f] = take(a)?;
            noct_simple_temperature(b, c, d, e, f)
        }
    );
    data_both!(
        lines,
        "generic_linear_temperature",
        "cell_temperature_more.tsv",
        |_, _, a| {
            let [b, c, d, e, f, g, h] = take(a)?;
            generic_linear_temperature(b, c, d, e, f, g, h)
        }
    );
    Ok(())
}

/// Decomposition models of the later releases.
fn decomposition(lines: &mut Vec<String>) -> io::Result<()> {
    data_both!(lines, "airmass_kasten1966", "disc.tsv", |_, _, a| {
        let [x] = take(a)?;
        airmass_kasten1966(x)
    });
    data_both!(lines, "disc_kn", "disc.tsv", |_, _, a| {
        let [x, y] = take(a)?;
        disc_kn(x, y)
    });
    data_both!(lines, "disc", "disc.tsv", |_, _, a| {
        let [x, y, z, w] = take(a)?;
        disc(x, y, z, w)
    });
    data_both!(
        lines,
        "boland_diffuse_fraction",
        "decomposition_more.tsv",
        |_, _, a| {
            let [x, y, z] = take(a)?;
            boland_diffuse_fraction(x, y, z)
        }
    );
    data_both!(lines, "boland", "decomposition_more.tsv", |_, v, a| {
        let [b, c, d, e, f] = take(a)?;
        boland(b, c, d, e, f).map(|p| pick(v, p))
    });
    data_both!(
        lines,
        "orgill_hollands_diffuse_fraction",
        "decomposition_more.tsv",
        |_, _, a| {
            let [x] = take(a)?;
            orgill_hollands_diffuse_fraction(x)
        }
    );
    data_both!(
        lines,
        "orgill_hollands",
        "decomposition_more.tsv",
        |_, v, a| {
            let [x, y, z] = take(a)?;
            orgill_hollands(x, y, z).map(|p| pick(v, p))
        }
    );
    data_both!(lines, "closure_dni", "closure.tsv", |_, _, a| {
        let [x, y, z] = take(a)?;
        closure_dni(x, y, z)
    });
    data_both!(lines, "closure_ghi", "closure.tsv", |_, _, a| {
        let [x, y, z] = take(a)?;
        closure_ghi(x, y, z)
    });
    data_both!(lines, "closure_dhi", "closure.tsv", |_, _, a| {
        let [x, y, z] = take(a)?;
        closure_dhi(x, y, z)
    });
    data_both!(lines, "clearsky_index", "closure.tsv", |_, _, a| {
        let [x, y, z] = take(a)?;
        clearsky_index(x, y, z)
    });
    Ok(())
}

/// Incidence angle modifiers of the later releases.
fn iam(lines: &mut Vec<String>) -> io::Result<()> {
    data_both!(lines, "schlick_iam", "iam_more.tsv", |_, _, a| {
        let [x] = take(a)?;
        schlick_iam(x)
    });
    data_both!(lines, "sapm_iam", "iam_more.tsv", |_, _, a| {
        let [x, b0, b1, b2, b3, b4, b5] = take(a)?;
        sapm_iam(x, &[b0, b1, b2, b3, b4, b5])
    });
    data_both!(lines, "table_iam", "iam_more.tsv", |_, _, a| {
        let [x, rest @ ..] = take::<_, 11>(a)?;
        table_iam(x, &rest[..5], &rest[5..])
    });
    Ok(())
}

/// Position and time functions of the later releases.
fn position(lines: &mut Vec<String>) -> io::Result<()> {
    // There are no `f32` rows of `delta_t`.
    data_entry::<f64, _>(lines, "delta_t", "delta_t.tsv", &["delta_t"], |_, _, a| {
        let [x] = take(a)?;
        delta_t(x)
    })?;
    data_both!(lines, "hour_angle", "sun_geometry.tsv", |_, _, a| {
        let [x, y, z] = take(a)?;
        hour_angle(x, y, z)
    });
    data_both!(
        lines,
        "analytic_sun_position",
        "sun_geometry.tsv",
        ["analytic_sun_position", "azimuth"],
        |f, _, a| {
            let [x, y, z] = take(a)?;
            analytic_sun_position(x, y, z).map(|v| if f == "azimuth" { v.1 } else { v.0 })
        }
    );
    data_both!(lines, "sunset_hour_angle", "sun_geometry.tsv", |_, _, a| {
        // The rows hold a third argument that this function does not take.
        let [x, y] = take(a.get(..2).unwrap_or(&[]))?;
        sunset_hour_angle(x, y)
    });
    data_both!(
        lines,
        "daily_extraterrestrial_horizontal",
        "sun_geometry.tsv",
        |_, _, a| {
            let [x, y, z] = take(a)?;
            daily_extraterrestrial_horizontal(x, y, z)
        }
    );
    entry_sun_times(lines)?;
    Ok(())
}

/// Row shading and tracker functions.
fn geometry(lines: &mut Vec<String>) -> io::Result<()> {
    data_both!(lines, "profile_angle", "row_shading.tsv", |_, _, a| {
        let [x, y, z] = take(a)?;
        profile_angle(x, y, z)
    });
    data_both!(lines, "masking_angle", "row_shading.tsv", |_, _, a| {
        let [x, y, z] = take(a)?;
        masking_angle(x, y, z)
    });
    data_both!(
        lines,
        "row_shaded_fraction",
        "row_shading.tsv",
        |_, _, a| {
            let [x, y, z] = take(a)?;
            row_shaded_fraction(x, y, z)
        }
    );
    data_both!(
        lines,
        "masked_sky_view_factor",
        "row_shading.tsv",
        |_, _, a| {
            // The rows hold a third argument that this function does not take.
            let [x, y] = take(a.get(..2).unwrap_or(&[]))?;
            masked_sky_view_factor(x, y)
        }
    );
    data_both!(lines, "tracker_ideal_rotation", "tracker.tsv", |_, _, a| {
        let [x, y, z, w] = take(a)?;
        tracker_ideal_rotation(x, y, z, w)
    });
    data_both!(lines, "tracker_rotation", "tracker.tsv", |_, _, a| {
        let [b, c, d, e, f, g, h] = take(a)?;
        tracker_rotation(b, c, d, e, f, g, h != Float::ZERO)
    });
    data_both!(
        lines,
        "tracker_surface",
        "tracker.tsv",
        ["tracker_surface", "tracker_surface_azimuth"],
        |f, _, a| {
            let [x, y, z] = take(a)?;
            tracker_surface(x, y, z).map(|s| if f == "tracker_surface" { s.0 } else { s.1 })
        }
    );
    Ok(())
}

/// Transposition and single-diode functions of the later releases.
fn more(lines: &mut Vec<String>) -> io::Result<()> {
    data_both!(
        lines,
        "reindl_sky_diffuse",
        "transposition_more.tsv",
        |_, _, a| {
            let [b, c, d, e, f, g, h, i] = take(a)?;
            reindl_sky_diffuse(b, c, d, e, f, g, h, i)
        }
    );
    data_both!(
        lines,
        "klucher_sky_diffuse",
        "transposition_more.tsv",
        |_, _, a| {
            let [b, c, d, e, f, g] = take(a)?;
            klucher_sky_diffuse(b, c, d, e, f, g)
        }
    );
    data_both!(
        lines,
        "king_sky_diffuse",
        "transposition_more.tsv",
        |_, _, a| {
            let [b, c, d, e] = take(a)?;
            king_sky_diffuse(b, c, d, e)
        }
    );
    data_both!(
        lines,
        "perez_sky_diffuse",
        "perez_sky_diffuse.tsv",
        |_, _, a| {
            let [b, c, d, e, f, g, h, i] = take(a)?;
            perez_sky_diffuse(b, c, d, e, f, g, h, i)
        }
    );
    data_both!(
        lines,
        "perez_components",
        "perez_sky_diffuse.tsv",
        |_, v, a| {
            let [b, c, d, e, f, g, h, i] = take(a)?;
            perez_components(b, c, d, e, f, g, h, i).map(|p| match v {
                "0" => p.isotropic,
                "1" => p.circumsolar,
                _ => p.horizon,
            })
        }
    );
    for name in [
        "desoto_parameters",
        "current_at_voltage",
        "voltage_at_current",
        "open_circuit_voltage",
        "short_circuit_current",
        "max_power_point",
    ] {
        single_diode_entry::<f64>(lines, name)?;
        single_diode_entry::<f32>(lines, name)?;
    }
    Ok(())
}

/// The sunrise, transit and sunset times (f64 only: `Site` is f64).
fn entry_sun_times(lines: &mut Vec<String>) -> io::Result<()> {
    data_entry::<f64, _>(
        lines,
        "sun_rise_transit_set",
        "sun_times.tsv",
        &["sun_rise_transit_set"],
        |_, v, a| {
            let [jd, dt, lat, lon, height, p, t, refraction] = take(a)?;
            let site = Site {
                latitude: lat,
                longitude: lon,
                elevation: height,
                pressure: p,
                temperature: t,
                atmospheric_refraction: refraction,
            };
            sun_rise_transit_set(jd, dt, &site).map(|s| match v {
                "transit" => s.transit,
                "sunrise" => s.sunrise,
                _ => s.sunset,
            })
        },
    )
}

/// One single-diode function; the column `field` picks the output of a struct.
fn single_diode_entry<T: Float>(lines: &mut Vec<String>, name: &str) -> io::Result<()> {
    data_entry::<T, _>(
        lines,
        name,
        "single_diode.tsv",
        &[name],
        |_, v, a| match name {
            "desoto_parameters" => {
                let [b, c, d, e, f, g, h, i, j, k] = take(a)?;
                let p = desoto_parameters(b, c, d, e, f, g, h, i, j, k)?;
                Ok(match v {
                    "il" => p.il,
                    "i0" => p.i0,
                    "a" => p.a,
                    "rs" => p.rs,
                    _ => p.rsh,
                })
            }
            "current_at_voltage" => {
                let [b, c, d, e, f, g] = take(a)?;
                current_at_voltage(b, c, d, e, f, g)
            }
            "voltage_at_current" => {
                let [b, c, d, e, f, g] = take(a)?;
                voltage_at_current(b, c, d, e, f, g)
            }
            "open_circuit_voltage" => {
                let [b, c, d, e, f] = take(a)?;
                open_circuit_voltage(b, c, d, e, f)
            }
            "short_circuit_current" => {
                let [b, c, d, e, f] = take(a)?;
                short_circuit_current(b, c, d, e, f)
            }
            _ => {
                let [b, c, d, e, f] = take(a)?;
                max_power_point(b, c, d, e, f).map(|m| match v {
                    "v_mp" => m.v_mp,
                    "i_mp" => m.i_mp,
                    "p_mp" => m.p_mp,
                    "i_sc" => m.i_sc,
                    "v_oc" => m.v_oc,
                    _ => m.fill_factor,
                })
            }
        },
    )
}

/// The functions of the later releases, in the order of the report.
fn later(lines: &mut Vec<String>) -> io::Result<()> {
    models(lines)?;
    decomposition(lines)?;
    iam(lines)?;
    position(lines)?;
    geometry(lines)?;
    more(lines)
}

fn main() -> io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no output path argument"))?;
    let mut lines = Vec::new();
    sun(&mut lines)?;
    irradiance(&mut lines)?;
    module(&mut lines)?;
    later(&mut lines)?;
    std::fs::write(path, format!("[\n{}\n]\n", lines.join(",\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_matches_committed_bytes() -> io::Result<()> {
        // Given the generated fixtures, when every report entry is replayed, then its bytes match.
        let mut lines = Vec::new();
        sun(&mut lines)?;
        irradiance(&mut lines)?;
        module(&mut lines)?;
        later(&mut lines)?;
        assert_eq!(
            format!("[\n{}\n]\n", lines.join(",\n")),
            include_str!("../docs/validation-report.json")
        );
        Ok(())
    }

    #[test]
    fn replay_rejects_malformed_numbers_and_wrong_error_results() {
        let text = include_str!("../tests/fixtures/values.tsv");
        let bad = text.replace("relative_air_mass\t-\t", "relative_air_mass\t-\tbad");
        assert!(
            replay_text::<f64, _>(&bad, "relative_air_mass", |_, a| {
                let [x] = take(a)?;
                relative_air_mass(x)
            })
            .is_err()
        );
        assert!(
            replay_text::<f64, _>(text, "relative_air_mass", |_, a| {
                let [x] = take(a)?;
                Ok(relative_air_mass(x).unwrap_or(f64::NAN))
            })
            .is_err()
        );
    }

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
