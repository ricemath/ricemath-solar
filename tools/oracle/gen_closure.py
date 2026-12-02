"""Generate closure references independently of Rust, with mpmath and numpy."""

import argparse
import functools
import importlib
import pathlib
import platform
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")
mp = importlib.import_module("mpmath")
fluids = importlib.import_module("fluids")

NAMES = ("closure_dni", "closure_ghi", "closure_dhi", "clearsky_index")


def evaluate(function: str, a: object, b: object, c: object, *, vector: bool = False) -> object:
    """Evaluate with high precision, or the vertical part of a numpy sun vector."""
    if function == "clearsky_index":
        return min(a / b, c) if b else a * 0
    cosine = np.sin(np.deg2rad(90.0 - c)) if vector else mp.cos(c * mp.pi / 180)
    if function == "closure_dni":
        return (a - b) / cosine
    beam = a * max(cosine, 0) if function == "closure_ghi" else b * max(cosine, 0)
    return b + beam if function == "closure_ghi" else a - beam


# Include the horizon, clipping, invalid arguments, and absent values.
CASES = [(f, [500, 100, z], "NoValue" if f == "closure_dni" and z >= 90 else "-")
        for f in NAMES[:3] for z in (0, 30, 60, 85, 89.9, 90, 120)]
CASES += [("clearsky_index", a, "-") for a in
         ([500, 1000, 2], [500, 100, 2], [0, 500, 2], [500, 0, 2])]
CASES += [("closure_dni", [100, 500, 30], "InvalidInput:dhi"),
         ("closure_dhi", [100, 500, 0], "NoValue"),
         ("closure_ghi", [-1, 100, 30], "InvalidInput:dni"),
         ("closure_ghi", [500, 100, 181], "InvalidInput:zenith"),
         ("clearsky_index", [500, 100, 0], "InvalidInput:max_index")]

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    for kind, suffix in (("f64", ""), ("f32", "_f32")):
        header = (f"# generator: tools/oracle/gen_closure.py 1.0; date {date}; "
                  f"python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; fluids {fluids.__version__}\n"
                  f"# {kind}; O: mpmath 70 digits at rounded inputs; "
                  "X: numpy float64 vertical sun-vector component.\n"
                  "# C8: |y-o| <= 8 eps scale; eps=2^-52 or 2^-23; "
                  "scale=|o|+sum |a do/da|, or 1 at zero. X bound adds |x-o|.\n"
                  "# function a b c error o scale k x (tab-separated); no Rust calls.\n")
        with mp.workdps(70):
            backend = fm.Backend(kind)
            rows = []
            for function, original, error in CASES:
                args = [float(backend.c(v)) for v in original]
                fields = [function, *map(repr, args), error]
                if error == "-":
                    exact = [fm.MP.c(v) for v in args]
                    oracle = evaluate(function, *exact)
                    scale = mp.fabs(oracle)
                    for i, v in enumerate(exact):
                        if v and not (function == "clearsky_index" and not exact[1]):
                            order = tuple(int(n == i) for n in range(3))
                            scale += abs(v * mp.diff(functools.partial(evaluate, function),
                                                     exact, order))
                    cross = evaluate(function, *(np.float64(v) for v in args), vector=True)
                    fields += [repr(float(mp.mpf(oracle))), repr(float(scale) or 1.0), "8",
                               repr(float(mp.mpf(cross)))]
                else:
                    fields += ["-"] * 4
                rows.append("\t".join(fields))
            (target / f"closure{suffix}.tsv").write_text(
                header + "\n".join(rows) + "\n", encoding="utf-8")

