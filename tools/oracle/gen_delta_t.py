"""Generate independent delta-T references; no crate code is called.

Source: Espenak and Meeus polynomial expressions for delta-T, NASA eclipse site page
(docs/sources/nasa-delta-t-polynomials.html). Route O: mpmath at 70 digits, each expression in
its written power form. Route X: numpy float64 polyval of the same expression.
"""

from __future__ import annotations

import argparse
import math
import pathlib
import sys
from typing import Any, TypeAlias

import mpmath as mp
import numpy as np

# Dynamic mpmath scalar; annotating it as float would misstate the oracle's precision.
MPFloat: TypeAlias = Any

mp.mp.dps = 70
R = mp.mpf

# (lower border, centre, divisor, [(coefficient, power)]); t = (y - centre) / divisor.
# A coefficient is a decimal string or a (numerator, denominator) pair. Ranges are [lo, next lo).
SEGMENTS = [
    (-10**9, 1820, 100, [("-20", 0), ("32", 2)]),
    (-500, 0, 100, [("10583.6", 0), ("-1014.41", 1), ("33.78311", 2), ("-5.952053", 3),
                    ("-0.1798452", 4), ("0.022174192", 5), ("0.0090316521", 6)]),
    (500, 1000, 100, [("1574.2", 0), ("-556.01", 1), ("71.23472", 2), ("0.319781", 3),
                      ("-0.8503463", 4), ("-0.005050998", 5), ("0.0083572073", 6)]),
    (1600, 1600, 1, [("120", 0), ("-0.9808", 1), ("-0.01532", 2), ((1, 7129), 3)]),
    (1700, 1700, 1, [("8.83", 0), ("0.1603", 1), ("-0.0059285", 2), ("0.00013336", 3),
                     ((-1, 1174000), 4)]),
    (1800, 1800, 1, [("13.72", 0), ("-0.332447", 1), ("0.0068612", 2), ("0.0041116", 3),
                     ("-0.00037436", 4), ("0.0000121272", 5), ("-0.0000001699", 6),
                     ("0.000000000875", 7)]),
    (1860, 1860, 1, [("7.62", 0), ("0.5737", 1), ("-0.251754", 2), ("0.01680668", 3),
                     ("-0.0004473624", 4), ((1, 233174), 5)]),
    (1900, 1900, 1, [("-2.79", 0), ("1.494119", 1), ("-0.0598939", 2), ("0.0061966", 3),
                     ("-0.000197", 4)]),
    (1920, 1920, 1, [("21.20", 0), ("0.84493", 1), ("-0.076100", 2), ("0.0020936", 3)]),
    (1941, 1950, 1, [("29.07", 0), ("0.407", 1), ((-1, 233), 2), ((1, 2547), 3)]),
    (1961, 1975, 1, [("45.45", 0), ("1.067", 1), ((-1, 260), 2), ((-1, 718), 3)]),
    (1986, 2000, 1, [("63.86", 0), ("0.3345", 1), ("-0.060374", 2), ("0.0017275", 3),
                     ("0.000651814", 4), ("0.00002373599", 5)]),
    (2005, 2000, 1, [("62.92", 0), ("0.32217", 1), ("0.005589", 2)]),
    (2050, 1820, 100, [("-20", 0), ("32", 2)]),  # plus -0.5628 (2150 - y), see below
    (2150, 1820, 100, [("-20", 0), ("32", 2)]),
]
BORDERS = [s[0] for s in SEGMENTS[1:]]


def coefficient(c: str | tuple[int, int]) -> MPFloat:
    """Exact coefficient: decimal string or ratio."""
    return R(c[0]) / R(c[1]) if isinstance(c, tuple) else R(c)


def segment_of(y: MPFloat) -> tuple:
    """Return the segment whose half-open range holds y."""
    return [s for s in SEGMENTS if y >= s[0]][-1]


def terms(y: MPFloat) -> list[MPFloat]:
    """Return the terms of the expression at y (power form)."""
    seg = segment_of(y)
    t = (y - seg[1]) / seg[2]
    out = [coefficient(c) * t ** p for c, p in seg[3]]
    if seg[0] == 2050:
        out.append(R("-0.5628") * (2150 - y))
    return out


def oracle(y: MPFloat) -> MPFloat:
    """Route O value."""
    return mp.fsum(terms(y))


def numpy_value(y: float) -> float:
    """Route X: float64 polyval of the same expression."""
    seg = segment_of(R(y))
    t = (np.float64(y) - np.float64(seg[1])) / np.float64(seg[2])
    coefs = [0.0] * (max(p for _, p in seg[3]) + 1)
    for c, p in seg[3]:
        coefs[p] = float(coefficient(c))
    value = float(np.polyval(coefs[::-1], t))
    return value - 0.5628 * (2150.0 - y) if seg[0] == 2050 else value


def mirror(y: float) -> tuple[float, float]:
    """Float64 sum of the written terms and the sum of their magnitudes (the scale)."""
    seg = segment_of(R(y))
    t = (y - seg[1]) / seg[2]
    parts = [float(coefficient(c)) * t ** p for c, p in seg[3]]
    if seg[0] == 2050:
        parts.append(-0.5628 * (2150.0 - y))
    return math.fsum(parts), math.fsum(abs(p) for p in parts)


def years() -> list[float]:
    """Grid: ends, each border and its neighbours, interior points, mid-month years."""
    grid = {-2000.0, 6000.0, 2024.5, 2000.0, 1955.0}
    for b in BORDERS:
        grid.update({float(b), b - 1e-6, b + 1e-6, b - 0.5, b + 0.5})
    for lo, hi in zip([-2000, *BORDERS], [*BORDERS, 6000], strict=True):
        grid.update(lo + (hi - lo) * i / 8 for i in range(1, 8))
    grid.update(1900 + (month - 0.5) / 12 for month in range(1, 13))
    return sorted(grid)


def write(date: str) -> None:
    """Write tests/data/delta_t.tsv."""
    rows, largest = [], 0.0
    for y in years():
        o = oracle(R(y))
        m, scale = mirror(y)
        largest = max(largest, abs(m - float(o)) / np.finfo(float).eps / scale)
        rows.append((y, o, scale, numpy_value(y)))
    invalid = [float("nan"), float("inf"), -float("inf"), -2000.0001, 6000.0001]
    k = 2 ** math.ceil(math.log2(max(16, 4 * largest)))
    lines = [(f"# generator: tools/oracle/gen_delta_t.py 1.0; python {sys.version.split()[0]}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}"),
             f"# route O: mpmath at {mp.mp.dps} digits; C8: |y-o| <= k eps scale; eps=2^-52",
             "# scale: sum of the magnitudes of the terms of the expression",
             (f"# k={k}: power of two >= max(16, 4 * mirror error in eps*scale); "
              f"error={largest:.6g}"),
             "# route X: numpy float64 polyval of the same expression",
             ("# border step: <year> <exact value of the range starting there minus the range "
              "before it, seconds>")]
    for b in BORDERS:
        before = SEGMENTS[[s[0] for s in SEGMENTS].index(b) - 1]
        old = mp.fsum([coefficient(c) * ((R(b) - before[1]) / before[2]) ** p
                       for c, p in before[3]]
                      + ([R("-0.5628") * (2150 - R(b))] if b == 2150 else []))
        step = oracle(R(b)) - old
        lines.append(f"# border step: {b} {mp.nstr(step, 20)}")
    lines.append("\t".join(["function", "variant", *[f"a{i}" for i in range(1, 11)],
                            "error", "o", "o_dec", "scale", "k", "x", "mono"]))
    blank = ["-"] * 9
    for y, o, scale, x in rows:
        lines.append("\t".join(["delta_t", "-", repr(y), *blank, "-", repr(float(o)),
                                str(mp.nstr(o, 30)), repr(scale), str(k), repr(x), "-"]))
    lines.extend("\t".join(["delta_t", "-", repr(y), *blank, "InvalidInput:year", "-", "-",
                            "-", "-", "-", "-"]) for y in invalid)
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/delta_t.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    write(parser.parse_args().date)
