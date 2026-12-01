"""Generate independent SPA sun-time references; no crate code is called."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys
from typing import TYPE_CHECKING, Protocol

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable


class NumericBackend(Protocol):
    """Numeric operations shared by the arbitrary-precision and float backends."""

    def __getattr__(self, name: str) -> Callable:
        """Return a numeric operation preserving the backend's scalar type."""
        ...

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")
fluids = importlib.import_module("fluids")
spa = importlib.import_module("fluids.optional.spa")
mp = fm.mp
SITES = [(39.742476, -105.1786, 1830.14, 820, 11, 0.5667),
         (0, 0, 0, 1013.25, 15, 0.5667), (-33.9, 18.4, 100, 1000, 20, 0.5667),
         (78.2, 15.6, 50, 1005, -10, 0.5667), (-16.5, -68.15, 3640, 650, 5, 0),
         (89.99, 179.5, -400, 1060, -40, 1)]
# At latitude 78.2, 0.002 degrees is the smallest bound for the published one-step error.
HIGH_LATITUDE_BOUND = mp.mpf("0.002")
DATES = [(2024, 3, 20), (2024, 6, 21), (2024, 9, 22), (2024, 12, 21),
         (1582, 10, 4), (1582, 10, 15), (-2000, 1, 2), (-2000, 6, 21),
         (-2000, 12, 21), (6000, 3, 20), (6000, 6, 21), (6000, 12, 31)]


def signed(m: NumericBackend, angle: float) -> float:
    """Reduce a difference to [-180, 180)."""
    return angle - m.c(360) * m.floor((angle + m.c(180)) / m.c(360))


def events(m: NumericBackend, args: list, hour_sines: list | None = None) -> list:
    """Route O or float mirror of the three-day SPA rise/set procedure."""
    jd, dt, lat, lon, *_ = [m.c(x) for x in args]
    nu = fm.spa_geocentric(m, jd, dt)["apparent_sidereal_time"]
    previous, current, following = [fm.spa_geocentric(m, jd + m.c(i), m.c(0)) for i in (-1, 0, 1)]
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
        if hour_sines is not None:
            hour_sines.append(m.sin(m.rad(h)))
    return result


def altitude_residual(args: list, fractions: list) -> list:
    """Route S: exact geocentric elevation, without parallax or refraction."""
    jd, dt, lat, lon, *_ = map(mp.mpf, args)
    residuals = []
    phi = fm.MP.rad(lat)
    for fraction in fractions[1:]:
        geo = fm.spa_geocentric(fm.MP, jd + fraction, dt, reverse=True)
        d = fm.MP.rad(geo["declination"])
        h = fm.MP.rad(geo["apparent_sidereal_time"] + lon - geo["right_ascension"])
        elevation = fm.MP.deg(mp.asin(mp.sin(phi) * mp.sin(d)
                                   + mp.cos(phi) * mp.cos(d) * mp.cos(h)))
        residuals.append(elevation + mp.mpf("0.8333"))
    return residuals


def write(date: str) -> list:
    """Write per-field rows and C8 bounds set solely by the float mirror."""
    rows, largest, failures = [], 0.0, []
    residuals = dict.fromkeys((site[0] for site in SITES), 0.0)
    for calendar in DATES:
        jd = float(fm.julian_day(fm.MP, *calendar))
        dt = 69.0 if calendar[0] == 2024 else 0.0
        for site in SITES:
            args = [jd, dt, *site]
            hour_sines = []
            oracle = events(fm.MP, args, hour_sines)
            mirror = events(fm.F64, args)
            if not oracle:
                rows.append((args, "-", "NoValue", None, None))
                continue
            start = (jd - 2440587.5) * 86400
            external = spa.transit_sunrise_sunset(start, site[0], site[1], dt)
            for field, measured, sine in zip(
                    ("sunrise", "sunset"), altitude_residual(args, oracle),
                    hour_sines[1:], strict=True):
                residuals[site[0]] = max(residuals[site[0]], float(abs(measured)))
                bound = HIGH_LATITUDE_BOUND if site[0] == 78.2 else mp.mpf("0.001")
                if abs(measured) > bound:
                    failures.append(f"site={site}; date={calendar}; {field}; "
                                    f"residual={mp.nstr(measured, 12)} deg; "
                                    f"sin(H')={mp.nstr(sine, 12)}")
            for field, o, y, timestamp in zip(
                    ("transit", "sunrise", "sunset"), oracle, mirror, external, strict=True):
                largest = max(largest, abs(float(y) - float(o)) / np.finfo(float).eps)
                x = (timestamp - start) / 86400
                # Compare the same UT cycle as the reduced SPA event estimates.
                x += round(float(o) - x)
                rows.append((args, field, "-", o, x))
    invalid = [
        ("jd_0h_ut", [float("nan"), float("inf"), 990557.0, 3912881.5,
                      2451545.0, 2451544.5000000005]),
        ("delta_t", [float("nan"), -8001, 8001]), ("latitude", [91]), ("longitude", [181]),
        ("elevation", [-6500001]), ("pressure", [0, 5001]), ("temperature", [-274]),
        ("atmospheric_refraction", [6]),
    ]
    for index, (name, values) in enumerate(invalid):
        for value in values:
            args = [2451544.5, 69.0, *SITES[0]]
            args[index] = value
            rows.append((args, "-", f"InvalidInput:{name}", None, None))
    k = 2 ** math.ceil(math.log2(max(16, 4 * largest)))
    lines = [(f"# generator: tools/oracle/gen_sun_times.py 1.3; python {sys.version.split()[0]}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; "
             f"fluids {fluids.__version__}; date {date}"),
             "# route O: mpmath at 70 digits; C8: |y-o| <= k eps scale; eps=2^-52; scale=1",
             f"# k={k}: power of two >= max(16, 4 * mirror error); error={largest:.6g}",
             "# route S: exact geocentric elevation; no parallax, refraction or site elevation",
             "# route S bounds: 0.001 deg; latitude 78.2: 0.002 deg (one-step correction error)",
             "# route S columns: latitude maximum_absolute_residual_deg (0 if no crossings)",
             *[f"# route S site: {lat} {residuals[lat]:.12g}" for lat in residuals],
             "# route X: fluids SPA values only; fractions aligned to the oracle UT cycle",
             "\t".join(["function", "variant", *[f"a{i}" for i in range(1, 11)],
                         "error", "o", "o_dec", "scale", "k", "x", "mono"])]
    for args, field, error, o, x in rows:
        lines.append("\t".join(["sun_rise_transit_set", field, *map(str, args), "-", "-", error,
                                "-" if o is None else repr(float(o)),
                                "-" if o is None else mp.nstr(o, 30), "1", str(k),
                                "-" if x is None else repr(float(x)), "-"]))
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/sun_times.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return failures


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    failures = write(parser.parse_args().date)
    if failures:
        raise SystemExit("Route S bound exceeded:\n" + "\n".join(failures))
