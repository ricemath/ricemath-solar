"""Generate independent Boland and Orgill-Hollands reference rows; never calls Rust."""

import argparse
import importlib
import math
import pathlib
import platform
import sys
from collections.abc import Iterator

import fluids
import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")
COLUMNS = ["function", "variant"] + [f"a{i}" for i in range(1, 11)] + [
    "error", "o", "o_dec", "scale", "k", "x", "mono",
]


def evaluate(backend: object, function: str, variant: str, args: list) -> object:
    """Evaluate the printed forms using mpmath or a numpy mirror."""
    m = backend
    if function.endswith("fraction"):
        kt, *fit = args
    else:
        ghi, zenith, extra, *fit = args
        kt = fm.clearness_index(m, ghi, zenith, extra)
    if function.startswith("boland"):
        a, b = fit
        df = m.c(1) / (m.c(1) + m.exp(a * (kt - b)))
    elif kt < m.c("0.35"):
        df = m.c(1) - m.c("0.249") * kt
    elif kt <= m.c("0.75"):
        df = m.c("1.557") - m.c("1.84") * kt
    else:
        df = m.c("0.177")
    if function.endswith("fraction"):
        return df
    if variant == "ghi":
        return ghi
    if zenith >= 87:
        return m.c(0) if variant == "dni" else ghi
    return ghi * (m.c(1) - df) / m.cos(m.rad(zenith)) if variant == "dni" else ghi * df


def inputs(function: str) -> Iterator[tuple[list, str]]:
    """Return normal grids and invalid inputs, naming the first invalid argument."""
    fit = [6.63, 5.38 / 6.63] if function.startswith("boland") else []
    fraction = function.endswith("fraction")
    normal = ([[i / 100, *fit] for i in range(101) if i not in (35, 75)] if fraction
              else [[g, z, 1361.0, *fit] for z in (0, 45, 80, 87, 89.9, 180)
                    for g in (0, 1, 50, 200, 500, 900, 1200)])
    if fit and fraction:
        normal += [[0.5, a, b] for a, b in ((0, 0), (-6.63, 0.5), (1000, -1),
                                         (1000, 2), (1e30, -1e30))]
    for args in normal:
        yield args, "-"
    names = (["clearness_index"] if fraction else ["ghi", "zenith", "dni_extra"])
    names += ["a", "b"] if fit else []
    for i, name in enumerate(names):
        bad = [math.nan, math.inf, -math.inf]
        if name in ("ghi", "zenith", "clearness_index", "dni_extra"):
            bad += [-1.0]
        if name in ("zenith", "clearness_index", "dni_extra"):
            bad += [{"zenith": 181.0, "clearness_index": 1.1, "dni_extra": 0.0}[name]]
        for v in bad:
            args = list(normal[0])
            args[i] = v
            yield args, f"InvalidInput:{name}"


def make_rows(kind: str) -> list[list[str]]:
    """Measure a C8 factor against the numpy mirror, independently of Rust."""
    oracle, mirror = fm.Backend("mp"), fm.Backend(kind)
    eps = 2.0 ** (-23 if kind == "f32" else -52)
    rows = []
    for function in ("boland_diffuse_fraction", "boland", "orgill_hollands_diffuse_fraction",
                     "orgill_hollands"):
        for original, error in inputs(function):
            args = [float(mirror.c(v)) for v in original]
            for variant in (["-"] if function.endswith("fraction") else ["ghi", "dni", "dhi"]):
                fields = [function, variant, *map(repr, args), *(["-"] * (10 - len(args))), error]
                if error != "-":
                    rows.append([*fields, "-", "-", "-", "-", "-", "-"])
                    continue
                exact = [mp.mpf(v) for v in args]
                o = evaluate(oracle, function, variant, exact)
                scale = abs(o) + sum(abs(v * mp.diff(
                    lambda t, j=i, f=function, v=variant, a=exact: evaluate(oracle, f, v,
                                           [t if n == j else w for n, w in enumerate(a)]), v))
                    for i, v in enumerate(exact))
                scale = float(scale) or 1.0
                y = float(evaluate(mirror, function, variant, [mirror.c(v) for v in args]))
                k = 2 ** math.ceil(math.log2(max(16, 4 * abs(y - float(o)) / (eps * scale))))
                x = evaluate(fm.Backend("f64"), function, variant, [np.float64(v) for v in args])
                rows.append([*fields, repr(float(o)), mp.nstr(o, 30), repr(scale), str(k),
                             repr(float(x)), "-"])
    return rows


def main() -> None:
    """Write only this row's data files, with a caller-supplied reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    target = HERE.parent.parent / "tests" / "data"
    target.mkdir(exist_ok=True)
    with np.errstate(over="ignore", under="ignore", invalid="raise"):
        for kind, suffix in (("f64", ""), ("f32", "_f32")):
            rows = make_rows(kind)
            header = (f"# generator: tools/oracle/gen_decomposition_more.py 1.0; "
                      f"python {platform.python_version()}; mpmath {mp.__version__}; "
                      f"numpy {np.__version__}; fluids {fluids.__version__}; date {date}\n"
                      f"# {kind}; route O: mpmath 70 digits; f32 inputs rounded before O.\n"
                      "# C8: |y-o| <= k eps scale; eps=2^-52 or 2^-23; "
                      "scale=|o|+sum |a do/da| (1 for exact zero); k >=16, "
                      "power of two covering 4 times numpy mirror error.\n"
                      "# Route X: numpy float64 printed forms; "
                      "|y-x| <= k eps scale + |x-o|. No Rust is called.\n")
            text = header + "\t".join(COLUMNS) + "\n"
            text += "".join("\t".join(row) + "\n" for row in rows)
            (target / f"decomposition_more{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
