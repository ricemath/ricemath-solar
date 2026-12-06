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
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

F: Any = importlib.import_module("formulas")
mp: Any = importlib.import_module("mpmath")
np: Any = importlib.import_module("numpy")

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
        [(0.0007,), (0.2199,), (0.2201,), (0.7999,), (0.8001,), (0.9993,)],
        [(0.0, 1.0)],
    ),
    "isotropic_sky_diffuse": ([(0.03, 130.1), (179.9, 55.5)], [(0.0, 180.0), (0.0, 600.0)]),
    "ground_diffuse": (
        [(0.03, 530.1, 0.21), (179.9, 55.5, 0.9993)],
        [(0.0, 180.0), (0.0, 1000.0), (0.0, 1.0)],
    ),
    "ashrae_iam": ([(0.05, 0.05), (89.7, 0.07), (89.99, 0.2)], [(0.0, 89.0), (0.01, 0.5)]),
    "martin_ruiz_iam": ([(0.05, 0.16), (89.7, 0.17), (89.99, 0.3)], [(0.0, 89.0), (0.05, 0.4)]),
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
            keys.setdefault(r["function"], set()).add(a)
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
            if r["error"] != "-" or r["variant"] != "-":
                continue
            e = out.setdefault(r["function"], {"k64": 16.0, "k32": 16.0, "scale": 0.0})
            e[tag] = max(e[tag], float(r["k"]))
            e["scale"] = max(e["scale"], float(r["scale"]))
    return out


def oracle(name: str, a: tuple) -> object:
    """Return the route O value at 70 digits."""
    return getattr(F, name)(F.MP, *[F.MP.c(v) for v in a])


def main() -> None:
    """Draw the points and write the tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    opts = ap.parse_args()
    rng = np.random.default_rng(20261206)
    keys, limits = fixture_keys(), fixture_limits()
    today = dt.datetime.now(tz=dt.UTC).date().isoformat()
    upstream = "none" if opts.upstream_src is None else "local"
    rows = []
    for name, (fixed, ranges) in SPECS.items():
        pts = [tuple(to_f32(v) for v in p) for p in fixed]
        while len(pts) < 6:
            pts.append(tuple(to_f32(rng.uniform(lo, hi)) for lo, hi in ranges))
        seen = set()
        for p in pts:
            if p in keys.get(name, set()) or p in seen:
                continue
            seen.add(p)
            o = oracle(name, p)
            x = F.np_textbook(name, *p)
            lim = limits[name]
            scale = max(abs(float(o)), 0.01 * lim["scale"])
            if x is not None and abs(float(x) - float(o)) > 1e-6 * scale:
                x = None
            rows.append(
                [name]
                + [repr(v) for v in p]
                + ["-"] * (5 - len(p))
                + [
                    mp.nstr(o, 17),
                    "-" if x is None else repr(float(x)),
                    repr(lim["k64"]),
                    repr(lim["k32"]),
                    repr(scale),
                ]
            )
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
            "# inputs are exact f32 values; scale = max(|o|, 1% of the largest fixture "
            "scale of the function); k64 and k32 are the largest k of the fixture files\n"
        )
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(["function", "a1", "a2", "a3", "a4", "a5", "o", "x", "k64", "k32", "scale"])
        w.writerows(rows)
    print(f"{len(rows)} rows")


main()
