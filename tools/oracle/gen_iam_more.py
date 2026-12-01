"""Generate reference rows for the Schlick, SAPM and table IAM models; never calls Rust.

Route O: mpmath at 70 digits on the rounded inputs. Route X: numpy float64 textbook forms.
The numpy mirror uses the operation order of the Rust code, in float64 and float32.
"""

import argparse
import importlib
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")
COLUMNS = ["function"] + [f"a{i}" for i in range(1, 12)] + [
    "error", "o", "scale", "k", "x",
]
ARITY = {"schlick_iam": 1, "sapm_iam": 7, "table_iam": 11}
B_GOOD = [1.0, -0.0024, 0.0004, -1.5e-5, 2.5e-7, -1.1e-9]
B_TAIL = [0.95, 0.0, 0.0, 0.0, -5e-6, -1e-9]
ANGLES = [0.0, 12.5, 30.0, 61.0, 90.0]
VALUES = [1.0, 0.97, 0.9, 0.55, 0.0]
AOI = [0.0, 1e-6, 10.0, 30.0, 50.0, 70.0, 89.999, 90.0, 120.0, 180.0]


def oracle(name: str, a: list) -> mp.mpf:
    """Evaluate the textbook forms at 70 digits."""
    aoi = a[0]
    if aoi >= 90:
        return mp.mpf(0)
    t = aoi * mp.pi / 180
    if name == "schlick_iam":
        return 1 - (1 - mp.cos(t)) ** 5
    if name == "sapm_iam":
        return max(sum(b * aoi ** i for i, b in enumerate(a[1:7])), mp.mpf(0))
    # table: the knots are the first five, values the next five
    ang, val = a[1:6], a[6:11]
    if aoi <= ang[0]:
        return val[0]
    if aoi >= ang[-1]:
        return val[-1]
    for i in range(4):
        if aoi < ang[i + 1]:
            return val[i] + (val[i + 1] - val[i]) * (aoi - ang[i]) / (ang[i + 1] - ang[i])
    return val[-1]


def mirror(name: str, a: list, dt: type) -> float:
    """Evaluate the Rust operation order in numpy at the given float type."""
    f = fm.Backend("f64" if dt is np.float64 else "f32")
    x = [f.c(v) for v in a]
    aoi = x[0]
    if aoi >= f.c(90):
        return 0.0
    t = aoi * f.rad(f.c(1))
    if name == "schlick_iam":
        s = np.sin(t / f.c(2))
        r = f.c(2) * (s * s)
        r2 = r * r
        return float(f.c(1) - r2 * r2 * r)
    if name == "sapm_iam":
        v = x[6]
        for c in reversed(x[1:6]):
            v = v * aoi + c
        return float(max(v, f.c(0)))
    ang, val = x[1:6], x[6:11]
    if aoi <= ang[0]:
        return float(val[0])
    if aoi >= ang[-1]:
        return float(val[-1])
    for i in range(4):
        if aoi < ang[i + 1]:
            t2 = (aoi - ang[i]) / (ang[i + 1] - ang[i])
            return float(val[i] + (val[i + 1] - val[i]) * t2)
    return float(val[-1])


def textbook(name: str, a: list) -> float:
    """Route X: numpy float64 textbook forms."""
    aoi = np.float64(a[0])
    if aoi >= 90:
        return 0.0
    if name == "schlick_iam":
        return float(1 - (1 - np.cos(np.radians(aoi))) ** 5)
    if name == "sapm_iam":
        b = np.array(a[1:7], dtype=np.float64)
        return float(max(np.polyval(b[::-1], aoi), 0.0))
    return float(np.interp(aoi, np.array(a[1:6]), np.array(a[6:11])))


def inputs() -> list:
    """Return (function, args, error) rows; error is '-' for a normal row."""
    rows = []
    for aoi in AOI:
        rows.append(("schlick_iam", [aoi], "-"))
        rows.append(("sapm_iam", [aoi, *B_GOOD], "-"))
        rows.append(("sapm_iam", [aoi, *B_TAIL], "-"))
        rows.append(("table_iam", [aoi, *ANGLES, *VALUES], "-"))
    for bad in (math.nan, math.inf, -math.inf, -1.0, 181.0):
        rows.append(("schlick_iam", [bad], "InvalidInput:aoi"))
        rows.append(("sapm_iam", [bad, *B_GOOD], "InvalidInput:aoi"))
        rows.append(("table_iam", [bad, *ANGLES, *VALUES], "InvalidInput:aoi"))
    for bad in (math.nan, math.inf, -math.inf):
        rows.append(("sapm_iam", [10.0, bad, *B_GOOD[1:]], "InvalidInput:b"))
    rows.append(("table_iam", [10.0, 0.0, 30.0, 30.0, 60.0, 90.0, *VALUES], "InvalidInput:angles"))
    rows.append(("table_iam", [10.0, 0.0, 30.0, 60.0, 95.0, 99.0, *VALUES], "InvalidInput:angles"))
    rows.append(("table_iam", [10.0, *ANGLES, 1.0, 0.9, -0.1, 0.5, 0.0], "InvalidInput:values"))
    rows.append(("table_iam", [10.0, *ANGLES, 1.0, 0.9, math.nan, 0.5, 0.0], "InvalidInput:values"))
    return rows


def make_rows(dt: type) -> list:
    """Measure each row: C8 bound k against the numpy mirror of the same float type."""
    eps = 2.0 ** (-23 if dt is np.float32 else -52)
    rows = []
    for name, args, error in inputs():
        fields = [name, *[repr(v) for v in args], *(["-"] * (11 - len(args)))]
        if error != "-":
            rows.append([*fields, error, "-", "-", "-", "-"])
            continue
        f = fm.Backend("f32" if dt is np.float32 else "f64")
        rounded = [float(f.c(v)) for v in args]
        exact = [mp.mpf(v) for v in rounded]
        o = oracle(name, exact)
        scale = abs(o)
        for i in range(len(exact)):
            def g(u, i=i):
                return oracle(name, [u if j == i else w for j, w in enumerate(exact)])
            scale += abs(exact[i] * mp.diff(g, exact[i]))
        scale = float(scale) or 1.0
        y = mirror(name, rounded, dt)
        gap = abs(y - float(o))
        k = 2 ** math.ceil(math.log2(max(16, 4 * gap / (eps * scale))))
        x = textbook(name, rounded)
        rows.append([*fields, "-", repr(float(o)), repr(scale), str(k), repr(x)])
    return rows


def main() -> None:
    """Write this row's two data files with a caller-supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    target = HERE.parent.parent / "tests" / "data"
    with np.errstate(over="ignore", under="ignore", invalid="ignore"):
        for dt, suffix, kind in ((np.float64, "", "f64"), (np.float32, "_f32", "f32")):
            rows = make_rows(dt)
            header = (f"# generator: tools/oracle/gen_iam_more.py 1.0; "
                      f"python {platform.python_version()}; mpmath {mp.__version__}; "
                      f"numpy {np.__version__}; date {date}\n"
                      f"# {kind}; route O: mpmath 70 digits on the rounded inputs; "
                      "route P in tests/iam_more.rs.\n"
                      "# C8: |y-o| <= k eps scale; eps=2^-52 or 2^-23; "
                      "scale=|o|+sum |a do/da| (1 for exact zero); k >=16, "
                      "power of two covering 4 times the numpy mirror error.\n"
                      "# Route X: numpy float64 textbook forms; "
                      "|y-x| <= k eps scale + |x-o|. No Rust is called.\n")
            text = header + "\t".join(COLUMNS) + "\n"
            text += "".join("\t".join(row) + "\n" for row in rows)
            (target / f"iam_more{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
