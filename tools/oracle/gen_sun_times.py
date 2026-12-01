"""Generate independent SPA sun-time references; no crate code is called."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys
from typing import TYPE_CHECKING, Protocol

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")
fluids = importlib.import_module("fluids")
spa = importlib.import_module("fluids.optional.spa")
mp = fm.mp
ROOT = pathlib.Path(__file__).resolve().parents[2]
SITES = [(39.742476, -105.1786, 1830.14, 820, 11, 0.5667),
         (0, 0, 0, 1013.25, 15, 0.5667), (-33.9, 18.4, 100, 1000, 20, 0.5667),
         (78.2, 15.6, 50, 1005, -10, 0.5667), (-16.5, -68.15, 3640, 650, 5, 0),
         (89.99, 179.5, -400, 1060, -40, 1)]
DATES = [(2024, 3, 20), (2024, 6, 21), (2024, 9, 22), (2024, 12, 21),
         (1582, 10, 4), (1582, 10, 15), (-2000, 1, 2), (-2000, 6, 21),
         (-2000, 12, 21), (6000, 3, 20), (6000, 6, 21), (6000, 12, 31)]


class Backend(Protocol):
    """Numeric operations whose scalar type is selected at runtime by the oracle."""

    def __getattr__(self, name: str) -> Callable:
        """Return a backend operation on its native scalar type."""
        ...


def signed(m: Backend, angle: float) -> float:
    """Reduce a difference to [-180, 180)."""
    return angle - m.c(360) * m.floor((angle + m.c(180)) / m.c(360))


def events(m: Backend, args: list) -> list:
    """Route O or float mirror of the three-day SPA rise/set procedure."""
    jd, dt, lat, lon, *_ = [m.c(x) for x in args]
    nu = fm.spa_geocentric(m, jd, dt)["apparent_sidereal_time"]
    samples = [fm.spa_geocentric(m, jd + m.c(i), m.c(0)) for i in (-1, 0, 1)]
    previous, current, following = samples
    phi, dec = m.rad(lat), m.rad(current["declination"])
    horizon = m.c("-0.8333")
    arg = (m.sin(m.rad(horizon)) - m.sin(phi) * m.sin(dec)) / (m.cos(phi) * m.cos(dec))
    if abs(arg) >= 1:
        return []
    h0 = m.deg(m.acos(arg))
    m0 = (current["right_ascension"] - lon - nu) / m.c(360)
    result = []
    for index, estimate in enumerate((m0, m0 - h0 / m.c(360), m0 + h0 / m.c(360))):
        fraction = estimate - m.floor(estimate)
        n = fraction + dt / m.c(86400)
        interpolated = []
        for field in ("right_ascension", "declination"):
            a = signed(m, current[field] - previous[field])
            b = signed(m, following[field] - current[field])
            interpolated.append(current[field] + n * (a + b + n * (b - a)) / m.c(2))
        alpha, declination = interpolated
        d = m.rad(declination)
        h = signed(m, nu + m.c("360.985647") * fraction + lon - alpha)
        altitude = m.deg(m.asin(m.sin(phi) * m.sin(d) + m.cos(phi) * m.cos(d) * m.cos(m.rad(h))))
        correction = (-h / m.c(360) if index == 0 else
                      (altitude - horizon) / (m.c(360) * m.cos(d) * m.cos(phi) * m.sin(m.rad(h))))
        result.append(fraction + correction)
    return result


def altitude_residual(args: list, fractions: list) -> float:
    """Route S: direct vector topocentric elevation at the two interpolated events."""
    jd, dt, *site = map(mp.mpf, args)
    residuals = []
    for fraction in fractions[1:]:
        geo = fm.spa_geocentric(fm.MP, jd + fraction, dt, reverse=True)
        coordinates = [geo[k] for k in ("right_ascension", "declination", "radius_vector",
                                        "apparent_sidereal_time")]
        top = fm.spa_topocentric_s(coordinates, site)
        residuals.append(abs(top["elevation_uncorrected"] + mp.mpf("0.8333")))
    return float(max(residuals))


def write(date: str) -> None:
    """Write per-field rows and C8 bounds set solely by the float mirror."""
    rows, largest, residual, worst = [], 0.0, 0.0, []
    for calendar in DATES:
        jd = float(fm.julian_day(fm.MP, *calendar))
        dt = 69.0 if calendar[0] == 2024 else 0.0
        for site in SITES:
            args = [jd, dt, *site]
            oracle, mirror = events(fm.MP, args), events(fm.F64, args)
            if not oracle:
                rows.append((args, "-", "NoValue", None, None))
                continue
            start = (jd - 2440587.5) * 86400
            external = spa.transit_sunrise_sunset(start, site[0], site[1], dt)
            measured = altitude_residual(args, oracle)
            if measured > residual:
                residual, worst = measured, args
            for field, o, y, timestamp in zip(
                    ("transit", "sunrise", "sunset"), oracle, mirror, external, strict=True):
                largest = max(largest, abs(float(y) - float(o)) / np.finfo(float).eps)
                x = (timestamp - start) / 86400
                # Compare the same UT cycle as the reduced SPA event estimates.
                x += round(float(o) - x)
                rows.append((args, field, "-", o, x))
    valid = [2451544.5, 69.0, *SITES[0]]
    invalid = [
        ("jd_0h_ut", [float("nan"), float("inf"), 990557.0, 3912881.5,
                      2451545.0, 2451544.5000000005]),
        ("delta_t", [float("nan"), -8001, 8001]), ("latitude", [91]), ("longitude", [181]),
        ("elevation", [-6500001]), ("pressure", [0, 5001]), ("temperature", [-274]),
        ("atmospheric_refraction", [6]),
    ]
    for index, (name, values) in enumerate(invalid):
        for value in values:
            args = valid.copy()
            args[index] = value
            rows.append((args, "-", f"InvalidInput:{name}", None, None))
    k = 2 ** math.ceil(math.log2(max(16, 4 * largest)))
    version = platform.python_version()
    lines = [(f"# generator: tools/oracle/gen_sun_times.py 1.1; python {version}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; "
             f"fluids {fluids.__version__}; date {date}"),
             "# route O: mpmath at 70 digits; C8: |y-o| <= k eps scale; eps=2^-52; scale=1",
             f"# k={k}: power of two >= max(16, 4 * mirror error); error={largest:.6g}",
             f"# route S: vector topocentric uncorrected altitude; max residual={residual:.9g} deg",
             f"# route S worst arguments: {worst}; required 0.001 deg is NOT met",
             "# route X: fluids SPA values only; fractions aligned to the oracle UT cycle",
             "# columns match values.tsv; o_dec has 30 digits; mono is unused",
             "\t".join(["function", "variant", *[f"a{i}" for i in range(1, 11)],
                         "error", "o", "o_dec", "scale", "k", "x", "mono"])]
    for args, field, error, o, x in rows:
        lines.append("\t".join(["sun_rise_transit_set", field, *map(str, args), "-", "-", error,
                                "-" if o is None else repr(float(o)),
                                "-" if o is None else mp.nstr(o, 30), "1", str(k),
                                "-" if x is None else repr(float(x)), "-"]))
    path = ROOT / "tests" / "data" / "sun_times.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Accept the explicit generation date required by the fixture header."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    write(parser.parse_args().date)


if __name__ == "__main__":
    main()
