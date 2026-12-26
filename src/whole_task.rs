//! Whole-task calls: one call gives the complete answer for a whole task, in one record.
//!
//! [`panel_energy_day`] gives the clear-sky energy that a tilted panel receives in one day.
//! It calls the public functions of the crate and has no formula of its own.
//!
//! # References
//!
//! Method: `docs/methods/whole_task.md#panel_energy_day`. The sources are those of the
//! functions that it calls (see their `# References` parts). The spec is
//! `spec/whole_task.yaml`.

use crate::error::{Error as CrateError, check_positive, check_range};
use crate::geometry::{absolute_air_mass, extraterrestrial_irradiance, relative_air_mass};
use crate::transposition::{beam_component, ground_diffuse, hay_davies_sky_diffuse};
use crate::{Error, Site};

/// A flat or tilted panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panel {
    /// Tilt from the horizontal in degrees, in `[0, 180]` (0 is flat).
    pub tilt: f64,
    /// Azimuth of the panel face in degrees, in `[0, 360]` (180 is south).
    pub azimuth: f64,
    /// Area in m^2, finite and greater than 0.
    pub area_m2: f64,
    /// Efficiency as a fraction, greater than 0 and at most 1.
    pub efficiency: f64,
}

impl Panel {
    /// Makes a panel. The values are checked by [`panel_energy_day`].
    #[must_use]
    pub const fn new(tilt: f64, azimuth: f64, area_m2: f64, efficiency: f64) -> Self {
        Self {
            tilt,
            azimuth,
            area_m2,
            efficiency,
        }
    }
}

/// The clear sky of a day. The caller gives every value; the crate has no default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClearSky {
    /// Linke turbidity (no unit), at least 1.
    pub linke_turbidity: f64,
    /// Ground albedo as a fraction, in `[0, 1]`.
    pub albedo: f64,
    /// Solar constant in W/m^2, finite and greater than 0.
    pub solar_constant: f64,
    /// `delta_t` (TT minus UT1) in seconds, as for [`crate::solar_position`].
    pub delta_t: f64,
}

impl ClearSky {
    /// Makes a clear sky. The values are checked by [`panel_energy_day`].
    #[must_use]
    pub const fn new(linke_turbidity: f64, albedo: f64, solar_constant: f64, delta_t: f64) -> Self {
        Self {
            linke_turbidity,
            albedo,
            solar_constant,
            delta_t,
        }
    }
}

/// The energy of a panel in one day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelEnergyDay {
    /// Direct energy on the plane, Wh/m^2.
    pub beam: f64,
    /// Sky diffuse energy on the plane, Wh/m^2.
    pub sky_diffuse: f64,
    /// Ground-reflected energy on the plane, Wh/m^2.
    pub ground_reflected: f64,
    /// Total energy on the plane (beam + sky diffuse + ground reflected), Wh/m^2.
    pub plane_energy: f64,
    /// Global horizontal energy (GHI), Wh/m^2.
    pub horizontal_energy: f64,
    /// The largest irradiance on the plane of a step, W/m^2.
    pub peak_irradiance: f64,
    /// Local hour (0 to 24) of the middle of the step of the peak; `None` when no step has sun.
    pub peak_hour: Option<f64>,
    /// Hours of the steps with the sun up.
    pub sun_hours: f64,
    /// `plane_energy * area_m2 * efficiency / 1000`, kWh.
    pub output_kwh: f64,
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    CrateError::InvalidInput { name, reason }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Clear-sky energy of a panel in one day, in one call.
///
/// Inputs: `year`, `month` (1 to 12) and `day` of a real calendar date (year in
/// `[-2000, 6000]`); `utc_offset_hours` (hours, local minus UTC) in `[-14, 14]`; `site` (see
/// [`Site`]); `panel` (tilt and azimuth in degrees, `area_m2` in m^2, `efficiency` as a
/// fraction); `sky` (`linke_turbidity` at least 1, `albedo` in `[0, 1]`, `solar_constant` in
/// W/m^2, `delta_t` in seconds); `steps` in `[24, 86400]` (1440 is one minute). The day is the
/// local day: its start is `julian_day(year, month, day) - utc_offset_hours / 24` (UTC).
///
/// Method: for each step, at its middle, [`crate::solar_position`]; a step with a zenith of 90
/// degrees or more is skipped. Then [`crate::relative_air_mass`] and
/// [`crate::absolute_air_mass`] (pressure `100 * site.pressure` Pa), [`crate::ineichen_perez`],
/// [`crate::beam_component`] (0 when negative), [`crate::hay_davies_sky_diffuse`] with
/// [`crate::extraterrestrial_irradiance`] of the day of the year, and [`crate::ground_diffuse`].
/// Each sum of irradiances (W/m^2) is multiplied by `24 / steps` hours to give Wh/m^2.
///
/// Clear sky only (no clouds); no temperature, wiring or inverter loss. A real day gives less.
/// A polar night gives energies of 0 and `peak_hour` `None`: this is not an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the argument (`year`, `month`, `day`, `utc_offset_hours`,
/// `steps`, `tilt`, `azimuth`, `area_m2`, `efficiency`, `linke_turbidity`, `albedo`,
/// `solar_constant`, and the fields of `site` and `delta_t` as in [`crate::solar_position`]).
///
/// # f32 rule
///
/// `f64` only.
///
/// # Uncertainty
///
/// There is no `_u` form: the result is a sum over a day of terms with the same inputs. To see
/// the effect of the least known input, `linke_turbidity`, call two times, with the value plus
/// and minus its standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_solar::Site;
/// use ricemath_solar::whole_task::{ClearSky, Panel, panel_energy_day};
/// # fn main() -> Result<(), ricemath_solar::Error> {
/// let site = Site {
///     latitude: 48.0,
///     longitude: 11.0,
///     elevation: 500.0,
///     pressure: 954.6,
///     temperature: 12.0,
///     atmospheric_refraction: 0.5667,
/// };
/// let panel = Panel::new(30.0, 180.0, 10.0, 0.2);
/// let sky = ClearSky::new(3.0, 0.2, 1361.0, 69.2);
/// let day = panel_energy_day(2026, 6, 21, 1.0, &site, &panel, &sky, 1440)?;
/// // about 8262 Wh/m^2 on the plane and 16.5 kWh from the panel
/// assert!((day.plane_energy - 8262.164).abs() < 0.01);
/// assert!((day.output_kwh - 16.52433).abs() < 1e-3);
/// # Ok(())
/// # }
/// ```
///
/// # See also
///
/// - [`crate::solar_position`], [`crate::ineichen_perez`], [`crate::beam_component`],
///   [`crate::hay_davies_sky_diffuse`], [`crate::ground_diffuse`]: the parts of one step.
#[expect(
    clippy::too_many_arguments,
    reason = "the signature of the whole-task call is fixed by its row"
)]
pub fn panel_energy_day(
    year: i32,
    month: u32,
    day: u32,
    utc_offset_hours: f64,
    site: &Site,
    panel: &Panel,
    sky: &ClearSky,
    steps: u32,
) -> Result<PanelEnergyDay, Error> {
    check_range("utc_offset_hours", utc_offset_hours, -14.0, 14.0)?;
    if !(24..=86_400).contains(&steps) {
        return Err(invalid("steps", "must be in [24, 86400]"));
    }
    check_range("tilt", panel.tilt, 0.0, 180.0)?;
    check_range("azimuth", panel.azimuth, 0.0, 360.0)?;
    check_positive("area_m2", panel.area_m2)?;
    check_positive("efficiency", panel.efficiency)?;
    if panel.efficiency > 1.0 {
        return Err(invalid("efficiency", "must be at most 1"));
    }
    check_range("linke_turbidity", sky.linke_turbidity, 1.0, f64::MAX)?;
    check_range("albedo", sky.albedo, 0.0, 1.0)?;
    check_positive("solar_constant", sky.solar_constant)?;
    if !(-2000..=6000).contains(&year) {
        return Err(invalid("year", "must be in [-2000, 6000]"));
    }
    if !(1..=12).contains(&month) {
        return Err(invalid("month", "must be in [1, 12]"));
    }
    if day < 1 || day > days_in_month(year, month) {
        return Err(invalid("day", "must be a day of the month"));
    }
    let jd0 = crate::time::julian_day(year, month, f64::from(day))?;
    let day_of_year = jd0 - crate::time::julian_day(year, 1, 1.0)? + 1.0;
    let start = jd0 - utc_offset_hours / 24.0;
    let e0 = extraterrestrial_irradiance(day_of_year, sky.solar_constant)?;
    let n = f64::from(steps);
    let (mut beam, mut diffuse, mut ground, mut ghi) = (0.0, 0.0, 0.0, 0.0);
    let (mut peak, mut peak_hour, mut up) = (0.0_f64, None, 0.0_f64);
    for k in 0..steps {
        let fraction = (f64::from(k) + 0.5) / n;
        let pos = crate::solar_position(start + fraction, sky.delta_t, site)?;
        if pos.zenith >= 90.0 {
            continue;
        }
        let am = absolute_air_mass(relative_air_mass(pos.zenith)?, 100.0 * site.pressure)?;
        let c = crate::ineichen_perez(pos.zenith, am, sky.linke_turbidity, site.elevation, e0)?;
        let b = beam_component(panel.tilt, panel.azimuth, pos.zenith, pos.azimuth, c.dni)?;
        let d = hay_davies_sky_diffuse(
            panel.tilt,
            panel.azimuth,
            pos.zenith,
            pos.azimuth,
            c.dni,
            c.dhi,
            e0,
        )?;
        let g = ground_diffuse(panel.tilt, c.ghi, sky.albedo)?;
        beam += b;
        diffuse += d;
        ground += g;
        ghi += c.ghi;
        up += 1.0;
        let total = b + d + g;
        if total > peak {
            peak = total;
            peak_hour = Some(24.0 * fraction);
        }
    }
    let hours = 24.0 / n;
    let plane_energy = (beam + diffuse + ground) * hours;
    Ok(PanelEnergyDay {
        beam: beam * hours,
        sky_diffuse: diffuse * hours,
        ground_reflected: ground * hours,
        plane_energy,
        horizontal_energy: ghi * hours,
        peak_irradiance: peak,
        peak_hour,
        sun_hours: up * hours,
        output_kwh: plane_energy * panel.area_m2 * panel.efficiency / 1000.0,
    })
}
