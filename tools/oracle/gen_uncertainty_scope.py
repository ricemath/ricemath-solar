"""Writes docs/uncertainty-scope.md.

The function list and the input limits are read from src/ (the pub fn signatures and the
check_range calls of each body). The seams are listed in SEAMS below, read from src/ by hand
with the line of the branch. Where a seam has two closed forms, the step and the slopes on both
sides are calculated here with mpmath at 50 digits.

Run from the repository root:  python3 -I tools/oracle/gen_uncertainty_scope.py
"""

import re
from collections.abc import Callable
from pathlib import Path

from mpmath import diff, mp, mpf

mp.dps = 50

STD_DEV_FRACTION = mpf(
    "0.05"
)  # typical std_dev of a diffuse fraction (assumption, stated in the doc)
CORNER_LIMIT = mpf("0.01") * STD_DEV_FRACTION

# Seams whose step was calculated by hand from the formulas (the step of an angle wrap is the
# wrap itself; the others are continuous). Each entry: function, seam, source line, step, verdict.
CLOSED = [
    ("hour_angle", "angle wraps at -180 and 180", "src/position.rs:247", "step 360", "jump"),
    (
        "analytic_sun_position",
        "cosine clamped to [-1, 1]",
        "src/position.rs:294",
        "step 0, slope infinite at the edge",
        "corner",
    ),
    (
        "analytic_sun_position",
        "azimuth wraps at north (sin h = 0, south < 0)",
        "src/position.rs:297",
        "step 360",
        "jump",
    ),
    (
        "sunset_hour_angle",
        "polar day and night branches",
        "src/position.rs:330-332",
        "step 0 (acos(-1) = 180, acos(1) = 0), slope infinite at the edge",
        "corner",
    ),
    (
        "daily_extraterrestrial_horizontal",
        "polar day and night branches",
        "src/position.rs:376",
        "step 0",
        "corner",
    ),
    (
        "daily_extraterrestrial_horizontal",
        "integral clamped at 0",
        "src/position.rs:376",
        "step 0",
        "corner",
    ),
    (
        "sun_rise_transit_set",
        "|argument| >= 1: no sunrise or sunset (error edge)",
        "src/position.rs:179",
        "step 0, slope infinite at the edge",
        "corner",
    ),
    (
        "sun_rise_transit_set",
        "event moves to the next or previous day",
        "src/position.rs:186",
        "step 1 day",
        "jump",
    ),
    (
        "solar_position",
        "topocentric hour angle and azimuth wrap",
        "src/spa_topocentric.rs:limit",
        "step 360",
        "jump",
    ),
    (
        "solar_position",
        "refraction switches on at -(0.26667 + refraction)",
        "src/spa_topocentric.rs:de",
        "step of the refraction at the horizon, about 0.5 degree",
        "jump",
    ),
    (
        "spa_topocentric",
        "topocentric hour angle wraps by 360 degrees",
        "src/spa_topocentric/uncertain_forms.rs:topocentric_dual",
        "step 360",
        "jump",
    ),
    (
        "spa_topocentric",
        "refraction switches on at -(0.26667 + refraction)",
        "src/spa_topocentric/uncertain_forms.rs:topocentric_dual",
        "step of the refraction at the horizon, about 0.5 degree",
        "jump",
    ),
    (
        "spa_topocentric",
        "azimuth wraps by 360 degrees",
        "src/spa_topocentric/uncertain_forms.rs:topocentric_dual",
        "step 360",
        "jump",
    ),
    (
        "spa_geocentric",
        "longitude, right ascension and sidereal time wrap",
        "src/spa_geocentric.rs:limit",
        "step 360",
        "jump",
    ),
    (
        "spa_geocentric",
        "equation of time changes by 1440 minutes beyond +-20",
        "src/spa_geocentric.rs:equation_of_time",
        "step 1440",
        "jump",
    ),
]


def horner(cs: list[str], x: mpf) -> mpf:
    """Evaluate the polynomial with the coefficients cs at x."""
    t = mpf(0)
    for c in cs:
        t = t * x + mpf(c)
    return t


def two_forms(left: Callable, right: Callable, at: str) -> tuple:
    """Step and slopes of two forms at the seam `at`."""
    at = mpf(at)
    step = right(at) - left(at)
    return step, diff(left, at), diff(right, at)


ERBS_POLY = ["12.336", "-16.638", "4.388", "-0.1604", "0.9511"]
# (function, seam text, source line, left form, right form, seam value)
COMPUTED = [
    (
        "erbs_diffuse_fraction",
        "kt = 0.22: 1 - 0.09 kt to the quartic",
        "src/decomposition.rs:137",
        lambda k: 1 - mpf("0.09") * k,
        lambda k: horner(ERBS_POLY, k),
        "0.22",
    ),
    (
        "erbs_diffuse_fraction",
        "kt = 0.8: the quartic to the constant 0.165",
        "src/decomposition.rs:139",
        lambda k: horner(ERBS_POLY, k),
        lambda _k: mpf("0.165"),
        "0.8",
    ),
    (
        "orgill_hollands_diffuse_fraction",
        "kt = 0.35: 1 - 0.249 kt to 1.557 - 1.84 kt",
        "src/decomposition.rs:347",
        lambda k: 1 - mpf("0.249") * k,
        lambda k: mpf("1.557") - mpf("1.84") * k,
        "0.35",
    ),
    (
        "orgill_hollands_diffuse_fraction",
        "kt = 0.75: 1.557 - 1.84 kt to the constant 0.177",
        "src/decomposition.rs:349",
        lambda k: mpf("1.557") - mpf("1.84") * k,
        lambda _k: mpf("0.177"),
        "0.75",
    ),
]
# Seams read from src/ whose step is not yet calculated: (function, seam text, source line).
OPEN = [
    ("haurwitz_ghi", "zenith >= 90: the formula to 0", "src/clearsky.rs:97"),
    (
        "ineichen_perez",
        "zenith >= 90: the formula to 0; dni2 <= dni1 branch",
        "src/clearsky.rs:171, 190",
    ),
    ("clearness_index", "cos(zenith) floor 0.065; kt capped at 1", "src/decomposition.rs:89-90"),
    ("erbs", "zenith >= 87: the split to the fraction-only branch", "src/decomposition.rs:206"),
    ("closure_dni", "zenith >= 90 branch", "src/decomposition.rs:434"),
    ("closure_ghi", "cos(zenith) clamped at 0", "src/decomposition.rs:473"),
    (
        "closure_dhi",
        "cos(zenith) clamped at 0; negative dhi branch",
        "src/decomposition.rs:507-508",
    ),
    ("clearsky_index", "ratio capped at max_index", "src/decomposition.rs:551"),
    (
        "delta_t",
        (
            "polynomial pieces at the year edges (-500, 500, 1600, 1700, 1800, 1860, 1900, "
            "1920, 1941, 1961, 1986, 2005, 2050, 2150)"
        ),
        "src/delta_t.rs:85-184",
    ),
    ("cos_angle_of_incidence", "result clamped to [-1, 1]", "src/geometry.rs:72"),
    ("relative_air_mass", "zenith > 90 is an error (the domain edge)", "src/geometry.rs:121"),
    (
        "tracker_rotation",
        "zenith >= 90; backtrack when ratio < 1; clamp at max_angle",
        "src/geometry.rs:391-406",
    ),
    ("tracker_surface", "azimuth wrap at 0 and 360", "src/geometry.rs:470-474"),
    ("profile_angle", "zenith > 90 is an error; cos(z) clamped at 0", "src/geometry.rs:516-523"),
    (
        "row_shaded_fraction",
        "sum >= 180 or 0 branch; result clamped to [0, 1]",
        "src/geometry.rs:600-608",
    ),
    ("ashrae_iam", "aoi >= 90 branch; result clamped at 0", "src/iam.rs:96-101"),
    ("martin_ruiz_iam", "aoi >= 90 branch", "src/iam.rs:150"),
    ("physical_iam", "aoi >= 90 branch", "src/iam.rs:207"),
    ("schlick_iam", "aoi >= 90 branch", "src/iam.rs:270"),
    ("beam_component", "cos(aoi) clamped at 0", "src/transposition.rs:187"),
    (
        "hay_davies_sky_diffuse",
        "cos(zenith) floor 0.01745; cos(aoi) clamped at 0",
        "src/transposition.rs:263-264",
    ),
    (
        "reindl_sky_diffuse",
        "cos(zenith) floor 0.01745; result clamped at 0",
        "src/transposition.rs:315-323",
    ),
    ("klucher_sky_diffuse", "result clamped at 0", "src/transposition.rs:372"),
    (
        "perez_components",
        "dhi == 0 branch; e bin bounds (jump); cos(aoi) clamped at 0; cos(zenith) floor cos 85 deg",
        "src/transposition.rs:533-552",
    ),
    (
        "perez_sky_diffuse",
        "e bin bounds (jump); sum clamped at 0; dhi == 0 branch",
        "src/transposition.rs:599-620",
    ),
    ("king_sky_diffuse", "result clamped at 0", "src/transposition.rs:437"),
]
NO_SEAM_NOTE = "none read in src/ (one closed form on the whole domain)"

# Reasons for the functions that are not in scope.
IMPLICIT_ROOT = (
    "implicit root found by iteration; the first-order rule needs implicit-function "
    "derivatives, left to a later task (docs/expansion/single-diode-pv-model.md)"
)
BULK_LOOP = (
    "table lookup and a loop over rows; it adds no model, and each row uses the plain function"
)
BULK_STATS = (
    "the statistics describe the results of the formula, not the uncertainty of the inputs"
)
OUT = {
    "julian_day_u": "Rust measured adapter; C ABI is a separate binding task",
    "sapm_iam_u": "Rust measured adapter; C ABI is a separate binding task",
    "desoto_parameters_u": "Rust measured adapter; C ABI is a separate binding task",
    "max_power_point_u": "Rust measured adapter; C ABI is a separate binding task",
    "panel_energy_day_u": "Rust measured adapter; C ABI is a separate binding task",

    "desoto_parameters": IMPLICIT_ROOT,
    "current_at_voltage": IMPLICIT_ROOT,
    "voltage_at_current": IMPLICIT_ROOT,
    "open_circuit_voltage": IMPLICIT_ROOT,
    "short_circuit_current": IMPLICIT_ROOT,
    "max_power_point": IMPLICIT_ROOT,
    "julian_day": "integer arguments (year, month): exact calendar function",
    "sapm_iam": "takes an array of coefficients",
    "table_iam": "takes slices (table of angles and values)",
    "faiman_temperature_batch": "batch function (slices)",
    "pvsyst_temperature_batch": "batch function (slices)",
    "ross_temperature_batch": "batch function (slices)",
    "disc_kn": "empirical fit with a step at kt = 0.60 and no stated input uncertainty",
    "disc": "empirical fit with a step at kt = 0.60 and no stated input uncertainty",
    "batch_kernel": "helper: returns a name, no number",
    "call_batch": BULK_LOOP,
    "call_batch_f32": BULK_LOOP,
    "function_by_id": BULK_LOOP,
    "function_by_name": BULK_LOOP,
    "call_batch_stats": BULK_STATS,
    "call_batch_stats_f32": BULK_STATS,
    "panel_energy_day": (
        "the result is a record; each part has its own form for uncertain numbers"
    ),
}


def functions() -> list[tuple]:
    """Return (module, name, params text, return text, body) of each pub fn of src/."""
    found = []
    for path in sorted(Path("src").glob("*.rs")):
        mod = path.stem
        if mod in ("lib", "float", "error", "types"):
            continue
        text = path.read_text()
        for m in re.finditer(
            r"^pub fn (\w+)(<[^>]*>)?\((.*?)\)\s*(?:->\s*([^{]*?))?\s*\{",
            text,
            re.MULTILINE | re.DOTALL,
        ):
            end = text.find("\n}\n", m.end())
            found.append(
                (
                    mod,
                    m.group(1),
                    " ".join(m.group(3).split()),
                    (m.group(4) or "").strip(),
                    text[m.end() : end],
                )
            )
    return found


def limits(body: str) -> str:
    """Return the input limits found in the checks of a function body."""
    out = []
    for m in re.finditer(r'check_range\(\s*"(\w+)",\s*\w+,\s*([^,]+?),\s*([^)]+?)\s*\)', body):
        lo, hi = (" ".join(x.split()) for x in (m.group(2), m.group(3)))
        out.append(f"{m.group(1)} in [{lo}, {hi}]")
    out.extend(f"{m.group(1)} finite" for m in re.finditer(r'check_finite\(\s*"(\w+)"', body))
    return "; ".join(out) if out else "see the function doc"


def closed_rows(mod: str, name: str, lim: str, items: list[tuple[str, str, str, str]]) -> list[str]:
    """Return the rows of the seams whose step was calculated by hand."""
    return [
        f"| `{mod}::{name}` | in scope | {lim} | {text} (`{line}`); {step} | {verdict} |"
        for text, line, step, verdict in items
    ]


def main() -> None:
    """Write the page."""
    fns = functions()
    seams = {}
    for f, text, line in OPEN:
        seams.setdefault(f, []).append((text, line, None))
    for f, text, line, left, right, at in COMPUTED:
        step, sl, sr = two_forms(left, right, at)
        verdict = "corner" if abs(step) <= CORNER_LIMIT else "jump"
        seams.setdefault(f, []).append((text, line, (step, sl, sr, verdict)))
    closed_by: dict[str, list[tuple[str, str, str, str]]] = {}
    for f, text, line, step, verdict in CLOSED:
        closed_by.setdefault(f, []).append((text, line, step, verdict))
    rows = []
    for mod, name, params, _ret, body in fns:
        if name in OUT or "&[" in params or "[T;" in params.replace(" ", "") or mod == "batch":
            reason = OUT.get(name, "takes arrays or slices, or is a batch function")
            rows.append(f"| `{mod}::{name}` | not in scope | {reason} | | |")
            continue
        if name in closed_by:
            rows.extend(closed_rows(mod, name, limits(body), closed_by[name]))
            continue
        s = seams.get(name)
        if not s:
            rows.append(f"| `{mod}::{name}` | in scope | {limits(body)} | {NO_SEAM_NOTE} | none |")
            continue
        for text, line, calc in s:
            if calc is None:
                rows.append(
                    f"| `{mod}::{name}` | in scope | {limits(body)} | {text} (`{line}`) "
                    "| open: step not yet calculated |"
                )
            else:
                step, sl, sr, verdict = calc
                rows.append(
                    f"| `{mod}::{name}` | in scope | {limits(body)} | {text} (`{line}`); "
                    f"step {mp.nstr(step, 8)}, "
                    f"slope left {mp.nstr(sl, 8)}, slope right {mp.nstr(sr, 8)} | {verdict} |"
                )
    doc = [
        "# Uncertain numbers: which functions, which limits, which seams",
        "",
        "This page is made by `tools/oracle/gen_uncertainty_scope.py`. Do not edit it by hand.",
        "",
        "A function is **in scope** when it takes real numbers (f64 or f32) and returns a number",
        "or a small record of numbers. It is **not in scope** when it is an exact or integer",
        "function, takes arrays or callbacks, is a batch or SIMD function, or is a helper.",
        "",
        "A **seam** is a place where the formula, a table row, a clamp or a regime changes.",
        "At a seam the step is the jump of the value; the slopes are the derivatives on both",
        "sides. They are calculated with mpmath at 50 digits. The result is **corner** when the",
        "step is at most 1 % of the std_dev that the caller can expect, and **jump** otherwise.",
        f"For a diffuse fraction a typical std_dev is {STD_DEV_FRACTION},",
        f"so the limit is {mp.nstr(CORNER_LIMIT, 3)}.",
        "",
        "Status: the limits come from `src/` for every function. The step and the slopes are",
        "calculated for the two diffuse-fraction models; the other seams are listed with their",
        "source line and marked",
        "`open: step not yet calculated`. A follow-up row calculates them.",
        "",
        "Java status: `Solar` has a `Measured` overload with the same name for every in-scope",
        "function that has a `Propagate` method in `Uncertain`. Plain calls do not change.",
        "`java/src/test/java/com/ricemath/solar/ReferenceTest.java` replays",
        "`tests/data/uncertain_reference.tsv` against the overloads.",
        "",
        "C# status: `Solar` has an overload with the same name, with `Measured` arguments,",
        "for the same functions as Java. The class `Uncertain` has the `Propagate` methods.",
        "Plain calls do not change. `csharp/tests/Program.cs` replays",
        "`tests/data/uncertain_reference.tsv` against the overloads.",
        "",
        "Excel status: both add-ins have a `_U` function beside each in-scope function that has a",
        "`_propagate` export and takes plain numbers. `solar_position`, `sun_rise_transit_set` and",
        "`spa_topocentric` take ranges and have no `_U` form yet.",
        "",
        "| function | scope | input limits or reason | seams | result |",
        "|---|---|---|---|---|",
        *rows,
        "",
    ]
    Path("docs/uncertainty-scope.md").write_text("\n".join(doc))


main()
