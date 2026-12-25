"""Generate independent DISC reference rows (Maxwell, SERI/TR-215-3087); never calls Rust.

Route O is mpmath at 70 digits. Route X is a separate numpy float64 form of the same equations.
The equations are those of the report, eqs (3-3) and (3-8) to (3-17); the first constant of Knc is
0.866 (the scan prints 0.886 struck out and 0.866 by hand).
"""

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np

mp.mp.dps = 70
HERE = pathlib.Path(__file__).resolve().parent
COLUMNS = ["function", "variant"] + [f"a{i}" for i in range(1, 11)] + [
    "error", "o", "o_dec", "scale", "k", "x", "mono",
]
KNC = ["0.866", "-0.122", "0.0121", "-0.000653", "0.000014"]
LOW = (["0.512", "-1.56", "2.286", "-2.222"], ["0.370", "0.962"], ["-0.280", "0.932", "-2.048"])
HIGH = (["-5.743", "21.77", "-27.49", "11.56"], ["41.40", "-118.5", "66.05", "31.90"],
        ["-47.01", "184.2", "-222.0", "73.81"])


def poly(coefs: list, x: object, num: object) -> object:
    """Evaluate sum c_i x^i with the constants made by num (a power sum, not Horner)."""
    return sum(num(c) * x ** i for i, c in enumerate(coefs))


def kn(kt: object, am: object, num: object, exp: object, parts: bool = False) -> object:
    """Kn = max(Knc - dKn, 0) with the air mass capped at 12 (the form of the report)."""
    am = min(am, num("12"))
    a, b, c = LOW if kt <= num("0.60") else HIGH
    d = poly(a, kt, num) + poly(b, kt, num) * exp(poly(c, kt, num) * am)
    k = poly(KNC, am, num)
    if parts:
        return abs(k) + abs(d)
    return max(k - d, num("0"))


def mpnum(v: str) -> object:
    """Exact decimal constant in mpmath."""
    return mp.mpf(v)


def fl(v: str) -> object:
    """Constant rounded once to float64."""
    return np.float64(v)


def evaluate(function: str, args: list, kind: str, parts: bool = False) -> object:
    """Evaluate one function with mpmath (kind mp) or numpy float64 (kind x)."""
    num, exp, cos = (mpnum, mp.exp, mp.cos) if kind == "mp" else (fl, np.exp, np.cos)
    conv = mp.mpf if kind == "mp" else np.float64
    a = [conv(v) for v in args]
    rad = (mp.pi / 180) if kind == "mp" else np.float64(np.pi / 180)
    if function == "disc_kn":
        return kn(a[0], a[1], num, exp, parts)
    if function == "airmass_kasten1966":
        z = a[0]
        return num("1") / (cos(z * rad) + num("0.15") * (num("93.885") - z) ** num("-1.253"))
    ghi, zenith, i0, am = a
    if ghi == 0:
        return num("0")
    kt = min(ghi / (i0 * cos(zenith * rad)), num("1"))
    return i0 * kn(kt, am, num, exp, parts)


def rows_for(kind: str) -> list[list[str]]:
    """Make the rows of one number type (f64 or f32 inputs)."""
    rnd = np.float32 if kind == "f32" else np.float64
    eps = 2.0 ** (-23 if kind == "f32" else -52)
    cases = []
    for z in (0, 10, 30, 45, 60, 75, 85, 89, 89.9):
        cases.append(("airmass_kasten1966", [z]))
    for kt in (0, 0.05, 0.2, 0.4, 0.59, 0.6, 0.61, 0.7, 0.85, 1):
        for am in (1, 1.5, 2.5, 5, 8, 12, 15, 30):
            cases.append(("disc_kn", [kt, am]))
    for z in (0, 30, 60, 80, 88):
        for ghi in (0, 20, 100, 300, 500, 800, 1100, 1500):
            for am in (1, 2, 5, 11, 20):
                cases.append(("disc", [ghi, z, 1361.0, am]))
    bad = {
        "airmass_kasten1966": ([("zenith", v) for v in (math.nan, math.inf, -1.0, 90.0, 91.0)],
                               [45.0]),
        "disc_kn": ([("kt", v) for v in (math.nan, -0.1, 1.1, math.inf)]
                    + [("airmass", v) for v in (math.nan, 0.0, -1.0, math.inf)], [0.5, 2.0]),
        "disc": ([("ghi", v) for v in (math.nan, -1.0, math.inf)]
                 + [("zenith", v) for v in (math.nan, -1.0, 90.0, 120.0)]
                 + [("i0_normal", v) for v in (math.nan, 0.0, -5.0, math.inf)]
                 + [("airmass_absolute", v) for v in (math.nan, 0.0, -1.0, math.inf)],
                 [500.0, 40.0, 1361.0, 1.5]),
    }
    names = {"airmass_kasten1966": ["zenith"], "disc_kn": ["kt", "airmass"],
             "disc": ["ghi", "zenith", "i0_normal", "airmass_absolute"]}
    out = []
    for function, args in cases:
        args = [float(rnd(v)) for v in args]
        pad = ["-"] * (10 - len(args))
        o = evaluate(function, args, "mp")
        scale = abs(o) + sum(abs(v * mp.diff(
            lambda t, j=i: evaluate(function, [t if n == j else w for n, w in enumerate(args)],
                                    "mp"), v)) for i, v in enumerate(args) if v != 0)
        if function != "airmass_kasten1966":
            scale += abs(evaluate(function, args, "mp", True)) * (
                1361 if function == "disc" else 1)
        scale = float(scale) or 1.0
        x = float(evaluate(function, args, "x"))
        k = 2 ** math.ceil(math.log2(max(16, 4 * abs(x - float(o)) / (2.0 ** -52 * scale))))
        out.append([function, "-", *map(repr, args), *pad, "-", repr(float(o)), mp.nstr(o, 30),
                    repr(scale), str(k), repr(x), "-"])
    for function, (invalid, base) in bad.items():
        base = [float(rnd(v)) for v in base]
        for name, v in invalid:
            args = list(base)
            args[names[function].index(name)] = v
            out.append([function, "-", *map(repr, args), *(["-"] * (10 - len(args))),
                        f"InvalidInput:{name}", "-", "-", "-", "-", "-", "-"])
    del eps
    return out


def main() -> None:
    """Write tests/data/disc.tsv and disc_f32.tsv with a caller-supplied reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    target = HERE.parent.parent / "tests" / "data"
    for kind, suffix in (("f64", ""), ("f32", "_f32")):
        header = (f"# generator: tools/oracle/gen_disc.py 1.0; python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}\n"
                  f"# {kind}; route O: mpmath 70 digits; f32 inputs rounded before O.\n"
                  "# C8: |y-o| <= k eps scale; eps=2^-52 or 2^-23; scale=|o|+sum |a do/da|"
                  "+ the size of Knc and dKn (1 for exact zero); k >=16, power of two.\n"
                  "# Route X: numpy float64 power-sum form; |y-x| <= k eps scale + |x-o|. "
                  "No Rust is called.\n")
        text = header + "\t".join(COLUMNS) + "\n"
        text += "".join("\t".join(r) + "\n" for r in rows_for(kind))
        (target / f"disc{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
