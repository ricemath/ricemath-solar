//! Emits native results for the shared language fixture replays; no oracle code is used.
use core::error::Error;
use core::ffi::CStr;
use ricemath_solar::Float;
use ricemath_solar_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

type Failure = Box<dyn Error>;

fn at<'a>(columns: &'a [&str], index: usize) -> Result<&'a str, Failure> {
    columns
        .get(index)
        .copied()
        .ok_or_else(|| "missing column".into())
}

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".into();
    }
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn arguments(function: &str, variant: &str, mut a: Vec<f64>) -> Result<Vec<f64>, Failure> {
    if function == "julian_day" {
        let (year, month) = variant.split_once('/').ok_or("expected year/month")?;
        a.splice(0..0, [year.parse()?, month.parse()?]);
    } else if function == "spa_topocentric" {
        let [ra, dec, radius, sidereal, site @ ..] = a.as_slice() else {
            return Err("missing topocentric arguments".into());
        };
        let mut full = vec![
            0.0, 0.0, *radius, 0.0, 0.0, 0.0, 0.0, *sidereal, *ra, *dec, 0.0,
        ];
        full.extend_from_slice(site);
        a = full;
    } else if function == "sunset_hour_angle" || function == "masked_sky_view_factor" {
        a.truncate(2);
    }
    Ok(a)
}

fn outcome(result: Result<(), Fault>, error: &str) -> Result<(i32, String), Failure> {
    match result {
        Ok(()) if error == "-" => Ok((0, String::from("-"))),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            let bytes = d.field.map(|ch| ch.to_ne_bytes()[0]);
            let field = CStr::from_bytes_until_nul(&bytes)?.to_str()?.to_owned();
            let expected = error.strip_prefix("InvalidInput:");
            if !((error == "NoValue" && d.code & 255 == 2)
                || (expected.unwrap_or(error) == field && error != "-" && d.code & 255 == 1))
            {
                return Err(format!("expected {error}, got {fault:?}").into());
            }
            Ok((
                d.code,
                if field.is_empty() {
                    String::from("-")
                } else {
                    field
                },
            ))
        }
        other => Err(format!("expected {error}, got {other:?}").into()),
    }
}

fn replay<T: Float>(file: &str, text: &str, out: &mut impl Write) -> Result<usize, Failure> {
    let mut header = Vec::new();
    let mut count = 0;
    for (line_number, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let c: Vec<_> = line.split('\t').collect();
        if line.starts_with("function\t") {
            header.clone_from(&c);
            continue;
        }
        let get = |name| -> Result<&str, Failure> {
            let index = header
                .iter()
                .position(|&s| s == name)
                .ok_or("missing header")?;
            at(&c, index)
        };
        let original = at(&c, 0)?;
        let function = match original {
            "azimuth" => "analytic_sun_position",
            "tracker_surface_azimuth" => "tracker_surface",
            name => name,
        };
        let number = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == function.as_bytes())
            .ok_or_else(|| format!("unknown function {function}"))?;
        let (variant, error, a) = if header.is_empty() {
            let a = c
                .iter()
                .skip(1)
                .take(3)
                .map(|v| v.parse())
                .collect::<Result<Vec<f64>, _>>()?;
            ("-", at(&c, 4)?, a)
        } else {
            let a = header
                .iter()
                .zip(&c)
                .filter(|(h, v)| {
                    h.starts_with('a') && h[1..].parse::<usize>().is_ok() && **v != "-"
                })
                .map(|(_, v)| v.parse())
                .collect::<Result<Vec<f64>, _>>()?;
            (
                if header.contains(&"variant") {
                    get("variant")?
                } else {
                    "-"
                },
                get("error")?,
                a,
            )
        };
        let args = arguments(function, variant, a)?;
        let mut values = Vec::new();
        let result = call::<T>(u32::try_from(number)?, &args, &mut values);
        let (status, field) =
            outcome(result, error).map_err(|e| format!("{file}:{line_number}: {e}"))?;
        let kind = if T::MANTISSA_DIGITS == 53 {
            "f64"
        } else {
            "f32"
        };
        writeln!(
            out,
            "R\t{kind}\t{number}\t{file}:{line_number}:{variant}\t{}\t{}\t{status}\t{field}",
            hex(&args),
            hex(&values)
        )?;
        count += 1;
    }
    Ok(count)
}

/// One native record for the whole-task function, which no shared fixture file covers.
/// The inputs are the site, panel and sky of the task text; the result comes from the call.
fn whole_task_record(out: &mut impl Write) -> Result<usize, Failure> {
    let args = [
        2026.0, 6.0, 21.0, 1.0, 48.0, 11.0, 500.0, 954.6, 12.0, 0.5667, 30.0, 180.0, 10.0, 0.2,
        3.0, 0.2, 1361.0, 69.2, 288.0,
    ];
    let number = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_bytes() == b"panel_energy_day")
        .ok_or("unknown function panel_energy_day")?;
    let mut values = Vec::new();
    call::<f64>(u32::try_from(number)?, &args, &mut values).map_err(|e| format!("{e:?}"))?;
    writeln!(
        out,
        "R\tf64\t{number}\twhole_task:{number}:-\t{}\t{}\t0\t-",
        hex(&args),
        hex(&values)
    )?;
    Ok(1)
}

fn main() -> Result<(), Failure> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    macro_rules! one {
        ($t:ty, $file:literal) => {
            count += replay::<$t>(
                $file,
                include_str!(concat!("../../tests/", $file)),
                &mut out,
            )?;
        };
    }
    macro_rules! both {
        ($file:literal, $f32:literal) => {
            one!(f64, $file);
            one!(f32, $f32);
        };
    }
    both!("fixtures/values.tsv", "fixtures/values_f32.tsv");
    both!(
        "data/cell_temperature_more.tsv",
        "data/cell_temperature_more_f32.tsv"
    );
    both!("data/closure.tsv", "data/closure_f32.tsv");
    both!(
        "data/decomposition_more.tsv",
        "data/decomposition_more_f32.tsv"
    );
    both!("data/iam_more.tsv", "data/iam_more_f32.tsv");
    both!("data/row_shading.tsv", "data/row_shading_f32.tsv");
    both!(
        "data/perez_sky_diffuse.tsv",
        "data/perez_sky_diffuse_f32.tsv"
    );
    both!("data/single_diode.tsv", "data/single_diode_f32.tsv");
    both!("data/sun_geometry.tsv", "data/sun_geometry_f32.tsv");
    one!(f64, "data/delta_t.tsv");
    one!(f64, "data/sun_times.tsv");
    both!("data/tracker.tsv", "data/tracker_f32.tsv");
    both!(
        "data/transposition_more.tsv",
        "data/transposition_more_f32.tsv"
    );
    count += whole_task_record(&mut out)?;
    writeln!(out, "END {count}")?;
    out.flush()?;
    Ok(())
}
