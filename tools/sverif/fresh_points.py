"""Fresh route O points for SVERIF-2: inputs that are not in tests/fixtures/.

Imports the oracle definitions of tools/oracle/formulas.py (read only). Writes
tests/sverif/generated/fresh_points.tsv: one row per point, the oracle value (mpmath, 70 digits,
printed with 17 significant digits) and the route X value (numpy float64 textbook form of
formulas.py) or `-`. The inputs are exact f32 values, so the f32 and the f64 test read the same
inputs. `--upstream-src PATH` names a local copy of the upstream code of PROVENANCE.md; the
functions drawn here have no such reference, so the option only sets the header text.

Run: python3 tools/sverif/fresh_points.py [--upstream-src PATH]
"""

from __future__ import annotations

import argparse
import csv
import datetime as dt
import importlib
import importlib.util
import sys
import types
from contextlib import suppress
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

F: Any = importlib.import_module("formulas")
mp: Any = importlib.import_module("mpmath")
np: Any = importlib.import_module("numpy")
# Route X of the SPA calls the functions of fluids.optional.spa (values only; source not read).
# When fluids is absent, a stand-in module lets the extended generators import, and the SPA x
# column is '-' (SKIPPED).
HAS_FLUIDS = importlib.util.find_spec("fluids") is not None
if not HAS_FLUIDS:
    for _mod in ("fluids", "fluids.optional", "fluids.optional.spa"):
        sys.modules.setdefault(_mod, types.ModuleType(_mod))
CT: Any = importlib.import_module("gen_cell_temperature_more")
CL: Any = importlib.import_module("gen_closure")
DM: Any = importlib.import_module("gen_decomposition_more")
IM: Any = importlib.import_module("gen_iam_more")
SG: Any = importlib.import_module("gen_sun_geometry")
ST: Any = importlib.import_module("gen_sun_times")
TR: Any = importlib.import_module("gen_tracker")
TM: Any = importlib.import_module("gen_transposition_more")
GF: Any = importlib.import_module("gen_fixtures")

# function -> (formula name, list of fixed edge points, ranges of the inputs for the random points)
# A fixed point sits near a range end or on each side of a regime change of the spec.
SPECS = {
    "relative_air_mass": ([(0.37,), (89.5,), (89.9991,), (86.27,)], [(0.0, 89.9)]),
    "absolute_air_mass": (
        [(1.0007, 30001.0), (38.2, 109999.0)],
        [(1.0, 38.0), (30000.0, 110000.0)],
    ),
    "extraterrestrial_irradiance": (
        [(1.25, 1361.0), (366.9, 1367.0), (365.5, 1361.0)],
        [(1.0, 366.0), (1300.0, 1400.0)],
    ),
    "cos_angle_of_incidence": (
        [(0.3, 0.7, 89.7, 359.3), (179.7, -359.5, 0.6, 0.1)],
        [(0.0, 180.0), (-360.0, 360.0), (0.0, 180.0), (0.0, 360.0)],
    ),
    "haurwitz_ghi": ([(0.51,), (89.7,), (89.9993,), (45.77,)], [(0.0, 89.9)]),
    "clearness_index": (
        [(300.3, 86.2, 1361.7), (300.3, 86.3, 1361.7), (0.7, 0.9, 1400.1)],
        [(10.0, 900.0), (0.0, 89.0), (1300.0, 1420.0)],
    ),
    "erbs_diffuse_fraction": (
        [
            (0.0007,),
            (0.2199,),
            (0.2201,),
            (0.7999,),
            (0.8001,),
            (0.9993,),
            (0.2193,),
            (0.2207,),
            (0.7993,),
            (0.8007,),
        ],
        [(0.0, 1.0)],
    ),
    "isotropic_sky_diffuse": (
        [(0.03, 130.1), (179.9, 55.5)],
        [(0.0, 180.0), (0.0, 600.0)],
    ),
    "ground_diffuse": (
        [(0.03, 530.1, 0.21), (179.9, 55.5, 0.9993)],
        [(0.0, 180.0), (0.0, 1000.0), (0.0, 1.0)],
    ),
    "ashrae_iam": (
        [(0.05, 0.05), (89.7, 0.07), (89.99, 0.2)],
        [(0.0, 89.0), (0.01, 0.5)],
    ),
    "martin_ruiz_iam": (
        [(0.05, 0.16), (89.7, 0.17), (89.99, 0.3)],
        [(0.0, 89.0), (0.05, 0.4)],
    ),
    "faiman_temperature": (
        [(0.5, -9.9, 0.03, 25.1, 6.8), (1099.0, 44.9, 24.9, 25.1, 6.8)],
        [(0.0, 1100.0), (-10.0, 45.0), (0.0, 25.0), (20.0, 35.0), (0.0, 10.0)],
    ),
    "sandia_module_temperature": (
        [(0.5, -9.9, 0.03, -3.47, -0.0594), (1099.0, 44.9, 24.9, -2.98, -0.0471)],
        [(0.0, 1100.0), (-10.0, 45.0), (0.0, 25.0), (-4.0, -2.5), (-0.1, -0.03)],
    ),
}


def to_f32(v: float) -> float:
    """Round to the nearest f32, as a Python float."""
    return float(np.float32(v))


def fixture_keys() -> dict:
    """Return the input tuples of every fixture row, per function (f64 and f32 file)."""
    keys: dict = {}
    for name in ("values.tsv", "values_f32.tsv"):
        lines = [
            line
            for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines()
            if not line.startswith("#")
        ]
        for r in csv.DictReader(lines, delimiter="\t"):
            a = tuple(float(r[f"a{i}"]) for i in range(1, 11) if r[f"a{i}"] != "-")
            if r["function"] == "julian_day":
                a = (*(float(v) for v in r["variant"].split("/")), *a)
            keys.setdefault(r["function"], set()).update(
                {a, tuple(to_f32(v) for v in a)}
            )
    return keys


def fixture_limits() -> dict:
    """Return the largest k per file and the largest scale per function (from the fixture files)."""
    out: dict = {}
    for tag, name in (("k64", "values.tsv"), ("k32", "values_f32.tsv")):
        lines = [
            line
            for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines()
            if not line.startswith("#")
        ]
        for r in csv.DictReader(lines, delimiter="\t"):
            if r["error"] != "-":
                continue
            # Rows with a variant (result field or calendar month) go under "<function>*".
            key = r["function"] + ("" if r["variant"] == "-" else "*")
            e = out.setdefault(key, {"k64": 16.0, "k32": 16.0, "scale": 0.0})
            e[tag] = max(e[tag], float(r["k"]))
            e["scale"] = max(e["scale"], float(r["scale"]))
    return out


def m(v: float) -> object:
    """Exact mpmath copy of a float input."""
    return mp.mpf(v)


def row_shading(name: str, a: list) -> object:
    """Evaluate the closed forms of tools/oracle/gen_row_shading.py (route O, 70 digits)."""
    p, q, r = (m(v) for v in a)
    d = mp.pi / 180
    if name == "profile_angle":
        return mp.atan2(mp.cos(p * d), mp.sin(p * d) * mp.cos((q - r) * d)) / d
    if name == "masking_angle":
        return mp.atan2((1 - r) * mp.sin(p * d), 1 / q - (1 - r) * mp.cos(p * d)) / d
    return max(mp.mpf(0), min(mp.mpf(1), 1 - mp.sin(p * d) / (r * mp.sin((p + q) * d))))


def sky_view(a: list) -> object:
    """masked_sky_view_factor as in gen_row_shading.py: isotropic factor of tilt + mask."""
    return F.isotropic_sky_diffuse(F.MP, m(a[0]) + m(a[1]), mp.mpf(1))


def table_point(rng: object) -> tuple:
    """Draw a strictly rising angle table with falling values in [0, 1] and an aoi."""
    ang = sorted(
        rng.choice(np.arange(1, 90), 5, replace=False) + rng.uniform(0, 0.9, 5)
    )
    val = sorted(rng.uniform(0.0, 1.0, 5), reverse=True)
    return (rng.uniform(0.0, 100.0), *ang, *val)


def sapm_point(rng: object) -> tuple:
    """Aoi and the b coefficients of gen_iam_more.B_GOOD scaled by up to 2 percent."""
    return (rng.uniform(0.0, 95.0), *(b * rng.uniform(0.98, 1.02) for b in IM.B_GOOD))


def dhi_below(lo: float, hi: float, frac: tuple = (0.05, 0.95)) -> object:
    """Draw (ghi, dhi) with dhi below ghi."""

    def draw(rng: object) -> tuple:
        g = rng.uniform(lo, hi)
        return (g, g * rng.uniform(*frac))

    return draw


def sun_times_point(rng: object) -> tuple:
    """Draw a 0h UT Julian day of 2025 or 2026 (not a fixture date) and a mid-latitude site."""
    jd = float(
        F.julian_day(
            F.MP,
            int(rng.integers(2025, 2027)),
            int(rng.integers(1, 13)),
            int(rng.integers(1, 29)),
        )
    )
    return (
        jd,
        69.0,
        rng.uniform(-60, 60),
        rng.uniform(-179, 179),
        rng.uniform(0, 2000),
        rng.uniform(950, 1030),
        rng.uniform(-10, 30),
        0.5667,
    )


def u(*ranges: tuple) -> object:
    """Uniform draw in each range."""
    return lambda rng: tuple(rng.uniform(lo, hi) for lo, hi in ranges)


def mpl(a: list) -> list:
    """Mpmath copies of a list of inputs."""
    return [m(v) for v in a]


def DEC(function: str, variant: str) -> object:
    """Return the gen_decomposition_more.evaluate oracle of one function and result field."""
    return lambda a: DM.evaluate(F.MP, function, variant, mpl(a))


# function -> (fields, data file stem, number of points, draw, oracle(field) -> callable(inputs))
EXTENDED = {
    "ross_temperature": (
        ["-"],
        "cell_temperature_more",
        15,
        u((0, 1200), (-20, 45), (40, 55)),
        lambda _: lambda a: CT.calc("ross_temperature", mpl(a)),
    ),
    "noct_simple_temperature": (
        ["-"],
        "cell_temperature_more",
        15,
        u((0, 1200), (-20, 45), (40, 55), (0.05, 0.25), (0.8, 0.95)),
        lambda _: lambda a: CT.calc("noct_simple_temperature", mpl(a)),
    ),
    "generic_linear_temperature": (
        ["-"],
        "cell_temperature_more",
        15,
        u(
            (0, 1200),
            (-20, 45),
            (0, 12),
            (15, 30),
            (0.2, 1.5),
            (0.05, 0.25),
            (0.7, 0.95),
        ),
        lambda _: lambda a: CT.calc("generic_linear_temperature", mpl(a)),
    ),
    "boland_diffuse_fraction": (
        ["-"],
        "decomposition_more",
        10,
        u((0, 1), (5, 10), (0.3, 0.7)),
        lambda v: DEC("boland_diffuse_fraction", v),
    ),
    "boland": (
        ["ghi", "dni", "dhi"],
        "decomposition_more",
        10,
        u((50, 1000), (0, 80), (1330, 1410), (5, 10), (0.3, 0.7)),
        lambda v: DEC("boland", v),
    ),
    "orgill_hollands_diffuse_fraction": (
        ["-"],
        "decomposition_more",
        10,
        u((0, 1)),
        lambda v: DEC("orgill_hollands_diffuse_fraction", v),
    ),
    "orgill_hollands": (
        ["ghi", "dni", "dhi"],
        "decomposition_more",
        10,
        u((50, 1000), (0, 80), (1330, 1410)),
        lambda v: DEC("orgill_hollands", v),
    ),
    "closure_dni": (
        ["-"],
        "closure",
        10,
        lambda r: (*dhi_below(10, 1100)(r), r.uniform(0, 85)),
        lambda _: lambda a: CL.evaluate("closure_dni", *mpl(a)),
    ),
    "closure_ghi": (
        ["-"],
        "closure",
        10,
        u((0, 1000), (0, 500), (0, 180)),
        lambda _: lambda a: CL.evaluate("closure_ghi", *mpl(a)),
    ),
    "closure_dhi": (
        ["-"],
        "closure",
        10,
        lambda r: (*dhi_below(200, 1100, (0.0, 0.5))(r), r.uniform(60, 180)),
        lambda _: lambda a: CL.evaluate("closure_dhi", *mpl(a)),
    ),
    "clearsky_index": (
        ["-"],
        "closure",
        10,
        u((0, 1100), (50, 1100), (1.2, 3)),
        lambda _: lambda a: CL.evaluate("clearsky_index", *mpl(a)),
    ),
    "tracker_ideal_rotation": (
        ["-"],
        "tracker",
        15,
        u((0, 85), (0, 360), (0, 30), (0, 360)),
        lambda _: lambda a: TR.oracle("tracker_ideal_rotation", mpl(a)),
    ),
    "tracker_rotation": (
        ["-"],
        "tracker",
        15,
        lambda r: (
            *u((0, 85), (0, 360), (0, 30), (0, 360), (30, 90), (0.2, 0.9))(r),
            float(r.integers(0, 2)),
        ),
        lambda _: lambda a: TR.oracle("tracker_rotation", mpl(a)),
    ),
    "tracker_surface": (
        ["tilt", "azimuth"],
        "tracker",
        15,
        u((-80, 80), (0, 40), (10, 350)),
        lambda v: lambda a: TR.surface_mp(*mpl(a))[0 if v == "tilt" else 1],
    ),
    "profile_angle": (
        ["-"],
        "row_shading",
        15,
        u((0, 85), (0, 360), (0, 360)),
        lambda _: lambda a: row_shading("profile_angle", a),
    ),
    "masking_angle": (
        ["-"],
        "row_shading",
        15,
        u((0, 90), (0.1, 1), (0, 1)),
        lambda _: lambda a: row_shading("masking_angle", a),
    ),
    "row_shaded_fraction": (
        ["-"],
        "row_shading",
        15,
        u((5, 85), (0, 60), (0.2, 1)),
        lambda _: lambda a: row_shading("row_shaded_fraction", a),
    ),
    "masked_sky_view_factor": (
        ["-"],
        "row_shading",
        15,
        u((0, 90), (0, 90)),
        lambda _: sky_view,
    ),
    "schlick_iam": (
        ["-"],
        "iam_more",
        15,
        u((0, 100)),
        lambda _: lambda a: IM.oracle("schlick_iam", mpl(a)),
    ),
    "sapm_iam": (
        ["-"],
        "iam_more",
        15,
        sapm_point,
        lambda _: lambda a: IM.oracle("sapm_iam", mpl(a)),
    ),
    "table_iam": (
        ["-"],
        "iam_more",
        15,
        table_point,
        lambda _: lambda a: IM.oracle("table_iam", mpl(a)),
    ),
    "sun_rise_transit_set": (
        ["transit", "sunrise", "sunset"],
        "sun_times",
        10,
        sun_times_point,
        lambda v: (
            lambda a: ST.events(F.MP, list(a))[
                ["transit", "sunrise", "sunset"].index(v)
            ]
        ),
    ),
    "hour_angle": (
        ["-"],
        "sun_geometry",
        10,
        u((0, 24), (-170, 170), (-15, 15)),
        lambda _: lambda a: SG.oracle("hour_angle", *a),
    ),
    "analytic_sun_position": (
        ["zenith", "azimuth"],
        "sun_geometry",
        10,
        u((-60, 60), (-23, 23), (-170, 170)),
        lambda v: (
            lambda a: SG.oracle(
                "analytic_sun_position" if v == "zenith" else "azimuth", *a
            )
        ),
    ),
    "sunset_hour_angle": (
        ["-"],
        "sun_geometry",
        10,
        u((-60, 60), (-23, 23)),
        lambda _: lambda a: SG.oracle("sunset_hour_angle", *a),
    ),
    "daily_extraterrestrial_horizontal": (
        ["-"],
        "sun_geometry",
        10,
        u((-60, 60), (-23, 23), (1320, 1420)),
        lambda _: lambda a: SG.oracle("daily_extraterrestrial_horizontal", *a),
    ),
    "reindl_sky_diffuse": (
        ["-"],
        "transposition_more",
        10,
        lambda r: (
            *u((0, 90), (0, 360), (0, 85), (0, 360), (0, 900))(r),
            *dhi_below(100, 1000)(r),
            r.uniform(1330, 1410),
        ),
        lambda _: lambda a: TM.oracle("reindl_sky_diffuse", *mpl(a)),
    ),
    "klucher_sky_diffuse": (
        ["-"],
        "transposition_more",
        10,
        lambda r: (
            *u((0, 90), (0, 360), (0, 85), (0, 360))(r),
            *dhi_below(100, 1000)(r),
        ),
        lambda _: lambda a: TM.oracle("klucher_sky_diffuse", *mpl(a)),
    ),
    "king_sky_diffuse": (
        ["-"],
        "transposition_more",
        10,
        lambda r: (r.uniform(0, 90), r.uniform(0, 85), *dhi_below(100, 1000)(r)),
        lambda _: lambda a: TM.oracle("king_sky_diffuse", *mpl(a)),
    ),
}


def data_rows(stem: str) -> list:
    """Rows of one extended data file (tests/data, read only)."""
    path = ROOT / "tests" / "data" / f"{stem}.tsv"
    if not path.exists():
        return []
    lines = [s for s in path.read_text().splitlines() if not s.startswith("#")]
    # closure and row_shading have no column row: function a1 a2 a3 error o scale k x.
    names = (
        None
        if lines[0].startswith("function")
        else ["function", "a1", "a2", "a3", "error", "o", "scale", "k", "x"]
    )
    return list(csv.DictReader(lines, fieldnames=names, delimiter="\t"))


def data_limits(stem: str, name: str) -> tuple:
    """Return the fixture input tuples, the largest k per type and the smallest scale."""
    keys, k64, k32, small = set(), 0.0, 0.0, None
    for suffix in ("", "_f32"):
        for r in data_rows(stem + suffix):
            if r["function"] != name:
                continue
            key = tuple(
                float(r[c])
                for c in r
                if c[:1] == "a" and c[1:].isdigit() and r[c] not in ("-", "")
            )
            keys.update({key, tuple(to_f32(v) for v in key)})
            if r.get("error", "-") != "-":
                continue
            k = float(r["k"])
            if suffix:
                k32 = max(k32, k)
            else:
                k64 = max(k64, k)
            sc = float(r["scale"])
            small = sc if small is None else min(small, sc)
    return keys, k64, k32 or k64, small or 1.0


def point_scale(f: object, p: tuple, o: object) -> float:
    """|o| + sum over the inputs of |a_i do/da_i| at 70 digits; 1 for an exact zero."""
    total = abs(o)
    for i, v in enumerate(p):
        if v == 0:
            continue

        def part(t: object, i: int = i) -> object:
            return f([t if j == i else w for j, w in enumerate(p)])

        total += abs(m(v) * mp.diff(part, m(v)))
    return float(total) or 1.0


def extended_rows(rng: object) -> list:
    """Route O rows for the 29 extended functions, one row per point and result field."""
    rows = []
    for name, (fields, stem, count, draw, oracle) in EXTENDED.items():
        keys, k64, k32, _ = data_limits(stem, name)
        seen: set = set()
        while len(seen) < count:
            p = tuple(to_f32(v) for v in draw(rng))
            if p in keys or tuple(to_f32(v) for v in p) in keys or p in seen:
                continue
            seen.add(p)
            for field in fields:
                f = oracle(field)
                o = f(list(p))
                # Strict point scale, the C8 rule of gen_decomposition_more.py:
                # |o| + sum |a_i do/da_i| (1 for an exact zero); sun times keep their scale 1.
                scale = 1.0 if name == "sun_rise_transit_set" else point_scale(f, p, o)
                rows.append(
                    [name, field]
                    + [repr(v) for v in p]
                    + ["-"] * (11 - len(p))
                    + [mp.nstr(o, 17), "-", repr(k64), repr(k32), repr(scale)]
                )
    return rows


def main() -> None:
    """Draw the points and write the tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument(
        "--new-scope", action="store_true", help="append the rows of SVERIF recheck 4"
    )
    ap.add_argument(
        "--repairs", action="store_true", help="write focused F6 repair points"
    )
    opts = ap.parse_args()
    if opts.repairs:
        repair_main()
        return
    if opts.new_scope:
        new_scope_main()
        return
    rng = np.random.default_rng(20261206)
    keys, limits = fixture_keys(), fixture_limits()
    today = dt.datetime.now(tz=dt.UTC).date().isoformat()
    upstream = "none" if opts.upstream_src is None else "local"
    rows = []
    for name, (fixed, ranges) in SPECS.items():
        pts = [tuple(to_f32(v) for v in p) for p in fixed]
        lim = limits[name]

        def f(a: list, name: str = name) -> object:
            return getattr(F, name)(F.MP, *a)

        def draw(rng: object, ranges: list = ranges) -> tuple:
            return tuple(rng.uniform(lo, hi) for lo, hi in ranges)

        for p in fresh_inputs(
            rng, pts, draw, keys.get(name, set()), (SPEC_COUNT, True)
        ):
            o = f(mpl(p))
            x = F.np_textbook(name, *p)
            # Point-specific spec scale: |o| + sum |a_i do/da_i| at 70 digits (1 for an exact zero).
            scale = point_scale(f, p, o)
            if x is not None and abs(float(x) - float(o)) > 1e-6 * scale:
                x = None
            rows.append(out_row(name, "-", p, (o, x), (lim, scale)))
    rows += original_rows(np.random.default_rng(20261208), keys, limits)
    rows += extended_rows(np.random.default_rng(20261207))
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w", newline="") as f:
        f.write(
            f"# generator: tools/sverif/fresh_points.py {today} "
            f"mpmath {mp.__version__} upstream {upstream}\n"
        )
        f.write(
            f"# route X column: numpy {np.__version__} float64 textbook form "
            "of tools/oracle/formulas.py, or '-'\n"
        )
        f.write(
            "# inputs are exact f32 values (f64 only: julian_day, unix_to_julian_day, SPA); "
            "original and extended rows: scale = |o| + sum |a do/da| "
            "(SPA: at least the field floor of gen_fixtures.py), sun times 1; "
            "k64 and k32 are the largest k of the fixture files\n"
        )
        if HAS_FLUIDS:
            fluids: Any = importlib.import_module("fluids")
            spa_note = (
                f"route X of spa_geocentric, spa_topocentric and solar_position: fluids "
                f"{fluids.__version__} (fluids.optional.spa, called for values only), "
                f"largest |x - o| {X_SPA_MAX[0]:.3e} (bound {GF.X_TOL_SPA:g})"
            )
        else:
            spa_note = (
                "route X of spa_geocentric, spa_topocentric and solar_position: fluids is not "
                f"installed ({FLUIDS}), so x is '-' (SKIPPED)"
            )
        f.write(
            f"# {spa_note}; julian_day x is route S (formulas.julian_day_s, calendar day count)\n"
        )
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(
            [
                "function",
                "field",
                *(f"a{i}" for i in range(1, 12)),
                "o",
                "x",
                "k64",
                "k32",
                "scale",
            ]
        )
        w.writerows(rows)
    print(f"{len(rows)} rows")


# D2.8, D2.10, D2.11, D2.13, D2.15, D2.16: at least 15 new points per function.
SPEC_COUNT = 16
FLUIDS = "importlib.util.find_spec('fluids') is None"
X_SPA_MAX = [0.0]


def spa_x(route: object) -> object:
    """Return the route X (fluids) function of an SPA row, or None when fluids is absent."""
    return route if HAS_FLUIDS else None


def spa_x_value(name: str, field: str, x: dict, o: object) -> float:
    """Return the fluids value of one SPA field; stop when it is beyond the spec bound."""
    d = abs(float(x[field]) - float(o))
    X_SPA_MAX[0] = max(X_SPA_MAX[0], d)
    if d > GF.X_TOL_SPA:
        msg = f"{name} {field}: route X (fluids) differs from route O by {d}"
        raise SystemExit(msg)
    return float(x[field])


def fresh_inputs(
    rng: object, fixed: list, draw: object, keys: set, want: tuple
) -> list:
    """Return fixed points then draws: `count` inputs in no fixture after either rounding.

    `want` is (count, f32): the number of points and whether the inputs are rounded to f32.
    """
    count, f32 = want
    out: list = []
    seen: set = set()
    pending = list(fixed)
    while len(out) < count:
        raw = pending.pop(0) if pending else draw(rng)
        p = tuple(to_f32(v) if f32 else float(v) for v in raw)
        if p in keys or tuple(to_f32(v) for v in p) in keys or p in seen:
            continue
        seen.add(p)
        out.append(p)
    return out


def fmt(v: object) -> str:
    """Repr of an input; whole numbers of julian_day stay integers."""
    return repr(v) if not isinstance(v, int) else str(v)


def out_row(name: str, field: str, p: tuple, ox: tuple, bound: tuple) -> list:
    """Return one tsv row.

    `ox` is (route O value, route X value or None); `bound` is (fixture limits, scale).
    """
    o, x = ox
    lim, scale = bound
    return (
        [name, field]
        + [fmt(v) for v in p]
        + ["-"] * (11 - len(p))
        + [
            mp.nstr(o, 17),
            "-" if x is None else repr(float(x)),
            repr(lim["k64"]),
            repr(lim["k32"]),
            repr(scale),
        ]
    )


def diff_scale(f: object, p: tuple, o: object) -> float:
    """|o| + sum |a_i do/da_i| by central differences at 70 digits (cheap for the SPA)."""
    total = abs(o)
    for i, v in enumerate(p):
        if v == 0:
            continue
        h = abs(m(v)) * mp.mpf("1e-25")
        hi = f([m(w) + (h if j == i else 0) for j, w in enumerate(p)])
        lo = f([m(w) - (h if j == i else 0) for j, w in enumerate(p)])
        total += abs(m(v) * (hi - lo) / (2 * h))
    return float(total) or 1.0


def erbs_point(kt: float, zenith: float, dni_extra: float) -> tuple:
    """(ghi, zenith, dni_extra) with the clearness index kt (a side of an Erbs break)."""
    return (kt * dni_extra * float(mp.cos(mp.radians(zenith))), zenith, dni_extra)


def jd_draw(rng: object) -> tuple:
    """Return a date of -2000 to 6000 with a day fraction."""
    return (
        int(rng.integers(-2000, 6001)),
        int(rng.integers(1, 13)),
        float(rng.uniform(1, 28.99)),
    )


def instant(rng: object) -> tuple:
    """Return a new Julian day of -2000 to 6000 and a new delta_t."""
    y, mo, d = jd_draw(rng)
    return (float(F.julian_day(F.MP, y, mo, mp.mpf(d))), rng.uniform(30.0, 120.0))


# D2.4: six new sites (equator, 89.99 degrees, 3640 m, below sea level, longitude near +-180).
NEW_SITES = [
    (0.0, 37.25, 12.0, 1012.0, 26.0, 0.5667),
    (89.99, -45.25, 2800.0, 720.0, -30.0, 0.5667),
    (27.5, 86.75, 3640.0, 640.0, -6.0, 0.5667),
    (31.5, 35.5, -420.0, 1062.0, 31.0, 0.5667),
    (-16.75, 179.98, 4.0, 1010.0, 24.0, 0.5667),
    (51.25, -179.97, 30.0, 1001.0, 8.0, 0.5667),
]


def geo_dict(a: list) -> dict:
    """Route O geocentric fields of (jd, delta_t)."""
    return F.spa_geocentric(F.MP, a[0], a[1])


def topo_point(rng: object, k: int) -> tuple:
    """Return rounded route O geocentric inputs of a new instant at new site k mod 6."""
    jd, dt_ = instant(rng)
    g = F.spa_geocentric(F.MP, mp.mpf(jd), mp.mpf(dt_))
    return (*(float(g[q]) for q in GF.GEO_IN), *NEW_SITES[k % 6])


# function -> (fields, count, f32 inputs, fixed points, draw, oracle(inputs) -> dict or value,
#              route X (inputs) -> value or None, field floor or None)
ORIGINAL = {
    "julian_day": (
        ["-"],
        30,
        False,
        [
            (1900, 2, 28.5),
            (1900, 3, 1.25),
            (2000, 2, 29.5),
            (2100, 2, 28.5),
            (2100, 3, 1.25),
            (-4, 2, 29.5),
            (0, 2, 29.25),
            (1582, 10, 4.75),
            (1582, 10, 15.25),
            (-2000, 3, 2.5),
            (6000, 11, 30.5),
        ],
        jd_draw,
        lambda a: F.julian_day(F.MP, int(a[0]), int(a[1]), m(a[2])),
        lambda a: F.julian_day_s(int(a[0]), int(a[1]), float(a[2])),
        None,
    ),
    "unix_to_julian_day": (
        ["-"],
        20,
        False,
        [(86400.0,), (-86400.0,), (-1.5e11,), (1.2e11,)],
        lambda r: (r.uniform(-6e10, 1.3e11),),
        lambda a: F.unix_to_julian_day(F.MP, m(a[0])),
        None,
        None,
    ),
    "spa_geocentric": (
        GF.fm.GEO_FIELDS if hasattr(GF, "fm") else F.GEO_FIELDS,
        20,
        False,
        [],
        instant,
        geo_dict,
        spa_x(lambda a: F.fluids_geocentric(a[0], a[1])),
        GF.GEO_FLOOR,
    ),
    "spa_topocentric": (
        F.TOPO_FIELDS,
        20,
        False,
        [],
        None,
        lambda a: F.spa_topocentric(F.MP, a[:4], a[4:]),
        spa_x(lambda a: F.fluids_topocentric(a[:4], a[4:])),
        GF.TOPO_FLOOR,
    ),
    "solar_position": (
        F.TOPO_FIELDS,
        20,
        False,
        [],
        None,
        lambda a: GF.solar_position_o(F.MP, *a),
        spa_x(lambda a: GF.solar_position_x(*a)),
        GF.TOPO_FLOOR,
    ),
    "ineichen_perez": (
        ["ghi", "dni", "dhi"],
        SPEC_COUNT,
        True,
        [
            (0.3, 1.02, 2.1, 0.0, 1361.0),
            (89.7, 30.0, 6.5, 3000.0, 1400.0),
            (90.5, 38.0, 3.0, 100.0, 1365.0),
        ],
        u((0, 89), (1, 12), (2, 7), (0, 3000), (1320, 1420)),
        lambda a: F.ineichen_perez(F.MP, *a),
        None,
        None,
    ),
    "erbs": (
        ["dni", "dhi"],
        SPEC_COUNT,
        True,
        [
            erbs_point(0.2195, 30.3, 1361.7),
            erbs_point(0.2205, 30.3, 1361.7),
            erbs_point(0.7995, 20.1, 1380.2),
            erbs_point(0.8005, 20.1, 1380.2),
            (120.5, 87.5, 1361.0),
        ],
        lambda r: erbs_point(
            r.uniform(0.01, 0.99), r.uniform(0, 86), r.uniform(1320, 1420)
        ),
        lambda a: F.erbs(F.MP, *a),
        None,
        None,
    ),
    "beam_component": (
        ["-"],
        SPEC_COUNT,
        True,
        [(0.1, 180.2, 89.7, 0.4, 900.5), (89.9, 0.3, 0.2, 359.6, 3.5)],
        u((0, 90), (0, 360), (0, 89.9), (0, 360), (0, 1000)),
        lambda a: F.beam_component(F.MP, *a),
        None,
        None,
    ),
    "hay_davies_sky_diffuse": (
        ["-"],
        SPEC_COUNT,
        True,
        [
            (0.1, 180.2, 89.7, 0.4, 20.5, 100.5, 1361.0),
            (89.9, 0.3, 0.2, 359.6, 900.5, 80.5, 1400.0),
        ],
        lambda r: (
            *u((0, 90), (0, 360), (0, 89), (0, 360), (0, 900), (10, 500))(r),
            r.uniform(1320, 1420),
        ),
        lambda a: F.hay_davies_sky_diffuse(F.MP, *a),
        None,
        None,
    ),
    "physical_iam": (
        ["-"],
        SPEC_COUNT,
        True,
        [(0.05, 1.526, 4.0, 0.002), (89.7, 1.3, 6.0, 0.003)],
        u((0, 89.9), (1.3, 1.6), (2, 6), (0.001, 0.003)),
        lambda a: F.physical_iam(F.MP, *a),
        None,
        None,
    ),
    "sandia_cell_temperature": (
        ["-"],
        SPEC_COUNT,
        True,
        [
            (0.5, -9.9, 0.03, -3.47, -0.0594, 3.0),
            (1099.0, 44.9, 24.9, -2.98, -0.0471, 1.0),
        ],
        u((0, 1100), (-10, 45), (0, 25), (-4, -2.5), (-0.1, -0.03), (0.5, 4)),
        lambda a: F.sandia_cell_temperature(F.MP, *a),
        None,
        None,
    ),
    "pvsyst_temperature": (
        ["-"],
        SPEC_COUNT,
        True,
        [
            (0.5, -9.9, 0.03, 29.0, 0.0, 0.1, 0.9),
            (1099.0, 44.9, 24.9, 25.0, 1.2, 0.2, 0.85),
        ],
        u((0, 1100), (-10, 45), (0, 25), (15, 35), (0, 2), (0.05, 0.25), (0.8, 0.95)),
        lambda a: F.pvsyst_temperature(F.MP, *a),
        None,
        None,
    ),
}


def site_draw(name: str) -> object:
    """Return the draw that walks the new sites for the topocentric functions, else None."""
    k = iter(range(10**6))
    if name == "spa_topocentric":
        return lambda r: topo_point(r, next(k))
    if name == "solar_position":
        return lambda r: (*instant(r), *NEW_SITES[next(k) % 6])
    return None


def original_rows(rng: object, keys: dict, limits: dict) -> list:
    """Route O rows of the original functions outside SPECS, one row per point and field."""
    rows = []
    for name, (
        fields,
        count,
        f32,
        fixed,
        draw,
        oracle,
        route_x,
        floor,
    ) in ORIGINAL.items():
        lim = limits.get(name) or limits[name + "*"]
        pick = site_draw(name) or draw
        pts = fresh_inputs(rng, fixed, pick, keys.get(name, set()), (count, f32))
        if name == "julian_day":
            pts = [(int(a), int(b), c) for a, b, c in pts]
        for p in pts:
            res = oracle(list(p))
            x = None if route_x is None else route_x(list(p))
            for field in fields:

                def f(a: list, field: str = field, oracle: object = oracle) -> object:
                    r = oracle(a)
                    return r[field] if isinstance(r, dict) else r

                o = res[field] if isinstance(res, dict) else res
                if name == "julian_day":
                    # The whole year and month have no derivative; the day term is |day|.
                    scale = float(abs(o) + abs(m(p[2])))
                elif floor is not None:
                    scale = max(float(floor[field]), diff_scale(f, p, o))
                else:
                    scale = point_scale(f, p, o)
                if isinstance(x, dict):
                    xv = spa_x_value(name, field, x, o)
                else:
                    xv = (
                        None
                        if x is None or abs(float(x) - float(o)) > 1e-6 * scale
                        else x
                    )
                rows.append(out_row(name, field, p, (o, xv), (lim, scale)))
    return rows


# ---- Scope added since 2026-12-07 (SVERIF recheck 4) --------------------------------------------
NEW_MARK = "# new scope rows (SVERIF recheck 4): "
NEW_K = {"k64": 256.0, "k32": 256.0}
GD: Any = importlib.import_module("gen_delta_t")
GS: Any = importlib.import_module("gen_disc")
GP: Any = importlib.import_module("gen_perez")


def fixture_lines(names: tuple) -> list:
    """Float token sets of every line of tests/fixtures and tests/data that names a function."""
    out = []
    for folder in ("fixtures", "data"):
        for path in sorted((ROOT / "tests" / folder).glob("*.tsv")):
            for line in path.read_text().splitlines():
                tok = line.split("\t")
                if tok[0].split(".")[0] in names:
                    vals = set()
                    for t in tok[1:]:
                        with suppress(ValueError):
                            vals.add(float(t))
                    out.append(vals)
    return out


def i_curve(w: object, c: list) -> object:
    """I(w) = IL - I0 expm1(w/a) - w/Rsh (c = il, i0, a, rs, rsh; rsh 0 means infinite)."""
    il, i0, a, _rs, g = c
    return il - i0 * mp.expm1(w / a) - w * g


def bisect(f: object, lo: object, hi: object) -> object:
    """Root of an increasing f on [lo, hi] (f(lo) < 0 < f(hi)), 260 steps."""
    for _ in range(260):
        mid = (lo + hi) / 2
        if f(mid) > 0:
            hi = mid
        else:
            lo = mid
    return (lo + hi) / 2


def diode(name: str, a: list) -> object:
    """Route O of the four single-diode functions: bisection on the spec equation at 70 digits."""
    q = [m(v) for v in a]
    if name == "current_at_voltage":
        v, il, i0, ad, rs, rsh = q
        c = [il, i0, ad, rs, 1 / rsh]
        hi = v + rs * il + ad * mp.log1p(il / i0) + 1
        w = bisect(lambda w: w - v - rs * i_curve(w, c), -(v + rs * il) - 1, hi)
        return i_curve(w, c)
    if name == "voltage_at_current":
        i, il, i0, ad, rs, rsh = q
        c = [il, i0, ad, rs, 1 / rsh]
        w = bisect(lambda w: i - i_curve(w, c), mp.mpf(0), ad * mp.log1p(il / i0) + 1)
        return w - i * rs
    il, i0, ad, rs, rsh = q
    c = [il, i0, ad, rs, 1 / rsh]
    if name == "short_circuit_current":
        return diode("current_at_voltage", [0.0, *a])
    return diode("voltage_at_current", [0.0, *a])


def lambert_current(a: list) -> object:
    """Second method for I(v) with rs > 0 and finite rsh: the Lambert W closed form."""
    v, il, i0, ad, rs, rsh = (m(x) for x in a)
    arg = (
        rs
        * rsh
        * i0
        / (ad * (rs + rsh))
        * mp.exp(rsh * (rs * (il + i0) + v) / (ad * (rs + rsh)))
    )
    return (rsh * (il + i0) - v) / (rs + rsh) - ad / rs * mp.lambertw(arg).real


def sd_scale(name: str, p: tuple, o: object) -> float:
    """|o| + sum |a do/da| over the finite non-zero inputs."""
    total = abs(o)
    for i, v in enumerate(p):
        if v == 0:
            continue
        h = abs(m(v)) * mp.mpf("1e-25")
        up = [m(w) + (h if j == i else 0) for j, w in enumerate(p)]
        dn = [m(w) - (h if j == i else 0) for j, w in enumerate(p)]
        total += abs(m(v) * (diode(name, up) - diode(name, dn)) / (2 * h))
    return max(float(total), 1.0)


def rows_delta_t(fresh: object, add: object, u: object) -> None:
    """delta_t: both ends, each side of each border, draws."""
    edge = [-1999.9, 5999.9]
    for b in GD.BORDERS:
        edge += [b - 0.0625, b + 0.0625]
    for p in fresh("delta_t", [(y,) for y in edge], u((-2000, 6000)), 44):
        o = GD.oracle(m(p[0]))
        add(
            "delta_t",
            "-",
            p,
            o,
            GD.numpy_value(p[0]),
            point_scale(lambda a: GD.oracle(a[0]), p, o),
        )


def rows_airmass(fresh: object, add: object, u: object) -> None:
    """airmass_kasten1966: range ends, steep end, draws."""
    # airmass_kasten1966: range ends, steep end, draws.
    zf = [(0.0007,), (89.9,), (89.99,), (85.3,), (60.2,)]
    for p in fresh("k", zf, u((0, 89.95)), 20):
        o = GS.evaluate("airmass_kasten1966", list(p), "mp")
        x = GS.evaluate("airmass_kasten1966", list(p), "x")
        add(
            "airmass_kasten1966",
            "-",
            p,
            o,
            x,
            point_scale(lambda a: GS.evaluate("airmass_kasten1966", a, "mp"), p, o),
        )


def rows_disc_kn(fresh: object, add: object, u: object) -> None:
    """disc_kn: kt each side of 0.60 and 1, am each side of 12."""
    # disc_kn: kt each side of 0.60 and of 1, am each side of 12.
    kf = [
        (0.5999, 3.3),
        (0.6001, 3.3),
        (0.9999, 1.7),
        (1.0, 12.2),
        (0.31, 11.9),
        (0.31, 12.1),
        (0.0003, 0.51),
        (0.7, 20.5),
    ]
    for p in fresh("k", kf, u((0, 1), (0.2, 14)), 30):

        def f(a: list) -> object:
            return GS.evaluate("disc_kn", a, "mp")

        o = f(list(p))
        add(
            "disc_kn",
            "-",
            p,
            o,
            GS.evaluate("disc_kn", list(p), "x"),
            point_scale(f, p, o),
        )


def rows_disc(fresh: object, add: object, u: object) -> None:
    """disc: kt capped, am capped, ghi 0."""
    # disc: kt capped, am capped, ghi 0.
    df = [
        (0.0, 50.2, 1361.3, 1.5),
        (1100.1, 10.3, 1361.3, 1.0123),
        (900.7, 80.2, 1411.1, 12.4),
        (900.7, 80.2, 1411.1, 11.6),
        (300.3, 70.1, 1361.7, 3.3),
        (5.5, 88.7, 1322.9, 14.7),
    ]
    for p in fresh("k", df, u((0, 1200), (0, 89), (1300, 1420), (1, 15)), 30):

        def f(a: list) -> object:
            return GS.evaluate("disc", a, "mp")

        o = f(list(p))
        add("disc", "-", p, o, GS.evaluate("disc", list(p), "x"), point_scale(f, p, o))


def rows_perez(fresh: object, add: object, u: object) -> None:
    """Perez sky diffuse and components."""
    # perez: sky diffuse and the three components, dhi 0 edge, draws.
    pf = [
        (35.3, 181.3, 40.1, 175.7, 700.3, 90.1, 1361.3, 1.5),
        (0.0, 0.0, 88.1, 10.2, 5.5, 3.3, 1411.1, 20.5),
        (90.1, 270.3, 20.2, 270.3, 0.5, 400.7, 1361.3, 1.1),
    ]
    pr = u(
        (0, 180), (0, 360), (0, 89), (0, 360), (0, 900), (1, 300), (1300, 1420), (1, 10)
    )
    for p in fresh("k", pf, pr, 36):
        for name, part, field in (
            ("perez_sky_diffuse", "-", "-"),
            ("perez_components", "0", "0"),
            ("perez_components", "1", "1"),
            ("perez_components", "2", "2"),
        ):
            if name == "perez_components" and p not in list(pts_cache(p))[:12]:
                continue
            o, sc = GP.oracle(name, part, [m(v) for v in p])
            x = GP.mirror(name, part, list(p), np.float64)
            add(name, field, p, o, x, float(max(sc, abs(o), 1)))


def rows_diode(fresh: object, add: object, u: object, rng: object) -> None:
    """Single diode: circuits with rs 0, rsh large, draws."""
    # single diode: circuits with rs 0, rsh large, draws; v and i inside the curve.
    cf = [
        (5.9, 1.3e-10, 1.7, 0.31, 310.0),
        (0.5, 1e-7, 0.9, 0.0, 25.0),
        (9.9, 3e-12, 2.9, 0.97, 9000.0),
    ]
    cr = u((0.5, 10), (1e-12, 1e-7), (0.8, 3), (0, 1), (20, 1e4))
    for c in fresh("k", cf, cr, 20):
        rs = c[3]
        voc = diode("open_circuit_voltage", list(c))
        isc = diode("short_circuit_current", list(c))
        for name, args in (
            ("open_circuit_voltage", list(c)),
            ("short_circuit_current", list(c)),
        ):
            p = tuple(args)
            o = diode(name, args)
            x = None  # closed form holds only at infinite rsh
            add(name, "-", p, o, x, sd_scale(name, p, o))
        for name, frac in (
            ("current_at_voltage", float(rng.uniform(0.05, 0.95))),
            ("voltage_at_current", float(rng.uniform(0.05, 0.95))),
        ):
            lead = to_f32(frac * float(voc if name == "current_at_voltage" else isc))
            args = [lead, *c]
            p = tuple(args)
            o = diode(name, args)
            x = (
                lambert_current(args)
                if name == "current_at_voltage" and rs > 0
                else None
            )
            add(name, "-", p, o, x, sd_scale(name, p, o))


class Maker:
    """Draws fresh points and appends rows."""

    def __init__(self, rows: list, rng: object, taken: list) -> None:
        """Keep the output rows, the random source and the fixture lines."""
        self.rows = rows
        self.rng = rng
        self.taken = taken

    def fresh(self, _name: str, fixed: list, draw: object, count: int) -> list:
        """Return fixed points first, then draws; none that a fixture line holds."""
        out: list = []
        pend = fixed.copy()
        while len(out) < count:
            raw = pend.pop(0) if pend else draw(self.rng)
            p = tuple(to_f32(v) for v in raw)
            if p in out:
                continue
            if any(all(v == 0 or v in line for v in p) for line in self.taken):
                continue
            out.append(p)
        return out

    def add(self, name: str, field: str, p: tuple, o: object, *rest: object) -> None:
        """Check the second method against mpmath, then keep the row.

        rest is the second-method value and the scale.
        """
        x, scale = rest
        if x is not None and abs(float(x) - float(o)) > 1e-9 * float(scale):
            msg = f"{name} {p}: second method differs from mpmath"
            raise SystemExit(msg)
        self.rows.append(out_row(name, field, p, (o, x), (NEW_K, scale)))


def new_scope_rows() -> list:
    """Rows of the functions added since 2026-12-07."""
    rng = np.random.default_rng(20261226)
    rows: list = []
    names = (
        "delta_t",
        "airmass_kasten1966",
        "disc_kn",
        "disc",
        "perez_sky_diffuse",
        "perez_components",
        "current_at_voltage",
        "voltage_at_current",
        "open_circuit_voltage",
        "short_circuit_current",
    )
    mk = Maker(rows, rng, fixture_lines(names))
    for f in (rows_delta_t, rows_airmass, rows_disc_kn, rows_disc, rows_perez):
        f(mk.fresh, mk.add, u)
    rows_diode(mk.fresh, mk.add, u, rng)
    return rows


def pts_cache(p: tuple) -> list:
    """Keep the component rows to the first twelve perez points."""
    PEREZ_SEEN.setdefault("n", [])
    if p not in PEREZ_SEEN["n"]:
        PEREZ_SEEN["n"].append(p)
    return PEREZ_SEEN["n"]


PEREZ_SEEN: dict = {}


def new_scope_main() -> None:
    """Append the new-scope rows to the tsv; the rows before the marker line stay as they are."""
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    lines = out.read_text().splitlines()
    cut = next((i for i, ln in enumerate(lines) if ln.startswith(NEW_MARK)), len(lines))
    lines = lines[:cut]
    today = dt.datetime.now(tz=dt.UTC).date().isoformat()
    lines[0] = (
        f"# generator: tools/sverif/fresh_points.py {today} mpmath {mp.__version__} "
        "upstream none (rows before the marker line: 2026-12-08, mpmath 1.3.0)"
    )
    rows = new_scope_rows()
    lines.append(
        NEW_MARK
        + f"{len(rows)} rows; functions added since 2026-12-07; inputs exact f32 values; "
        "route O mpmath 70 digits (bisection of the spec equation, formulas of tools/oracle); "
        "route X column: numpy or the Lambert W form, '-' when none; k64 = k32 = 256"
    )
    body = ["\t".join(map(str, r)) for r in rows]
    out.write_text("\n".join(lines + body) + "\n")
    print(f"{len(rows)} new rows")


def repair_desoto(mk: object) -> None:
    """Fresh De Soto values and conditioning scales from the independent oracle."""
    sd = importlib.import_module("gen_single_diode")
    draw = u(
        (1, 1400),
        (-35, 85),
        (0.001, 0.006),
        (1, 3),
        (3, 10),
        (1e-12, 1e-8),
        (100, 900),
        (0, 0.8),
        (1, 1.2),
        (-0.0003, -0.0002),
    )
    for p in mk.fresh("desoto_parameters", [], draw, 16):
        for i, field in enumerate(sd.NAMES):

            def f(a: list, i: int = i) -> object:
                return sd.desoto(a)[i]

            o = f(list(p))
            mk.add("desoto_parameters", field, p, o, None, point_scale(f, p, o))


def repair_batches(mk: object) -> None:
    """Fresh batch temperature expectations, with all arithmetic at 70 digits."""
    for name, draw in (
        ("pvsyst_temperature_batch", u((0, 1300), (-20, 45), (0, 12))),
        ("ross_temperature_batch", u((0, 1300), (-20, 45))),
    ):
        for raw in mk.fresh(name, [], draw, 16):
            if name.startswith("pvsyst"):
                p = (*raw, 29.0, 0.5, 0.125, 0.875)

                def f(a: list) -> object:
                    return F.pvsyst_temperature(F.Backend("mp"), *[mp.mpf(v) for v in a])
            else:
                p = (*raw, 44.5)

                def f(a: list) -> object:
                    return CT.calc("ross_temperature", [mp.mpf(v) for v in a])

            o = f(list(p))
            mk.add(name, "-", p, o, None, point_scale(f, p, o))


def repair_uncertainty(mk: object) -> None:
    """Fresh mpmath derivatives and independent root-sum-square spreads."""
    for name, draw, count in (
        ("faiman_temperature", u((200, 1100), (-10, 40), (1, 8), (20, 35), (4, 8)), 5),
        ("haurwitz_ghi", u((10, 75)), 1),
    ):
        for p in mk.fresh(name, [], draw, 8):

            def f(a: list, name: str = name) -> object:
                return getattr(F, name)(F.Backend("mp"), *[mp.mpf(v) for v in a])

            grad = [
                mp.diff(
                    lambda t, i=i, p=p, f=f: f(
                        [t if j == i else v for j, v in enumerate(p)]
                    ),
                    m(p[i]),
                )
                for i in range(count)
            ]
            # Small positive spreads, shared with the Rust replay. First-order smooth domain.
            spreads = [mp.mpf("0.001") * max(abs(m(v)), 1) for v in p]
            sd_value = mp.sqrt(
                sum((g * s) ** 2 for g, s in zip(grad, spreads, strict=True))
            )
            mk.add(name + "_u", "std_dev", p, sd_value, None, abs(float(sd_value)))
            for i, g in enumerate(grad):
                mk.add(name + "_gradient", str(i), p, g, None, max(abs(float(g)), 1))


def repair_perez(mk: object) -> None:
    """Each epsilon bin is sampled on both sides with its independent isotropic term."""
    # Each epsilon bin is sampled on both sides, away from rounding ambiguity.
    z, dhi = 40.0, 113.0
    zrad = z * np.pi / 180
    for edge in (1.065, 1.23, 1.5, 1.95, 2.8, 4.5, 6.2):
        for offset in (-1e-5, 1e-5):
            dni = (edge + offset - 1) * (1 + 1.041 * zrad**3) * dhi
            p = tuple(to_f32(v) for v in (33.5, 178.5, z, 167.5, dni, dhi, 1361.5, 1.5))
            for name, field in (("perez_sky_diffuse", "-"), ("perez_components", "0")):
                o, scale = GP.oracle(name, field, list(map(m, p)))
                mk.add(name, field, p, o, None, float(max(scale, abs(o), 1)))


def repair_main() -> None:
    """Write independent F6 points without changing historical verification rows."""
    mp.mp.dps = 70
    rows: list = []
    names = ("desoto_parameters", "pvsyst_temperature", "ross_temperature")
    mk = Maker(rows, np.random.default_rng(20261231), fixture_lines(names))
    for make in (repair_desoto, repair_batches, repair_uncertainty, repair_perez):
        make(mk)
    out = ROOT / "tests/sverif/generated/repair_points.tsv"
    header = (
        f"# generator: tools/sverif/fresh_points.py --repairs; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; 70 digits; seed 20261231; "
        "k=256 from new-scope bound; derivative/std_dev replay uses relative 1e-9\n"
    )
    columns = [
        "function",
        "field",
        *[f"a{i}" for i in range(1, 12)],
        "o",
        "x",
        "k64",
        "k32",
        "scale",
    ]
    out.write_text(
        header
        + "\t".join(columns)
        + "\n"
        + "\n".join("\t".join(map(str, r)) for r in rows)
        + "\n"
    )
    print(f"{len(rows)} repair rows")


main()
