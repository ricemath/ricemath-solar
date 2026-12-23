//! Shared code of `plain_api_unchanged.rs` and `plain_api_write.rs`: it reads the public Rust
//! signatures from `src/`, the declarations of `capi/include/ricemath_solar.h`, and computes the
//! result bits of the public scalar functions at three normal points.

use core::fmt::Write as _;
use ricemath_solar::{Components, Float, Site};
use std::fs;
use std::path::PathBuf;

/// Root of the repository.
pub(crate) fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Path of the pinned data.
pub(crate) fn data_path() -> PathBuf {
    root().join("tests/data/plain_api.txt")
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Reads the public items of one Rust source: `pub fn`, `pub const fn`, `pub struct`, `pub enum`
/// at column 0. Doc comments and attributes are dropped; the text is squeezed to single spaces.
fn rust_items(module: &str, text: &str, out: &mut Vec<(String, String)>) {
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let first = lines[i];
        let is_fn = first.starts_with("pub fn ") || first.starts_with("pub const fn ");
        let is_type = first.starts_with("pub struct ") || first.starts_with("pub enum ");
        if !(is_fn || is_type) {
            i += 1;
            continue;
        }
        let mut body = String::new();
        while i < lines.len() {
            let l = lines[i];
            let t = l.trim();
            i += 1;
            if t.starts_with("///") || t.starts_with("#[") {
                continue;
            }
            body.push_str(t);
            body.push(' ');
            let done = if is_fn {
                t.ends_with('{') || t.ends_with(';')
            } else {
                l == "}" || t.ends_with(';')
            };
            if done {
                break;
            }
        }
        let mut text = squash(&body);
        if is_fn {
            text = text.trim_end_matches('{').trim().to_string();
        }
        let kw = if is_fn { "fn " } else { "struct " };
        let kw = if !is_fn && text.starts_with("pub enum ") {
            "enum "
        } else {
            kw
        };
        let start = text.find(kw).map_or(0, |p| p + kw.len());
        let name: String = text[start..]
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        out.push((format!("sig {module}::{name}"), text));
    }
}

/// Every public signature of `src/` (without `src/generated/`), as (key, text).
pub(crate) fn rust_signatures() -> Vec<(String, String)> {
    let mut files: Vec<PathBuf> = fs::read_dir(root().join("src"))
        .expect("src")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    let mut out = Vec::new();
    for p in files {
        let module = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        if module == "lib" {
            continue;
        }
        rust_items(&module, &fs::read_to_string(&p).expect("read"), &mut out);
    }
    out
}

/// Every declaration of the C header: functions and typedefs, as (key, text).
pub(crate) fn c_declarations() -> Vec<(String, String)> {
    let text = fs::read_to_string(root().join("capi/include/ricemath_solar.h")).expect("header");
    let mut out = Vec::new();
    for line in text.lines() {
        let first = line.chars().next().unwrap_or(' ');
        if matches!(first, ' ' | '/' | '*' | '#') || line.is_empty() {
            continue;
        }
        let name_of = |s: &str| -> String {
            s.chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect()
        };
        if let Some(rest) = line.strip_prefix("typedef struct ") {
            out.push((format!("capi {}", name_of(rest)), squash(line)));
        } else if let Some(p) = line.find("rm_solar_") {
            if line.contains('(') && !line.starts_with("typedef") {
                out.push((format!("capi {}", name_of(&line[p..])), squash(line)));
            }
        }
    }
    out
}

/// The three input values of the argument `arg` of function `f`.
fn val(f: &str, arg: &str) -> [f64; 3] {
    match (f, arg) {
        ("sandia_module_temperature" | "sandia_cell_temperature", "a") => [-3.47, -3.56, -3.5],
        ("sandia_module_temperature" | "sandia_cell_temperature", "b") => [-0.0594, -0.075, -0.06],
        ("sandia_cell_temperature", "delta_t") => [3.0, 3.0, 2.0],
        ("boland" | "boland_diffuse_fraction", "a") => [8.0, 7.9, 8.1],
        ("boland" | "boland_diffuse_fraction", "b") => [-0.6, -0.58, -0.62],
        ("masking_angle", "slant_height") => [0.5, 0.3, 0.8],
        ("delta_t", "year") => [1990.5, 2020.25, 2045.75],
        (_, "hours_ut") => [6.0, 12.0, 15.0],
        (_, "poa_global") => [400.0, 800.0, 1000.0],
        (_, "temp_air") => [10.0, 25.0, 35.0],
        (_, "wind_speed") => [1.0, 3.0, 6.0],
        (_, "u0") => [25.0, 26.0, 30.0],
        (_, "u1") => [6.0, 7.0, 8.0],
        (_, "u_c") => [29.0, 30.0, 32.0],
        (_, "u_v" | "du_wind") => [0.0, 1.0, 2.0],
        (_, "module_efficiency") => [0.15, 0.18, 0.2],
        (_, "alpha_absorption" | "absorptance" | "transmittance_absorptance") => [0.9, 0.85, 0.95],
        (_, "noct") => [45.0, 47.0, 50.0],
        (_, "u_const") => [25.0, 29.0, 30.0],
        (_, "zenith" | "solar_zenith") => [30.0, 55.0, 75.0],
        (_, "air_mass" | "relative_air_mass") => [1.2, 1.8, 3.0],
        (_, "linke_turbidity") => [2.0, 3.0, 4.0],
        (_, "altitude") => [0.0, 500.0, 1500.0],
        (_, "dni_extra") => [1361.0, 1330.0, 1400.0],
        (_, "ghi") => [300.0, 600.0, 900.0],
        (_, "dhi") => [80.0, 150.0, 250.0],
        (_, "dni") => [200.0, 500.0, 800.0],
        (_, "clearness_index") => [0.2, 0.5, 0.8],
        (_, "clearsky_ghi") => [700.0, 900.0, 1000.0],
        (_, "max_index") => [2.0, 2.0, 2.0],
        (_, "surface_tilt") => [20.0, 35.0, 50.0],
        (_, "surface_azimuth") => [180.0, 150.0, 200.0],
        (_, "solar_azimuth") => [150.0, 180.0, 220.0],
        (_, "pressure") => [101_325.0, 90_000.0, 80_000.0],
        (_, "day_of_year") => [20.0, 100.0, 200.0],
        (_, "solar_constant") => [1361.0, 1361.0, 1366.0],
        (_, "axis_tilt") => [0.0, 10.0, 5.0],
        (_, "axis_azimuth") => [180.0, 170.0, 180.0],
        (_, "max_angle") => [60.0, 50.0, 45.0],
        (_, "gcr") => [0.35, 0.4, 0.3],
        (_, "rotation") => [-30.0, 10.0, 45.0],
        (_, "profile_angle") => [20.0, 40.0, 60.0],
        (_, "slant_height") => [2.0, 2.0, 3.0],
        (_, "masking_angle") => [10.0, 15.0, 20.0],
        (_, "aoi") => [20.0, 45.0, 70.0],
        (_, "b0") => [0.05, 0.05, 0.04],
        (_, "a_r") => [0.16, 0.16, 0.17],
        (_, "n") => [1.526, 1.5, 1.4],
        (_, "extinction") => [4.0, 4.0, 4.0],
        (_, "thickness") => [0.002, 0.002, 0.003],
        (_, "albedo") => [0.25, 0.2, 0.3],
        (_, "longitude") => [-105.0, 10.0, 120.0],
        (_, "equation_of_time") => [-5.0, 3.0, 10.0],
        (_, "latitude") => [40.0, -30.0, 10.0],
        (_, "declination") => [20.0, -10.0, 5.0],
        (_, "hour_angle") => [-40.0, 5.0, 60.0],
        _ => panic!("no points for {f} {arg}"),
    }
}

/// Result bits of a call, as words of the value widened to f64 (exact for f32).
pub(crate) trait Bits {
    /// The words.
    fn words(&self) -> Vec<u64>;
}
/// A float type of the tests: widening to f64 is exact.
pub(crate) trait Wide: Float {
    /// The value as f64.
    fn wide(self) -> f64;
}
impl Wide for f64 {
    fn wide(self) -> f64 {
        self
    }
}
impl Wide for f32 {
    fn wide(self) -> f64 {
        f64::from(self)
    }
}
impl<T: Wide> Bits for Result<T, ricemath_solar::Error> {
    fn words(&self) -> Vec<u64> {
        self.map_or(vec![u64::MAX], |v| vec![v.wide().to_bits()])
    }
}
impl<T: Wide> Bits for Result<Components<T>, ricemath_solar::Error> {
    fn words(&self) -> Vec<u64> {
        self.map_or(vec![u64::MAX], |c| {
            vec![
                c.ghi.wide().to_bits(),
                c.dni.wide().to_bits(),
                c.dhi.wide().to_bits(),
            ]
        })
    }
}
impl<T: Wide> Bits for Result<(T, T), ricemath_solar::Error> {
    fn words(&self) -> Vec<u64> {
        self.map_or(vec![u64::MAX], |(a, b)| {
            vec![a.wide().to_bits(), b.wide().to_bits()]
        })
    }
}

fn line(out: &mut Vec<String>, kind: &str, name: &str, k: usize, args: &[f64], r: &impl Bits) {
    let mut s = format!("val {kind} {name} {k} ");
    for a in args {
        let _ = write!(s, "{:016x} ", a.to_bits());
    }
    s.push('|');
    for w in r.words() {
        let _ = write!(s, " {w:016x}");
    }
    out.push(s);
}

macro_rules! scalar {
    ($out:ident, $kind:expr, $m:ident :: $name:ident ( $($arg:ident),+ )) => {
        for k in 0..3 {
            let args = [$(val(stringify!($name), stringify!($arg))[k]),+];
            let mut it = args.iter();
            let r = ricemath_solar::$m::$name($({
                let _ = stringify!($arg);
                T::from_f64(*it.next().expect("arg"))
            }),+);
            line($out, $kind, stringify!($name), k, &args, &r);
        }
    };
}

fn scalar_cell_temperature<T: Wide>(kind: &str, out: &mut Vec<String>) {
    scalar!(
        out,
        kind,
        cell_temperature::sandia_module_temperature(poa_global, temp_air, wind_speed, a, b)
    );
    scalar!(
        out,
        kind,
        cell_temperature::sandia_cell_temperature(poa_global, temp_air, wind_speed, a, b, delta_t)
    );
    scalar!(
        out,
        kind,
        cell_temperature::faiman_temperature(poa_global, temp_air, wind_speed, u0, u1)
    );
    scalar!(
        out,
        kind,
        cell_temperature::pvsyst_temperature(
            poa_global,
            temp_air,
            wind_speed,
            u_c,
            u_v,
            module_efficiency,
            alpha_absorption
        )
    );
    scalar!(
        out,
        kind,
        cell_temperature::ross_temperature(poa_global, temp_air, noct)
    );
    scalar!(
        out,
        kind,
        cell_temperature::noct_simple_temperature(
            poa_global,
            temp_air,
            noct,
            module_efficiency,
            transmittance_absorptance
        )
    );
    scalar!(
        out,
        kind,
        cell_temperature::generic_linear_temperature(
            poa_global,
            temp_air,
            wind_speed,
            u_const,
            du_wind,
            module_efficiency,
            absorptance
        )
    );
}

fn scalar_decomposition<T: Wide>(kind: &str, out: &mut Vec<String>) {
    scalar!(out, kind, clearsky::haurwitz_ghi(zenith));
    scalar!(
        out,
        kind,
        clearsky::ineichen_perez(zenith, air_mass, linke_turbidity, altitude, dni_extra)
    );
    scalar!(
        out,
        kind,
        decomposition::clearness_index(ghi, zenith, dni_extra)
    );
    scalar!(
        out,
        kind,
        decomposition::erbs_diffuse_fraction(clearness_index)
    );
    scalar!(out, kind, decomposition::erbs(ghi, zenith, dni_extra));
    scalar!(
        out,
        kind,
        decomposition::boland_diffuse_fraction(clearness_index, a, b)
    );
    scalar!(
        out,
        kind,
        decomposition::boland(ghi, zenith, dni_extra, a, b)
    );
    scalar!(
        out,
        kind,
        decomposition::orgill_hollands_diffuse_fraction(clearness_index)
    );
    scalar!(
        out,
        kind,
        decomposition::orgill_hollands(ghi, zenith, dni_extra)
    );
    scalar!(out, kind, decomposition::closure_dni(ghi, dhi, zenith));
    scalar!(out, kind, decomposition::closure_ghi(dni, dhi, zenith));
    scalar!(out, kind, decomposition::closure_dhi(ghi, dni, zenith));
    scalar!(
        out,
        kind,
        decomposition::clearsky_index(ghi, clearsky_ghi, max_index)
    );
}

fn scalar_geometry<T: Wide>(kind: &str, out: &mut Vec<String>) {
    scalar!(out, kind, delta_t::delta_t(year));
    scalar!(
        out,
        kind,
        geometry::cos_angle_of_incidence(
            surface_tilt,
            surface_azimuth,
            solar_zenith,
            solar_azimuth
        )
    );
    scalar!(out, kind, geometry::relative_air_mass(zenith));
    scalar!(
        out,
        kind,
        geometry::absolute_air_mass(relative_air_mass, pressure)
    );
    scalar!(
        out,
        kind,
        geometry::extraterrestrial_irradiance(day_of_year, solar_constant)
    );
    scalar!(
        out,
        kind,
        geometry::tracker_ideal_rotation(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth)
    );
    scalar!(
        out,
        kind,
        geometry::tracker_surface(rotation, axis_tilt, axis_azimuth)
    );
    scalar!(
        out,
        kind,
        geometry::profile_angle(solar_zenith, solar_azimuth, surface_azimuth)
    );
    scalar!(
        out,
        kind,
        geometry::masking_angle(surface_tilt, gcr, slant_height)
    );
    scalar!(
        out,
        kind,
        geometry::row_shaded_fraction(profile_angle, surface_tilt, gcr)
    );
    scalar!(
        out,
        kind,
        geometry::masked_sky_view_factor(surface_tilt, masking_angle)
    );
}

fn scalar_iam_position<T: Wide>(kind: &str, out: &mut Vec<String>) {
    scalar!(out, kind, iam::ashrae_iam(aoi, b0));
    scalar!(out, kind, iam::martin_ruiz_iam(aoi, a_r));
    scalar!(out, kind, iam::physical_iam(aoi, n, extinction, thickness));
    scalar!(out, kind, iam::schlick_iam(aoi));
    scalar!(
        out,
        kind,
        position::hour_angle(hours_ut, longitude, equation_of_time)
    );
    scalar!(
        out,
        kind,
        position::analytic_sun_position(latitude, declination, hour_angle)
    );
    scalar!(
        out,
        kind,
        position::sunset_hour_angle(latitude, declination)
    );
    scalar!(
        out,
        kind,
        position::daily_extraterrestrial_horizontal(latitude, declination, dni_extra)
    );
}

fn scalar_transposition<T: Wide>(kind: &str, out: &mut Vec<String>) {
    scalar!(
        out,
        kind,
        transposition::isotropic_sky_diffuse(surface_tilt, dhi)
    );
    scalar!(
        out,
        kind,
        transposition::ground_diffuse(surface_tilt, ghi, albedo)
    );
    scalar!(
        out,
        kind,
        transposition::beam_component(
            surface_tilt,
            surface_azimuth,
            solar_zenith,
            solar_azimuth,
            dni
        )
    );
    scalar!(
        out,
        kind,
        transposition::hay_davies_sky_diffuse(
            surface_tilt,
            surface_azimuth,
            solar_zenith,
            solar_azimuth,
            dni,
            dhi,
            dni_extra
        )
    );
    scalar!(
        out,
        kind,
        transposition::reindl_sky_diffuse(
            surface_tilt,
            surface_azimuth,
            solar_zenith,
            solar_azimuth,
            dni,
            ghi,
            dhi,
            dni_extra
        )
    );
    scalar!(
        out,
        kind,
        transposition::klucher_sky_diffuse(
            surface_tilt,
            surface_azimuth,
            solar_zenith,
            solar_azimuth,
            ghi,
            dhi
        )
    );
    scalar!(
        out,
        kind,
        transposition::king_sky_diffuse(surface_tilt, solar_zenith, ghi, dhi)
    );
}

fn scalar_flagged<T: Wide>(kind: &str, out: &mut Vec<String>) {
    for k in 0..3 {
        let v = |n: &str| val("t", n)[k];
        let a = [
            v("solar_zenith"),
            v("solar_azimuth"),
            v("axis_tilt"),
            v("axis_azimuth"),
            v("max_angle"),
            v("gcr"),
        ];
        for bt in [false, true] {
            let r = ricemath_solar::geometry::tracker_rotation(
                T::from_f64(a[0]),
                T::from_f64(a[1]),
                T::from_f64(a[2]),
                T::from_f64(a[3]),
                T::from_f64(a[4]),
                T::from_f64(a[5]),
                bt,
            );
            let name = if bt {
                "tracker_rotation_backtrack"
            } else {
                "tracker_rotation"
            };
            line(out, kind, name, k, &a, &r);
        }
        let b: [T; 6] = [1.0, -0.002, 3e-4, -1e-5, 1e-7, 0.0].map(T::from_f64);
        let r = ricemath_solar::iam::sapm_iam(T::from_f64(v("aoi")), &b);
        line(out, kind, "sapm_iam", k, &[v("aoi")], &r);
        let ang = [0.0, 30.0, 60.0, 90.0].map(T::from_f64);
        let vals = [1.0, 0.99, 0.9, 0.0].map(T::from_f64);
        let r = ricemath_solar::iam::table_iam(T::from_f64(v("aoi")), &ang, &vals);
        line(out, kind, "table_iam", k, &[v("aoi")], &r);
    }
}

fn all_scalar<T: Wide>(kind: &str, out: &mut Vec<String>) {
    scalar_cell_temperature::<T>(kind, out);
    scalar_decomposition::<T>(kind, out);
    scalar_geometry::<T>(kind, out);
    scalar_iam_position::<T>(kind, out);
    scalar_transposition::<T>(kind, out);
    scalar_flagged::<T>(kind, out);
}

/// The f64-only functions (the Debug text of the result round-trips every bit).
fn f64_only(out: &mut Vec<String>) {
    let site = Site {
        latitude: 39.742,
        longitude: -105.18,
        elevation: 1830.14,
        pressure: 820.0,
        temperature: 11.0,
        atmospheric_refraction: 0.5667,
    };
    for (k, (jd, dt)) in [
        (2_452_930.312_847_f64, 67.0_f64),
        (2_460_000.5, 69.2),
        (2_470_123.75, 72.0),
    ]
    .into_iter()
    .enumerate()
    {
        let (j, d) = (jd.to_bits(), dt.to_bits());
        let g = ricemath_solar::spa_geocentric(jd, dt);
        out.push(format!(
            "val f64 spa_geocentric {k} {j:016x} {d:016x} | {g:?}"
        ));
        if let Ok(g) = g {
            let t = ricemath_solar::spa_topocentric(&g, &site);
            out.push(format!(
                "val f64 spa_topocentric {k} {j:016x} {d:016x} | {t:?}"
            ));
        }
        let p = ricemath_solar::solar_position(jd, dt, &site);
        out.push(format!(
            "val f64 solar_position {k} {j:016x} {d:016x} | {p:?}"
        ));
        let s = ricemath_solar::position::sun_rise_transit_set(f64::floor(jd) + 0.5, dt, &site);
        out.push(format!(
            "val f64 sun_rise_transit_set {k} {j:016x} {d:016x} | {s:?}"
        ));
    }
    for (k, (y, m, d)) in [(2000, 1, 1.5), (2024, 6, 21.25), (1999, 12, 31.0)]
        .into_iter()
        .enumerate()
    {
        let r = ricemath_solar::julian_day(y, m, d);
        out.push(format!(
            "val f64 julian_day {k} {y} {m} {:016x} | {r:?}",
            f64::to_bits(d)
        ));
    }
    for (k, s) in [0.0, 1.7e9, 9.5e8].into_iter().enumerate() {
        let r = ricemath_solar::unix_to_julian_day(s);
        out.push(format!(
            "val f64 unix_to_julian_day {k} {:016x} | {r:?}",
            f64::to_bits(s)
        ));
    }
}

/// All the pinned lines of the data file, in a fixed order.
pub(crate) fn current_lines() -> Vec<String> {
    let mut v = Vec::new();
    for (k, t) in rust_signatures() {
        v.push(format!("{k} | {t}"));
    }
    for (k, t) in c_declarations() {
        v.push(format!("{k} | {t}"));
    }
    all_scalar::<f64>("f64", &mut v);
    all_scalar::<f32>("f32", &mut v);
    f64_only(&mut v);
    v
}
