"""Writes the fixtures of ricemath-solar, their MANIFEST, and src/generated/spa_terms.rs.

Run from the repository root with the oracle Python (about 1 minute):

    nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

The oracle Python needs mpmath, numpy and the package fluids (route X of the solar position
algorithm). Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv,
tests/fixtures/MANIFEST and src/generated/spa_terms.rs. Stops (exit 1) when routes O and S
differ, when route X of the solar position algorithm differs from route O, when the float mirror
gives no finite value where the oracle has one, or when a row cannot be computed.
"""

from __future__ import annotations

import argparse
import contextlib
import hashlib
import importlib
import itertools
import math
import pathlib
import platform
import sys
from dataclasses import dataclass
from typing import TYPE_CHECKING

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

fluids = importlib.import_module("fluids")
fm = importlib.import_module("formulas")
mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
terms = importlib.import_module("spa_terms")

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

VERSION = "1.0"
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
GENERATED = ROOT / "src" / "generated" / "spa_terms.rs"
S_TOL = mp.mpf(10) ** -45
X_TOL_SPA = 1e-6
NARGS = 10
COLUMNS = (
    ["function", "variant"]
    + [f"a{i}" for i in range(1, NARGS + 1)]
    + ["error", "o", "o_dec", "scale", "k", "x", "mono"]
)
INF, NAN = float("inf"), float("nan")
JD_MIN = 990557.5
JD_MAX = 3912880.5

# ---- argument rules ------------------------------------------------------------------------


@dataclass(frozen=True)
class Rule:
    """An input rule: kind 'range' [lo, hi], 'half' [lo, hi), 'gt' (lo, inf), 'finite'."""

    kind: str
    lo: float = 0.0
    hi: float = INF
    default: float = 1.0

    def ok(self, v: float) -> bool:
        """Return True when v passes the rule."""
        if not math.isfinite(v):
            return False
        if self.kind == "finite":
            return True
        if self.kind == "gt":
            return v > self.lo
        if self.kind == "half":
            return self.lo <= v < self.hi
        return self.lo <= v <= self.hi

    def bad(self) -> list:
        """Return the values of the input error rows."""
        out = [NAN, INF] if self.kind == "finite" else [NAN, -INF]
        if self.kind in ("range", "half", "gt"):
            out.append(self.lo - 1.0 if self.lo > -INF else NAN)
        if self.hi < INF:
            out.append(self.hi + (0.0 if self.kind == "half" else 1.0))
        elif self.kind != "finite":
            out.append(INF)
        return out


ANGLE180 = Rule("range", 0.0, 180.0, 30.0)
AZIMUTH = Rule("range", -360.0, 360.0, 180.0)
NONNEG = Rule("range", 0.0, INF, 100.0)
POSITIVE = Rule("gt", 0.0, INF, 1.0)
FINITE = Rule("finite", default=20.0)
RULES = {
    "day": Rule("half", 1.0, 32.0, 1.5),
    "seconds": FINITE,
    "surface_tilt": ANGLE180,
    "surface_azimuth": AZIMUTH,
    "solar_zenith": ANGLE180,
    "solar_azimuth": Rule("range", -360.0, 360.0, 200.0),
    "zenith": Rule("range", 0.0, 180.0, 40.0),
    "relative_air_mass": Rule("gt", 0.0, INF, 2.0),
    "pressure_pa": Rule("gt", 0.0, INF, 101325.0),
    "day_of_year": Rule("half", 1.0, 367.0, 100.0),
    "solar_constant": Rule("gt", 0.0, INF, 1361.0),
    "jd": Rule("range", JD_MIN, JD_MAX, 2451545.0),
    "delta_t": Rule("range", -8000.0, 8000.0, 67.0),
    "right_ascension": Rule("finite", default=200.0),
    "declination": Rule("range", -90.0, 90.0, -9.0),
    "radius_vector": Rule("gt", 0.0, INF, 1.0),
    "apparent_sidereal_time": Rule("finite", default=318.0),
    "latitude": Rule("range", -90.0, 90.0, 40.0),
    "longitude": Rule("range", -180.0, 180.0, -105.0),
    "elevation": Rule("range", -6500000.0, INF, 1830.0),
    "pressure": Rule("range", 1e-300, 5000.0, 820.0),
    "temperature": Rule("range", -273.0, 6000.0, 11.0),
    "atmospheric_refraction": Rule("range", -5.0, 5.0, 0.5667),
    "air_mass": Rule("gt", 0.0, INF, 1.5),
    "linke_turbidity": Rule("range", 1.0, INF, 3.0),
    "altitude": Rule("range", -1000.0, 10000.0, 500.0),
    "dni_extra": Rule("gt", 0.0, INF, 1367.0),
    "ghi": Rule("range", 0.0, INF, 500.0),
    "clearness_index": Rule("range", 0.0, 1.0, 0.5),
    "dhi": Rule("range", 0.0, INF, 100.0),
    "dni": Rule("range", 0.0, INF, 600.0),
    "albedo": Rule("range", 0.0, 1.0, 0.25),
    "aoi": Rule("range", 0.0, 180.0, 30.0),
    "b0": Rule("range", 0.0, INF, 0.05),
    "a_r": Rule("gt", 0.0, INF, 0.16),
    "n": Rule("range", 1.0, INF, 1.526),
    "extinction": Rule("range", 0.0, INF, 4.0),
    "thickness": Rule("range", 0.0, INF, 0.002),
    "poa_global": Rule("range", 0.0, INF, 800.0),
    "temp_air": Rule("finite", default=25.0),
    "wind_speed": Rule("range", 0.0, INF, 2.0),
    "a": Rule("finite", default=-3.47),
    "b": Rule("finite", default=-0.0594),
    "delta_t_cell": Rule("finite", default=3.0),
    "u0": Rule("gt", 0.0, INF, 25.0),
    "u1": Rule("range", 0.0, INF, 6.84),
    "u_c": Rule("gt", 0.0, INF, 29.0),
    "u_v": Rule("range", 0.0, INF, 0.0),
    "module_efficiency": Rule("half", 0.0, 1.0, 0.1),
    "alpha_absorption": Rule("range", 0.0, 1.0, 0.9),
}
# The Rust names of the arguments whose rule key differs.
RUST_NAME = {"pressure_pa": "pressure", "delta_t_cell": "delta_t"}

GEO_FLOOR = {
    "heliocentric_longitude": 360,
    "heliocentric_latitude": 0.001,
    "radius_vector": 1,
    "nutation_longitude": 0.01,
    "nutation_obliquity": 0.01,
    "true_obliquity": 90,
    "apparent_longitude": 360,
    "apparent_sidereal_time": 360,
    "right_ascension": 360,
    "declination": 90,
    "equation_of_time": 20,
}
TOPO_FLOOR = {
    "hour_angle": 360,
    "right_ascension": 360,
    "declination": 90,
    "elevation_uncorrected": 90,
    "elevation": 90,
    "zenith": 90,
    "azimuth": 360,
}
SITE = ["latitude", "longitude", "elevation", "pressure", "temperature", "atmospheric_refraction"]
GEO_IN = ["right_ascension", "declination", "radius_vector", "apparent_sidereal_time"]


@dataclass
class Func:
    """One public function of the crate and its routes."""

    name: str
    args: list
    o: Callable
    s: Callable | None = None
    x: Callable | None = None
    fields: list | None = None
    scale: str | dict = "rel"
    mono: str | None = None
    f64_only: bool = False
    smooth: Callable | None = None
    floor: Callable | None = None
    jd_term: bool = False


def at100(fn: Callable) -> Callable:
    """Route S of a relation without an independent derivation: the method at 100 digits."""

    def run(*a: object) -> object:
        with mp.workdps(100):
            return fn(fm.MP, *[mp.mpf(v) for v in a])

    return run


def textbook(expr: Callable) -> Callable:
    """Route S by a textbook form at 100 digits."""

    def run(*a: object) -> object:
        with mp.workdps(100):
            return expr(*[mp.mpf(v) for v in a])

    return run


def rad(v: object) -> object:
    """Degrees to radians in mpmath."""
    return v * mp.pi / 180


def site_of(a: Sequence) -> list:
    """Return the six site values."""
    return list(a)


def ineichen_textbook(z: object, am: object, tl: object, h: object, e0: object) -> dict:
    """Route S of the clear-sky model: DNI = max(min(dni1, dni2), 0), DHI = GHI - DNI cos z."""
    with mp.workdps(100):
        z, am, tl, h, e0 = (mp.mpf(v) for v in (z, am, tl, h, e0))
        if z >= 90:
            return {"ghi": mp.mpf(0), "dni": mp.mpf(0), "dhi": mp.mpf(0)}
        cz = mp.cos(rad(z))
        fh1, fh2 = mp.exp(-h / 8000), mp.exp(-h / 1250)
        ghi = (
            (mp.mpf("5.09e-5") * h + mp.mpf("0.868"))
            * e0
            * cz
            * mp.exp(-(mp.mpf("3.92e-5") * h + mp.mpf("0.0387")) * am * (fh1 + fh2 * (tl - 1)))
        )
        dni1 = (
            (mp.mpf("0.664") + mp.mpf("0.163") / fh1) * e0 * mp.exp(-mp.mpf("0.09") * am * (tl - 1))
        )
        dni2 = (
            ghi
            * (
                1
                - (mp.mpf("0.1") - mp.mpf("0.2") * mp.exp(-tl))
                / (mp.mpf("0.1") + mp.mpf("0.882") / fh1)
            )
            / cz
        )
        dni = max(min(dni1, dni2), 0)
        return {"ghi": ghi, "dni": dni, "dhi": ghi - dni * cz}


def erbs_textbook(g: object, z: object, e0: object) -> dict:
    """Route S of the Erbs model: the expanded polynomial and DHI = GHI - DNI cos z."""
    with mp.workdps(100):
        g, z, e0 = mp.mpf(g), mp.mpf(z), mp.mpf(e0)
        kt = min(g / (e0 * max(mp.cos(rad(z)), mp.mpf("0.065"))), 1)
        if kt <= mp.mpf("0.22"):
            df = 1 - mp.mpf("0.09") * kt
        elif kt <= mp.mpf("0.8"):
            df = (
                mp.mpf("0.9511")
                - mp.mpf("0.1604") * kt
                + mp.mpf("4.388") * kt**2
                - mp.mpf("16.638") * kt**3
                + mp.mpf("12.336") * kt**4
            )
        else:
            df = mp.mpf("0.165")
        if z >= 87:
            return {"dni": mp.mpf(0), "dhi": g}
        dni = (g - g * df) / mp.cos(rad(z))
        return {"dni": dni, "dhi": g - dni * mp.cos(rad(z))}


def hay_davies_smooth(m: fm.Backend, *a: object) -> object:
    """Return the Hay and Davies form without the two clamps: the scale of a row."""
    t, sa, z, az, dni, dhi, e0 = a
    rb = fm.cos_angle_of_incidence(m, t, sa, z, az) / m.cos(m.rad(z))
    c = m.cos(m.rad(t) / m.c(2))
    return dhi * (dni / e0 * rb + (m.c(1) - dni / e0) * (c * c))


def hay_davies_textbook(*a: object) -> object:
    """Route S of Hay and Davies: (1 + cos b) / 2 and the vector form of cos aoi."""
    with mp.workdps(100):
        t, sa, z, az, dni, dhi, e0 = (mp.mpf(v) for v in a)
        ai = dni / e0
        rb = max(fm.cos_aoi_s(t, sa, z, az), 0) / max(mp.cos(rad(z)), mp.mpf("0.01745"))
        return dhi * (ai * rb + (1 - ai) * (1 + mp.cos(rad(t))) / 2)


FUNCS = [
    Func(
        "unix_to_julian_day",
        ["seconds"],
        fm.unix_to_julian_day,
        s=textbook(lambda s: (s + 210866760000) / 86400),
        f64_only=True,
        mono="up",
    ),
    Func(
        "cos_angle_of_incidence",
        ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth"],
        fm.cos_angle_of_incidence,
        s=fm.cos_aoi_s,
        x=lambda *a: fm.np_textbook("cos_angle_of_incidence", *a),
        scale="mixed",
    ),
    Func(
        "relative_air_mass",
        ["zenith"],
        fm.relative_air_mass,
        s=at100(fm.relative_air_mass),
        x=lambda *a: fm.np_textbook("relative_air_mass", *a),
        scale="mixed",
        mono="up",
    ),
    Func(
        "absolute_air_mass",
        ["relative_air_mass", "pressure_pa"],
        fm.absolute_air_mass,
        s=textbook(lambda r, p: r * p / 101325),
        scale="mixed",
    ),
    Func(
        "extraterrestrial_irradiance",
        ["day_of_year", "solar_constant"],
        fm.extraterrestrial_irradiance,
        s=at100(fm.extraterrestrial_irradiance),
        scale="mixed",
    ),
    Func(
        "haurwitz_ghi",
        ["zenith"],
        fm.haurwitz_ghi,
        s=at100(fm.haurwitz_ghi),
        x=lambda *a: fm.np_textbook("haurwitz_ghi", *a),
        scale="mixed",
        mono="down",
    ),
    Func(
        "ineichen_perez",
        ["zenith", "air_mass", "linke_turbidity", "altitude", "dni_extra"],
        fm.ineichen_perez,
        s=ineichen_textbook,
        fields=["ghi", "dni", "dhi"],
        scale="mixed",
    ),
    Func(
        "clearness_index",
        ["ghi", "zenith", "dni_extra"],
        fm.clearness_index,
        s=textbook(lambda g, z, e: min(g / (e * max(mp.cos(rad(z)), mp.mpf("0.065"))), 1)),
        scale="mixed",
    ),
    Func(
        "erbs_diffuse_fraction",
        ["clearness_index"],
        fm.erbs_diffuse_fraction,
        s=at100(fm.erbs_diffuse_fraction),
        x=lambda *a: fm.np_textbook("erbs_diffuse_fraction", *a),
        scale="mixed",
    ),
    Func(
        "erbs",
        ["ghi", "zenith", "dni_extra"],
        fm.erbs,
        s=erbs_textbook,
        fields=["dni", "dhi"],
        scale="mixed",
    ),
    Func(
        "isotropic_sky_diffuse",
        ["surface_tilt", "dhi"],
        fm.isotropic_sky_diffuse,
        s=textbook(lambda t, d: d * (1 + mp.cos(rad(t))) / 2),
        x=lambda *a: fm.np_textbook("isotropic_sky_diffuse", *a),
        scale="mixed",
        floor=lambda _t, d: d,
    ),
    Func(
        "ground_diffuse",
        ["surface_tilt", "ghi", "albedo"],
        fm.ground_diffuse,
        s=textbook(lambda t, g, al: g * al * (1 - mp.cos(rad(t))) / 2),
        x=lambda *a: fm.np_textbook("ground_diffuse", *a),
        scale="mixed",
        floor=lambda _t, g, al: g * al,
    ),
    Func(
        "beam_component",
        ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "dni"],
        fm.beam_component,
        s=lambda t, sa, z, a, d: d * max(fm.cos_aoi_s(t, sa, z, a), 0),
        scale="mixed",
        smooth=lambda m, t, sa, z, a, d: d * fm.cos_angle_of_incidence(m, t, sa, z, a),
    ),
    Func(
        "hay_davies_sky_diffuse",
        [
            "surface_tilt",
            "surface_azimuth",
            "solar_zenith",
            "solar_azimuth",
            "dni",
            "dhi",
            "dni_extra",
        ],
        fm.hay_davies_sky_diffuse,
        s=hay_davies_textbook,
        scale="mixed",
        smooth=hay_davies_smooth,
    ),
    Func(
        "ashrae_iam",
        ["aoi", "b0"],
        fm.ashrae_iam,
        s=textbook(lambda t, b: max(1 - b * (1 / mp.cos(rad(t)) - 1), 0) if t < 90 else mp.mpf(0)),
        x=lambda *a: fm.np_textbook("ashrae_iam", *a),
        scale="mixed",
        mono="down",
    ),
    Func(
        "martin_ruiz_iam",
        ["aoi", "a_r"],
        fm.martin_ruiz_iam,
        s=textbook(
            lambda t, r: (1 - mp.exp(-mp.cos(rad(t)) / r)) / (1 - mp.exp(-1 / r)) if t < 90 else 0
        ),
        x=lambda *a: fm.np_textbook("martin_ruiz_iam", *a),
        scale="mixed",
        mono="down",
    ),
    Func(
        "physical_iam",
        ["aoi", "n", "extinction", "thickness"],
        fm.physical_iam,
        s=fm.physical_iam_s,
        scale="mixed",
        mono="down",
    ),
    Func(
        "sandia_module_temperature",
        ["poa_global", "temp_air", "wind_speed", "a", "b"],
        fm.sandia_module_temperature,
        s=at100(fm.sandia_module_temperature),
        scale="mixed",
    ),
    Func(
        "sandia_cell_temperature",
        ["poa_global", "temp_air", "wind_speed", "a", "b", "delta_t_cell"],
        fm.sandia_cell_temperature,
        s=at100(fm.sandia_cell_temperature),
        scale="mixed",
    ),
    Func(
        "faiman_temperature",
        ["poa_global", "temp_air", "wind_speed", "u0", "u1"],
        fm.faiman_temperature,
        s=at100(fm.faiman_temperature),
        x=lambda *a: fm.np_textbook("faiman_temperature", *a),
        scale="mixed",
    ),
    Func(
        "pvsyst_temperature",
        [
            "poa_global",
            "temp_air",
            "wind_speed",
            "u_c",
            "u_v",
            "module_efficiency",
            "alpha_absorption",
        ],
        fm.pvsyst_temperature,
        s=at100(fm.pvsyst_temperature),
        scale="mixed",
    ),
]


# ---- grids ---------------------------------------------------------------------------------

JULIAN_CASES = [
    (2000, 1, 1.5),
    (1999, 1, 1.0),
    (1987, 1, 27.0),
    (1987, 6, 19.5),
    (1988, 1, 27.0),
    (1988, 6, 19.5),
    (1900, 1, 1.0),
    (1600, 1, 1.0),
    (1600, 12, 31.0),
    (837, 4, 10.3),
    (-123, 12, 31.0),
    (-122, 1, 1.0),
    (-1000, 7, 12.5),
    (-1000, 2, 29.0),
    (-1999, 1, 1.0),
    (-2000, 1, 1.0),
    (1582, 10, 15.0),
    (1582, 10, 4.0),
    (1582, 10, 14.999),
    (1582, 2, 1.0),
    (2003, 10, 17.0 + 70230.0 / 86400.0),
    (6000, 12, 31.99),
    (2024, 2, 29.25),
    (1970, 1, 1.0),
    (1, 1, 1.0),
    (0, 3, 1.0),
    (-1, 2, 28.75),
    (4000, 3, 1.0),
]
UNIX = [0.0, 946728000.0, 1066591830.0, -1e10, 1e10, 1.7e9 + 0.25, -2208988800.0, 86399.999]


def instants() -> list:
    """(year, month, day, delta_t) of the solar position rows."""
    return [
        (2003, 10, 17.0 + 70230.0 / 86400.0, 67.0),
        (2000, 1, 1.5, 63.8),
        (2024, 6, 21.5, 69.2),
        (2024, 12, 21.75, 69.2),
        (1980, 3, 20.25, 51.0),
        (1850, 9, 1.0, 7.0),
        (1200, 5, 5.5, 730.0),
        (-1500, 7, 7.0, 35000.0 / 10.0),
        (-2000, 1, 1.0, 8000.0),
        (2100, 8, 15.4, 200.0),
        (3500, 1, 1.0, -2.5),
        (6000, 12, 31.0, 0.0),
        (2050, 3, 20.5, 93.0),
        (1999, 8, 11.46, 64.0),
    ]


SITES = [
    (39.742476, -105.1786, 1830.14, 820.0, 11.0, 0.5667),
    (0.0, 0.0, 0.0, 1013.25, 15.0, 0.5667),
    (-33.9, 18.4, 100.0, 1000.0, 20.0, 0.5667),
    (78.2, 15.6, 50.0, 1005.0, -10.0, 0.5667),
    (-16.5, -68.15, 3640.0, 650.0, 5.0, 0.0),
    (89.99, 179.5, -400.0, 1060.0, -40.0, 1.0),
]

# ---- the generator -------------------------------------------------------------------------


class Typ:
    """The number type of one fixture file."""

    def __init__(self, *, f32: bool) -> None:
        """f32 or f64."""
        self.f32 = f32
        self.backend = fm.F32 if f32 else fm.F64
        self.dtype = np.float32 if f32 else np.float64
        info = np.finfo(self.dtype)
        self.eps, self.max, self.tiny = float(info.eps), float(info.max), float(info.tiny)

    def r(self, v: float) -> float:
        """Return the input rounded to the type, as an exact float64."""
        return float(self.dtype(v))


def text(v: float | None) -> str:
    """Return a fixture number field."""
    return "-" if v is None else repr(float(v))


@dataclass
class Row:
    """One fixture row before the tolerance factor is known."""

    function: str
    variant: str
    args: list
    error: str = "-"
    o: object = None
    scale: object = None
    k: int | None = None
    x: float | None = None
    mono: str = "-"
    group: tuple | None = None


class Gen:
    """The rows of one fixture file."""

    def __init__(self, typ: Typ) -> None:
        """Start an empty file."""
        self.typ = typ
        self.rows: list[Row] = []
        self.s_diff = mp.mpf(0)
        self.s_rows = 0
        self.x_spa = 0.0
        self.mirror_err: dict = {}
        self.dropped = 0
        self.x_dropped = 0
        self.jd_slope: dict = {}

    def add(self, row: Row) -> None:
        """Append a row."""
        self.rows.append(row)

    def s_check(self, name: str, o: object, s: object, scale: object) -> None:
        """Stop when routes O and S differ."""
        if s is None:
            return
        d = abs(o - s) / max(abs(o), abs(scale), mp.mpf(10) ** -20)
        if d > S_TOL:
            msg = f"{name}: routes O and S differ: {o} {s}"
            raise SystemExit(msg)
        self.s_diff = max(self.s_diff, d)
        self.s_rows += 1

    def bad_rows(self, f: Func, variant: str, defaults: list, prefix: Sequence = ()) -> None:
        """InvalidInput rows: each argument in order, the others at their defaults."""
        for i, an in enumerate(f.args):
            for bv in RULES[an].bad():
                a = [self.typ.r(v) for v in defaults]
                a[i] = bv
                self.add(
                    Row(
                        f.name,
                        variant,
                        list(prefix) + a,
                        error=f"InvalidInput:{RUST_NAME.get(an, an)}",
                    )
                )

    def scale_of(self, f: Func, fld: str | None, am: list, o: object, call: Callable) -> object:
        """Return the scale of a row: |o|, |o| + sum |a do/da|, or max(|o|, floor)."""
        if isinstance(f.scale, dict):
            sc = max(abs(o), mp.mpf(f.scale[fld]))
            if f.jd_term:
                sc += abs(am[0] * self.jd_slope[fld])
            return sc
        sc = abs(o)
        if f.floor is not None:
            sc += self.typ.eps * abs(f.floor(*am))
        if f.scale == "rel":
            return sc
        for i in range(len(am)):
            if am[i] == 0:
                continue

            def fi(t: object, i: int = i) -> object:
                aa = list(am)
                aa[i] = t
                return call(aa)

            with contextlib.suppress(fm.NoValueError):
                sc += abs(am[i] * mp.diff(fi, am[i]))
        return sc

    def forward(
        self,
        f: Func,
        args: list,
        prefix: Sequence = (),
        variant_text: str | None = None,
        group: tuple | None = None,
    ) -> None:
        """Return the rows (one per field) of one call at the inputs rounded to the type."""
        typ = self.typ
        ar = [typ.r(v) for v in args]
        for an, v in zip(f.args, ar, strict=True):
            if not RULES[an].ok(v):
                self.add(
                    Row(
                        f.name,
                        variant_text or (f.fields or ["-"])[0],
                        list(prefix) + ar,
                        error=f"InvalidInput:{RUST_NAME.get(an, an)}",
                    )
                )
                return
        am = [mp.mpf(v) for v in ar]
        if f.jd_term:
            h = mp.mpf(10) ** -20
            up = f.o(fm.MP, am[0] + h, *am[1:])
            down = f.o(fm.MP, am[0] - h, *am[1:])
            self.jd_slope = {k: (up[k] - down[k]) / (2 * h) for k in up}
        try:
            res = f.o(fm.MP, *am)
        except fm.NoValueError:
            self.add(
                Row(
                    f.name,
                    variant_text or (f.fields or ["-"])[0],
                    list(prefix) + ar,
                    error="NoValue",
                )
            )
            return
        sres = f.s(*am) if f.s is not None else None
        mres = f.o(typ.backend, *[typ.backend.c(v) for v in ar])
        xres = f.x(*ar) if f.x is not None else None
        for fld in f.fields or [None]:

            def pick(r: object, fld: str | None = fld) -> object:
                return r if fld is None or r is None else r[fld]

            o = pick(res)
            if o != 0 and abs(o) < typ.tiny:
                self.dropped += 1
                continue
            g = f.smooth or f.o
            sc = self.scale_of(f, fld, am, o, lambda aa, pick=pick, g=g: pick(g(fm.MP, *aa)))
            self.s_check(f"{f.name} {fld} {ar}", o, pick(sres), sc)
            self.measure(f, fld, ar, (o, sc, pick(mres)))
            self.add(
                Row(
                    f.name,
                    variant_text or fld or "-",
                    list(prefix) + ar,
                    o=o,
                    scale=sc,
                    x=self.x_value(f, o, sc, pick(xres)),
                    group=group,
                )
            )

    def measure(self, f: Func, fld: str | None, ar: list, vals: tuple) -> None:
        """Return the error of the float mirror in units of eps * scale; vals = (o, sc, mv)."""
        o, sc, mv = vals
        if not np.isfinite(mv):
            msg = f"{f.name} {fld} {ar}: the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        unit = self.typ.eps * float(sc)
        if unit == 0 and mv != 0:
            msg = f"{f.name} {fld} {ar}: scale 0, but the mirror gives {mv}"
            raise SystemExit(msg)
        e = abs(float(mp.mpf(float(mv)) - o)) / unit if unit > 0 else 0.0
        key = (f.name, fld or "-")
        self.mirror_err[key] = max(self.mirror_err.get(key, 0.0), e)

    def x_value(self, f: Func, o: object, sc: object, xv: object) -> float | None:
        """Return the route X value, or None when there is none or it is too far from o."""
        if xv is None:
            return None
        if f.f64_only and f.name.startswith(("spa_", "solar_")):
            d = abs(float(xv) - float(o))
            self.x_spa = max(self.x_spa, d)
            if d > X_TOL_SPA:
                msg = f"{f.name}: route X (fluids) differs from route O by {d}"
                raise SystemExit(msg)
            return float(xv)
        if np.isfinite(xv) and abs(xv - float(o)) <= 1e-6 * float(sc):
            return float(xv)
        self.x_dropped += 1
        return None

    # ---- function groups ------------------------------------------------------------------

    def run(self) -> None:
        """Every row of the file."""
        if not self.typ.f32:
            self.time_rows()
            self.spa_rows()
        self.generic_rows()
        self.finish()

    def time_rows(self) -> None:
        """julian_day and unix_to_julian_day."""
        jd = Func("julian_day", ["day"], lambda *_: None, f64_only=True)
        for y, mo, d in JULIAN_CASES:
            o = fm.julian_day(fm.MP, y, mo, mp.mpf(d))
            self.s_check(f"julian_day {y} {mo} {d}", o, fm.julian_day_s(y, mo, d), o)
            self.measure(
                jd, None, [y, mo, d], (o, abs(o), fm.julian_day(fm.F64, y, mo, fm.F64.c(d)))
            )
            self.add(Row("julian_day", f"{y}/{mo}", [d], o=o, scale=abs(o)))
        for bad in RULES["day"].bad():
            self.add(Row("julian_day", "2000/1", [bad], error="InvalidInput:day"))
        for v in ["-2001/1", "6001/1"]:
            self.add(Row("julian_day", v, [1.0], error="InvalidInput:year"))
        for v in ["2000/0", "2000/13"]:
            self.add(Row("julian_day", v, [1.0], error="InvalidInput:month"))
        f = FUNCS[0]
        for s in UNIX:
            self.forward(f, [s], group=("unix",))
        self.bad_rows(f, "-", [0.0])

    def spa_rows(self) -> None:
        """spa_geocentric, spa_topocentric and solar_position."""
        geo = Func(
            "spa_geocentric",
            ["jd", "delta_t"],
            fm.spa_geocentric,
            s=lambda j, t: fm.spa_geocentric(fm.MP, j, t, reverse=True),
            x=fm.fluids_geocentric,
            fields=fm.GEO_FIELDS,
            scale=GEO_FLOOR,
            f64_only=True,
            jd_term=True,
        )
        topo = Func(
            "spa_topocentric",
            GEO_IN + SITE,
            lambda m, *a: fm.spa_topocentric(m, a[:4], a[4:]),
            s=lambda *a: fm.spa_topocentric_s(a[:4], a[4:]),
            x=lambda *a: fm.fluids_topocentric(a[:4], a[4:]),
            fields=fm.TOPO_FIELDS,
            scale=TOPO_FLOOR,
            f64_only=True,
        )
        pos = Func(
            "solar_position",
            ["jd", "delta_t", *SITE],
            solar_position_o,
            s=solar_position_s,
            x=solar_position_x,
            fields=fm.TOPO_FIELDS,
            scale=TOPO_FLOOR,
            f64_only=True,
            jd_term=True,
        )
        for i, (y, mo, d, dt) in enumerate(instants()):
            jd = float(fm.julian_day(fm.MP, y, mo, mp.mpf(d)))
            self.forward(geo, [jd, dt])
            g = fm.spa_geocentric(fm.MP, mp.mpf(jd), mp.mpf(dt))
            gin = [float(g[k]) for k in GEO_IN]
            for j, site in enumerate(SITES):
                if (i + j) % 2 == 0 or j == 0:
                    self.forward(topo, gin + list(site))
                if (i + 2 * j) % 3 == 0 or j == 0:
                    self.forward(pos, [jd, dt, *site])
        self.bad_rows(geo, "declination", [2451545.0, 67.0])
        self.bad_rows(topo, "zenith", [RULES[a].default for a in GEO_IN + SITE])
        self.bad_rows(pos, "zenith", [2451545.0, 67.0] + [RULES[a].default for a in SITE])

    def generic_rows(self) -> None:
        """Return the functions of f32 and f64."""
        by = {f.name: f for f in FUNCS}
        self.air_mass_rows(by)
        self.clear_sky_rows(by)
        self.decomposition_rows(by)
        self.transposition_rows(by)
        self.iam_rows(by)
        self.cell_rows(by)
        self.generic_bad_rows()

    def air_mass_rows(self, by: dict) -> None:
        """Return the angle of incidence and air mass rows."""
        for t in [0.0, 1e-6, 20.0, 45.0, 90.0, 135.0, 180.0]:
            for sa in [180.0, 90.0]:
                for z in [0.0, 1e-6, 30.0, 60.0, 89.9999, 90.0, 120.0, 180.0]:
                    for az in [0.0, 135.0, 180.0, 270.0, 359.0]:
                        self.forward(by["cos_angle_of_incidence"], [t, sa, z, az])
        for z in [
            0.0,
            1e-6,
            10.0,
            30.0,
            45.0,
            60.0,
            70.0,
            80.0,
            85.0,
            88.0,
            89.0,
            89.9,
            90.0,
            90.5,
            120.0,
        ]:
            self.forward(by["relative_air_mass"], [z], group=("am",))
            self.forward(by["haurwitz_ghi"], [z], group=("hz",))
        for r in [1.0, 1.5, 5.0, 38.0]:
            for p in [101325.0, 80000.0, 50000.0, 100000.5]:
                self.forward(by["absolute_air_mass"], [r, p])

    def clear_sky_rows(self, by: dict) -> None:
        """Return the extraterrestrial and clear-sky rows."""
        for d in [1.0, 1.5, 32.0, 91.25, 172.0, 182.5, 266.0, 355.0, 365.0, 366.0, 366.99]:
            for sc in [1361.0, 1366.1]:
                self.forward(by["extraterrestrial_irradiance"], [d, sc])
        for z in [0.0, 30.0, 60.0, 85.0, 89.5, 90.0, 95.0]:
            am = 40.0 if z >= 90 else float(fm.relative_air_mass(fm.MP, mp.mpf(z)))
            for tl in [1.0, 2.0, 3.5, 6.0]:
                for h in [0.0, 1500.0, 4000.0]:
                    self.forward(by["ineichen_perez"], [z, am, tl, h, 1367.0])

    def decomposition_rows(self, by: dict) -> None:
        """Return the clearness index and Erbs rows."""
        for g in [0.0, 50.0, 500.0, 1000.0, 1400.0]:
            for z in [0.0, 45.0, 80.0, 86.0, 89.0, 95.0, 180.0]:
                for e in [1367.0, 1321.0]:
                    self.forward(by["clearness_index"], [g, z, e])
        for kt in [0.0, 0.1, 0.2199, 0.2201, 0.3, 0.5, 0.7, 0.7999, 0.8001, 0.9, 1.0]:
            self.forward(by["erbs_diffuse_fraction"], [kt])
        for g in [10.0, 200.0, 600.0, 900.0, 1200.0]:
            for z in [0.0, 30.0, 60.0, 80.0, 86.9, 87.0, 89.0, 95.0]:
                self.forward(by["erbs"], [g, z, 1367.0])

    def transposition_rows(self, by: dict) -> None:
        """Return the sky diffuse, ground diffuse and beam rows."""
        tilts = [0.0, 1e-6, 10.0, 30.0, 90.0, 150.0, 179.9999, 180.0]
        for t in tilts:
            for d in [0.0, 100.0, 500.0]:
                self.forward(by["isotropic_sky_diffuse"], [t, d])
            for g in [0.0, 800.0]:
                for al in [0.2, 0.9]:
                    self.forward(by["ground_diffuse"], [t, g, al])
        for t in [0.0, 30.0, 90.0]:
            for z in [0.0, 30.0, 60.0, 85.0, 95.0]:
                for az in [90.0, 180.0, 270.0]:
                    for dni in [0.0, 800.0]:
                        self.forward(by["beam_component"], [t, 180.0, z, az, dni])
        self.hay_davies_rows(by)

    def hay_davies_rows(self, by: dict) -> None:
        """Return the Hay and Davies sky diffuse rows."""
        for t in [0.0, 1e-6, 30.0, 90.0]:
            for z in [10.0, 60.0, 89.5, 95.0]:
                for az in [120.0, 200.0]:
                    for dni in [0.0, 300.0, 900.0]:
                        self.forward(
                            by["hay_davies_sky_diffuse"], [t, 180.0, z, az, dni, 100.0, 1367.0]
                        )

    def iam_rows(self, by: dict) -> None:
        """Return the incidence angle modifier rows."""
        aois = [
            0.0,
            1e-6,
            1e-3,
            1.0,
            10.0,
            30.0,
            45.0,
            60.0,
            75.0,
            85.0,
            89.0,
            89.9,
            89.9999,
            90.0,
            120.0,
        ]
        for b0 in [0.05, 0.1]:
            for a in aois:
                self.forward(by["ashrae_iam"], [a, b0], group=("ashrae", b0))
        for ar in [0.16, 0.05, 0.3]:
            for a in aois:
                self.forward(by["martin_ruiz_iam"], [a, ar], group=("mr", ar))
        for n, k in [(1.526, 4.0), (1.3, 0.0), (1.526, 0.0), (1.0, 4.0)]:
            for a in aois:
                self.forward(by["physical_iam"], [a, n, k, 0.002], group=("phys", n, k))

    def cell_rows(self, by: dict) -> None:
        """Return the cell temperature functions."""
        for poa in [0.0, 200.0, 800.0, 1100.0]:
            for ta in [-20.0, 0.0, 25.0, 45.0]:
                for ws in [0.0, 1.0, 5.0, 15.0]:
                    for a, b in [(-3.47, -0.0594), (-2.98, -0.0471)]:
                        self.forward(by["sandia_module_temperature"], [poa, ta, ws, a, b])
                    self.forward(by["sandia_cell_temperature"], [poa, ta, ws, -3.56, -0.075, 3.0])
                    self.forward(by["faiman_temperature"], [poa, ta, ws, 25.0, 6.84])
                    self.forward(by["pvsyst_temperature"], [poa, ta, ws, 29.0, 0.0, 0.1, 0.9])
                    self.forward(by["pvsyst_temperature"], [poa, ta, ws, 15.0, 0.5, 0.2, 0.85])

    def generic_bad_rows(self) -> None:
        """Return the input error rows of the functions of f32 and f64."""
        for f in FUNCS[1:]:
            variant = (f.fields or ["-"])[0]
            self.bad_rows(f, variant, [RULES[a].default for a in f.args])

    def finish(self) -> None:
        """Return the tolerance factors and the monotonic groups."""
        fields = [*fm.GEO_FIELDS, *fm.TOPO_FIELDS, "ghi", "dni", "dhi"]
        for row in self.rows:
            if row.o is not None and row.k is None:
                e = self.mirror_err[(row.function, row.variant if row.variant in fields else "-")]
                k = 16
                while k < 4 * e:
                    k *= 2
                row.k = k
        groups: dict = {}
        for row in self.rows:
            if row.group is not None and row.o is not None:
                groups.setdefault(row.group, []).append(row)
        mono = {f.name: f.mono for f in FUNCS}
        for rs in groups.values():
            vals = [row.o for row in rs]
            way = mono.get(rs[0].function)
            up = all(b >= a for a, b in itertools.pairwise(vals)) and vals[-1] > vals[0]
            down = all(b <= a for a, b in itertools.pairwise(vals)) and vals[-1] < vals[0]
            if len(vals) >= 3 and ((way == "up" and up) or (way == "down" and down)):
                for row in rs:
                    row.mono = way


def solar_position_o(m: fm.Backend, jd: object, dt: object, *site: object) -> dict:
    """Route O (and the mirror) of solar_position: the two parts of the SPA in sequence."""
    g = fm.spa_geocentric(m, jd, dt)
    return fm.spa_topocentric(m, [g[k] for k in GEO_IN], site)


def solar_position_s(jd: object, dt: object, *site: object) -> dict:
    """Route S of solar_position."""
    g = fm.spa_geocentric(fm.MP, jd, dt, reverse=True)
    return fm.spa_topocentric_s([g[k] for k in GEO_IN], site)


def solar_position_x(jd: float, dt: float, *site: float) -> dict:
    """Route X of solar_position: the fluids functions in sequence."""
    g = fm.fluids_geocentric(jd, dt)
    return fm.fluids_topocentric([g[k] for k in GEO_IN], site)


# ---- output --------------------------------------------------------------------------------


def header(typ: Typ, gen: Gen, n_rows: int, date: str) -> list:
    """Return the comment lines of a fixture file."""
    worst: dict = {}
    for (name, variant), e in gen.mirror_err.items():
        if e > worst.get(name, (0, None))[0]:
            worst[name] = (e, variant)
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
            f"python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; fluids {fluids.__version__}; "
            f"date {date}"
        ),
        f"# file: {'f32' if typ.f32 else 'f64'} values of the functions of the plan; {n_rows} rows",
        (
            "# eps = 2^-52 (f64 file) or 2^-23 (f32 file); the inputs of the f32 file are "
            "rounded to f32 and "
            "the oracle is computed at the rounded inputs; an oracle value is the nearest "
            "binary64 value; "
            "route O: mpmath at 70 digits"
        ),
        (
            "# columns: function variant a1 .. a10: variant is '-', the field of a struct result "
            "(spa_geocentric, spa_topocentric, solar_position, ineichen_perez, erbs) or "
            "year/month "
            "(julian_day); a1 .. a10 are the numeric arguments in the order of the signature "
            "('-': none)"
        ),
        (
            "# error: '-' (a value), NoValue (Error::NoValue) or InvalidInput:<name> "
            "(Error::InvalidInput "
            "with that name); o: the oracle value ('-' for an error row); o_dec: 30 digits"
        ),
        (
            "# route O check: |y - o| <= k * eps * scale. scale: |o| (julian_day); "
            "max(|o|, floor) for the "
            "solar position fields (floor: 360 for longitudes, sidereal time, right ascension, "
            "hour angle "
            "and azimuth; 90 for declination, obliquity, elevation and zenith; 1 for the "
            "radius vector; "
            "0.01 for the nutation; 0.001 for the heliocentric latitude; 20 for the equation "
            "of time); "
            "else |o| + sum of |a * d o / d a| over the arguments a (the rounding of an input)"
        ),
        (
            "# k: the smallest power of two >= 4 * (largest error of the float mirror of the "
            "stated method in "
            "this type, tools/oracle/formulas.py, in units of eps * scale) per function and "
            "variant, at "
            "least 16"
        ),
        (
            "# x (route X): solar position: the values of the functions of fluids.optional.spa "
            "(MIT; "
            f"called, source not read), all within {X_TOL_SPA} of o; other functions: numpy "
            "float64 of "
            "the textbook form, dropped when farther than 1e-6 * scale from o; '-': none. Check "
            "|y - x| <= k * eps * scale + |x - o|"
        ),
        (
            "# mono (route P): up or down when the oracle rises or falls over the value rows of "
            "the group "
            "(the function, in file order, the other arguments fixed); check: no step the "
            "other way larger "
            "than 2 * k * eps * scale"
        ),
        (
            f"# largest relative difference of routes O and S: {mp.nstr(gen.s_diff, 3)} over "
            f"{gen.s_rows} "
            f"rows; largest difference of route X (fluids) and route O of the solar position: "
            f"{gen.x_spa:.3g}"
        ),
        (
            "# largest error of the float mirror per function (units of eps * scale; variant): "
            + ", ".join(f"{n} {e:.1f} ({v})" for n, (e, v) in sorted(worst.items()))
        ),
        (
            "# rows not written: value below the smallest normal value of the type: "
            f"{gen.dropped}; "
            f"x values dropped: {gen.x_dropped}"
        ),
    ]


def write(typ: Typ, date: str) -> tuple:
    """Write one fixture file; returns its name and row count."""
    gen = Gen(typ)
    gen.run()
    out = []
    for row in gen.rows:
        o = row.o
        a = row.args + [None] * (NARGS - len(row.args))
        out.append(
            "\t".join(
                [
                    row.function,
                    row.variant,
                    *[text(v) for v in a],
                    row.error,
                    "-" if o is None else repr(float(o)),
                    "-" if o is None else mp.nstr(o, 30),
                    "-" if o is None else repr(float(row.scale)),
                    "-" if o is None else str(row.k),
                    text(row.x),
                    row.mono,
                ]
            )
        )
    name = "values_f32.tsv" if typ.f32 else "values.tsv"
    lines = [*header(typ, gen, len(out), date), "\t".join(COLUMNS), *out]
    (FIX / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(
        f"{name}: {len(out)} rows; O-S {mp.nstr(gen.s_diff, 3)}; X(spa) {gen.x_spa:.3g}; "
        f"dropped {gen.dropped}; x dropped {gen.x_dropped}"
    )
    return name, len(out)


def rust_number(v: float) -> str:
    """Return a float literal with digit groups of three (clippy unreadable_literal)."""
    s = repr(float(v))
    if "e" in s:
        msg = f"no exponent form expected: {s}"
        raise SystemExit(msg)
    sign = "-" if s.startswith("-") else ""
    whole, frac = s.lstrip("-").split(".")
    if abs(float(v)) in PI_LIKE:
        # clippy approx_constant: write the value as an exact quotient (one rounding, the
        # same f64 as the literal).
        digits = len(frac)
        return f"{sign}{whole}{frac}.0 / 1{'0' * digits}.0"
    if len(whole) > 4 or len(frac) > 4:  # group both parts (clippy inconsistent_digit_grouping)
        whole = f"{int(whole):_}"
        frac = "_".join(frac[i : i + 3] for i in range(0, len(frac), 3))
    return f"{sign}{whole}.{frac}"


PI_LIKE = {3.14, 3.142, 3.1416, 3.14159}
RUSTFMT_ARRAY_WIDTH = 60


def write_terms() -> None:
    """src/generated/spa_terms.rs from tools/oracle/spa_terms.py."""
    lines = [
        "//! The periodic terms of the solar position algorithm (generated; do not edit).",
        "//!",
        "//! Written by `tools/oracle/gen_fixtures.py` from `tools/oracle/spa_terms.py`. Each row",
        "//! `[a, b, c]` is the term `a cos(b + c JME)` (units of 1e-8 rad or 1e-8 AU). A nutation",
        "//! row is `[y0, y1, y2, y3, y4, a, b, c, d]` (units of 0.0001 arcsecond).",
        "",
    ]

    def table(name: str, groups: Sequence) -> None:
        lines.append(f"/// The terms of `{name[0]}` by power of JME (index 0 is the power 0).")
        lines.append(f"pub(crate) static {name}: [&[[f64; 3]]; {len(groups)}] = [")
        for g in groups:
            rows = [f"[{rust_number(a)}, {rust_number(b)}, {rust_number(c)}]" for a, b, c in g]
            one = "&[" + ", ".join(rows) + "]"
            if len(one) <= RUSTFMT_ARRAY_WIDTH:  # the form of rustfmt: the file is fmt-clean
                lines.append(f"    {one},")
            else:
                lines.append("    &[")
                lines.extend(f"        {r}," for r in rows)
                lines.append("    ],")
        lines.append("];")
        lines.append("")

    table("L_TERMS", terms.L_TERMS)
    table("B_TERMS", terms.B_TERMS)
    table("R_TERMS", terms.R_TERMS)
    lines.append("/// The 63 rows of the nutation in longitude and obliquity.")
    lines.append(f"pub(crate) static NUTATION: [[f64; 9]; {len(terms.NUTATION)}] = [")
    lines.extend("    [" + ", ".join(rust_number(v) for v in row) + "]," for row in terms.NUTATION)
    lines.append("];")
    GENERATED.parent.mkdir(parents=True, exist_ok=True)
    GENERATED.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Write every output file."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    args = p.parse_args()
    FIX.mkdir(parents=True, exist_ok=True)
    write_terms()
    files = [write(Typ(f32=False), args.date), write(Typ(f32=True), args.date)]
    sources = [
        "tools/oracle/formulas.py",
        "tools/oracle/spa_terms.py",
        "tools/oracle/gen_fixtures.py",
        "src/generated/spa_terms.rs",
    ]
    m = [
        (
            "# sha256 of each fixture file, of the generator sources and of the generated "
            "Rust file; "
            "rows = data rows (0 for a source file). Written by tools/oracle/gen_fixtures.py; "
            "checked by tools/check_fixtures.py."
        )
    ]
    m.extend(
        f"{hashlib.sha256((FIX / name).read_bytes()).hexdigest()}  {n}  tests/fixtures/{name}"
        for name, n in files
    )
    m.extend(f"{hashlib.sha256((ROOT / s).read_bytes()).hexdigest()}  0  {s}" for s in sources)
    (FIX / "MANIFEST").write_text("\n".join(m) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
