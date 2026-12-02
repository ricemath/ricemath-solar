"""Generate reference rows for the Reindl, Klucher and King transposition models; never calls Rust.

Route O: mpmath at 70 digits on the rounded inputs. Route X: numpy float64 textbook forms.
The numpy mirror uses the operation order of the Rust code, in float64 and float32.
"""

import argparse
import importlib
import math
import pathlib
import platform
import sys
from collections.abc import Callable

import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")
COLUMNS = ["function"] + [f"a{i}" for i in range(1, 12)] + [
    "error", "o", "scale", "k", "x",
]
NAMES = ["reindl_sky_diffuse", "klucher_sky_diffuse", "king_sky_diffuse"]
ARGS = [[30., 180., 40., 180., 800., 900., 120., 1361.],
        [30., 180., 40., 180., 900., 120.], [30., 40., 900., 120.]]
PARAMS = [["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth",
           "dni", "ghi", "dhi", "dni_extra"],
          ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth", "ghi", "dhi"],
          ["surface_tilt", "solar_zenith", "ghi", "dhi"]]


def oracle(name: str, a: list) -> mp.mpf:
    """Route O uses textbook forms at 70 digits."""
    b, z = a[0] * mp.pi / 180, a[1 if name == NAMES[2] else 2] * mp.pi / 180
    sky = (1 + mp.cos(b)) / 2
    if name == NAMES[2]:
        return max(a[3] * sky + a[2] * (mp.mpf("0.012") * a[1] - mp.mpf("0.04"))
                   * (1 - mp.cos(b)) / 2, mp.mpf(0))
    ca = mp.cos(b) * mp.cos(z) + mp.sin(b) * mp.sin(z) * mp.cos((a[3]-a[1])*mp.pi/180)
    if name == NAMES[0]:
        dni, ghi, dhi, extra = a[4:]
        ai = dni / extra
        f = mp.sqrt(dni * mp.cos(z) / ghi) if ghi else mp.mpf(0)
        y = dhi * (ai * max(ca, 0) / max(mp.cos(z), mp.mpf("0.01745"))
                   + (1-ai) * sky * (1+f*mp.sin(b/2)**3))
    else:
        ghi, dhi = a[4:]
        f = 1-(dhi/ghi)**2 if ghi else mp.mpf(0)
        y = dhi * sky * (1+f*mp.sin(b/2)**3) * (1+f*ca**2*mp.sin(z)**3)
    return max(y, mp.mpf(0))


def mirror(name: str, a: list, dt: type, *, stable: bool = True) -> float:
    """Numpy mirror; route X selects textbook sky and ground factors."""
    f = fm.Backend("f64" if dt is np.float64 else "f32")
    a = [f.c(v) for v in a]
    b, z = f.rad(a[0]), f.rad(a[1 if name == NAMES[2] else 2])
    c, s = np.cos(b / f.c(2)), np.sin(b / f.c(2))
    sky = c*c if stable else (f.c(1)+np.cos(b))/f.c(2)
    if name == NAMES[2]:
        ground = s*s if stable else (f.c(1)-np.cos(b))/f.c(2)
        y = a[3]*sky + a[2]*(f.c(0.012)*a[1]-f.c(0.04))*ground
    else:
        ca = np.cos(z)*np.cos(b)+np.sin(z)*np.sin(b)*np.cos(f.rad(a[3]-a[1]))
        if name == NAMES[0]:
            dni, ghi, dhi, extra = a[4:]
            ai = dni/extra
            horizon = np.sqrt(dni*np.cos(z)/ghi) if ghi else f.c(0)
            y = dhi*(ai*max(ca, f.c(0))/max(np.cos(z), f.c(0.01745))
                     +(f.c(1)-ai)*sky*(f.c(1)+horizon*(s*s*s)))
        else:
            ghi, dhi = a[4:]
            ratio = dhi/ghi if ghi else f.c(1)
            factor = f.c(1)-ratio*ratio
            sz = np.sin(z)
            y = dhi*sky*(f.c(1)+factor*(s*s*s))*(f.c(1)+factor*(ca*ca)*(sz*sz*sz))
    return float(max(y, f.c(0)))


def textbook(name: str, a: list) -> float:
    """Route X uses numpy float64 of the textbook forms."""
    return mirror(name, a, np.float64, stable=False)


def inputs() -> list:
    """Forty normal cases per model plus each input's domain and nonfinite errors."""
    rows = []
    tilts = [0., 1e-6, 30., 60., 90., 120., 179.9999, 180.]
    for name, base, params in zip(NAMES, ARGS, PARAMS, strict=True):
        for i, tilt in enumerate(tilts):
            for j, zenith in enumerate([0., 30., 60., 89., 89.9]):
                a = base.copy()
                a[0], a[params.index("solar_zenith")] = tilt, zenith
                if "surface_azimuth" in params:
                    a[1], a[3] = [-360., -90., 0., 180., 360.][j], float(i*45)
                if j == 0:
                    a[params.index("ghi")] = 0.
                if j == 1:
                    a[params.index("dhi")] = a[params.index("ghi")]
                    if name == NAMES[0]:
                        a[4] = 0.
                rows.append((name, a, "-"))
        for i, param in enumerate(params):
            bads = [math.nan, math.inf, -math.inf, -1.]
            if "azimuth" in param:
                bads[-1:] = [-361., 361.]
            elif param in ("surface_tilt", "solar_zenith"):
                bads.append(181.)
            elif param == "dni_extra":
                bads.append(0.)
            for bad in bads:
                a = base.copy()
                a[i] = bad
                rows.append((name, a, "InvalidInput:"+param))
    return rows


def partial(name: str, exact: list, i: int) -> Callable[[mp.mpf], mp.mpf]:
    """Return the function of argument i alone, the others fixed (for the derivative)."""
    def g(u: mp.mpf) -> mp.mpf:
        return oracle(name, [u if j == i else w for j, w in enumerate(exact)])
    return g


def make_rows(dt: type) -> list:
    """Measure each row: C8 bound k against the numpy mirror of the same float type."""
    mp.mp.dps = 70
    eps = 2.0 ** (-23 if dt is np.float32 else -52)
    f = fm.Backend("f32" if dt is np.float32 else "f64")
    rows = []
    for name, args, error in inputs():
        fields = [name, *[repr(v) for v in args], *(["-"] * (11 - len(args)))]
        if error != "-":
            rows.append([*fields, error, "-", "-", "-", "-"])
            continue
        rounded = [float(f.c(v)) for v in args]
        exact = [mp.mpf(v) for v in rounded]
        o = oracle(name, exact)
        scale = abs(o)
        for i, v in enumerate(exact):
            if v:
                scale += abs(v * mp.diff(partial(name, exact, i), v))
        scale = float(scale) or 1.0
        gap = abs(mirror(name, rounded, dt) - float(o))
        k = 2 ** math.ceil(math.log2(max(16, 4 * gap / (eps * scale))))
        x = textbook(name, rounded)
        rows.append([*fields, "-", repr(float(o)), repr(scale), str(k), repr(x)])
    huge = float(np.finfo(dt).max)
    tiny = float(np.finfo(dt).tiny)
    errors = [(NAMES[0], [30., 180., 40., 180., huge, 900., 120., tiny]),
              (NAMES[0], [30., 180., 120., 180., 800., 900., 120., 1361.]),
              (NAMES[1], [30., 180., 40., 180., tiny, huge]),
              (NAMES[2], [90., 180., huge, huge])]
    for name, args in errors:
        rows.append([name, *[repr(v) for v in args], *(["-"]*(11-len(args))),
                     "NoValue", "-", "-", "-", "-"])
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
            header = (f"# generator: tools/oracle/gen_transposition_more.py 1.0; "
                      f"python {platform.python_version()}; mpmath {mp.__version__}; "
                      f"numpy {np.__version__}; date {date}\n"
                      f"# {kind}; route O: mpmath 70 digits on the rounded inputs; "
                      "route P in tests/transposition_more.rs.\n"
                      "# C8: |y-o| <= k eps scale; eps=2^-52 or 2^-23; "
                      "scale=|o|+sum |a do/da| (1 for exact zero); k >=16, "
                      "power of two covering 4 times the numpy mirror error.\n"
                      "# Route X: numpy float64 textbook forms; "
                      "|y-x| <= k eps scale + |x-o|. No Rust is called.\n")
            text = header + "\t".join(COLUMNS) + "\n"
            text += "".join("\t".join(row) + "\n" for row in rows)
            (target / f"transposition_more{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
