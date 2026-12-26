# Methods: whole-task calls

These are helpers of this library. No publication gives them; each part is a plain function with its own sources.

## panel_energy_day

**What it calculates.** The clear-sky energy of a panel in one local day: direct, sky diffuse and ground-reflected energy on the plane, the horizontal energy, the peak, the hours of sun and the output in kWh.

**Equation.** With `n` steps and `dt = 24 / n` hours, for each step `k` whose middle is at `t = start + (k + 0.5) / n` and whose zenith is below 90 degrees: the energy of a part is `dt` times the sum over the steps of its irradiance in W/m2. `output_kwh = plane_energy * area_m2 * efficiency / 1000`.

**Steps the code does.** Day start `julian_day(year, month, day) - utc_offset_hours / 24`. For each step: `solar_position`; skip when the zenith is 90 degrees or more; absolute air mass from the relative air mass and `100 * pressure` Pa; `ineichen_perez` with the extraterrestrial irradiance of the day of the year; `beam_component`, `hay_davies_sky_diffuse` and `ground_diffuse` on the plane. Sum and multiply by `dt`.

**Valid range and errors.** `steps` in `[24, 86400]`; `utc_offset_hours` in `[-14, 14]`; a real calendar date; tilt in `[0, 180]`; azimuth in `[0, 360]`; area above 0; efficiency above 0 and at most 1; the other ranges are those of the called functions. An error names the argument.

**Source.** A definition of a sum of the plain functions. Locator: missing; no source was read.
