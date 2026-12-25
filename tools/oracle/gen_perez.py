"""Independent mpmath 70-digit oracle and numpy mirror for the Perez 1990 sky diffuse model.

Equations: Sandia PV Performance Modeling Collaborative, page "Perez Sky Diffuse Model" (Tables 1
and 6 of Perez et al., Solar Energy 44, 1990). Written from the equations of the task text; no
code of another library was read. Writes tests/data/perez_sky_diffuse.tsv and
tests/data/perez_sky_diffuse_f32.tsv: python3 tools/oracle/gen_perez.py --date YYYY-MM-DD
"""

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np

mp.mp.dps = 70
HERE = pathlib.Path(__file__).resolve().parent
COLUMNS = ["function", *(f"a{i}" for i in range(1, 9)), "part", "error", "o", "scale", "k", "x"]
NAMES = ["perez_sky_diffuse", "perez_components"]
PARTS = [("perez_sky_diffuse", "-"), ("perez_components", "0"), ("perez_components", "1"),
         ("perez_components", "2")]
PARAMS = ["surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth",
          "dni", "dhi", "dni_extra", "airmass_absolute"]
BOUNDS = ["1.065", "1.230", "1.500", "1.950", "2.800", "4.500", "6.200"]
COEF = [
    "-0.008 0.588 -0.062 -0.060 0.072 -0.022", "0.130 0.683 -0.151 -0.019 0.066 -0.029",
    "0.330 0.487 -0.221 0.055 -0.064 -0.026", "0.568 0.187 -0.295 0.109 -0.152 -0.014",
    "0.873 -0.392 -0.362 0.226 -0.462 0.001", "1.132 -1.237 -0.412 0.288 -0.823 0.056",
    "1.060 -1.600 -0.359 0.264 -1.127 0.131", "0.678 -0.327 -0.250 0.156 -1.377 0.251",
]


def oracle(name: str, part: str, a: list) -> tuple:
    """Route O: textbook forms at 70 digits. Returns the value and a magnitude scale."""
    tilt, saz, zen, sun, dni, dhi, extra, am = a
    if dhi == 0:
        return mp.mpf(0), mp.mpf(1)
    t, z = tilt * mp.pi / 180, zen * mp.pi / 180
    ca = mp.cos(t) * mp.cos(z) + mp.sin(t) * mp.sin(z) * mp.cos((sun - saz) * mp.pi / 180)
    e = ((dhi + dni) / dhi + mp.mpf("1.041") * z**3) / (1 + mp.mpf("1.041") * z**3)
    bin_ = sum(1 for b in BOUNDS if e >= mp.mpf(b))
    f11, f12, f13, f21, f22, f23 = (mp.mpf(s) for s in COEF[bin_].split())
    d = dhi * am / extra
    f1 = max(mp.mpf(0), f11 + f12 * d + z * f13)
    f2 = f21 + f22 * d + z * f23
    b = max(mp.cos(85 * mp.pi / 180), mp.cos(z))
    parts = [dhi * (1 - f1) * (1 + mp.cos(t)) / 2, dhi * f1 * max(ca, 0) / b,
             dhi * f2 * mp.sin(t)]
    scale = dhi * (1 + abs(1 - f1) + f1 * max(ca, 0) / b + abs(f2) + abs(f1) + abs(d))
    if name == NAMES[0]:
        return max(sum(parts), mp.mpf(0)), scale
    return parts[int(part)], scale


def mirror(name: str, part: str, a: list, dt: type, *, stable: bool = True) -> float:
    """Numpy mirror in the type dt; route X uses searchsorted and the textbook tilt factor."""
    tilt, saz, zen, sun, dni, dhi, extra, am = (dt(v) for v in a)
    if dhi == 0:
        return 0.0
    pi = dt(np.pi)
    t, z = tilt * pi / dt(180), zen * pi / dt(180)
    ca = np.cos(t) * np.cos(z) + np.sin(t) * np.sin(z) * np.cos((sun - saz) * pi / dt(180))
    kz3 = dt(1.041) * z**3
    e = ((dhi + dni) / dhi + kz3) / (dt(1) + kz3)
    bin_ = int(np.searchsorted(np.array([dt(b) for b in BOUNDS]), e, side="right"))
    f11, f12, f13, f21, f22, f23 = (dt(float(s)) for s in COEF[bin_].split())
    d = dhi * am / extra
    f1 = max(dt(0), f11 + f12 * d + z * f13)
    f2 = f21 + f22 * d + z * f23
    b = max(np.cos(dt(85) * pi / dt(180)), np.cos(z))
    sky = (dt(1) + np.cos(t)) / dt(2) if not stable else np.cos(t / dt(2)) ** 2
    parts = [dhi * (dt(1) - f1) * sky, dhi * f1 * max(ca, dt(0)) / b, dhi * f2 * np.sin(t)]
    if name == NAMES[0]:
        return float(max(sum(parts), dt(0)))
    return float(parts[int(part)])


def bad_inputs(base: list) -> list:
    """One invalid value per limited argument."""
    limits = {"surface_tilt": (-1.0, 181.0), "solar_zenith": (-1.0, 181.0),
              "surface_azimuth": (-361.0, 361.0), "solar_azimuth": (-361.0, 361.0),
              "dni_extra": (-1.0, 0.0)}
    cases = []
    for i, param in enumerate(PARAMS):
        for bad in (math.nan, math.inf, -math.inf, *limits.get(param, (-1.0,))):
            a = base.copy()
            a[i] = bad
            cases.append((a, "InvalidInput:" + param))
    return cases


def inputs() -> list:
    """Return normal cases, every clearness bin, the values at and below each bound, and errors."""
    base = [30.0, 180.0, 40.0, 150.0, 800.0, 100.0, 1361.0, 1.3]
    cases = []
    for tilt in (0.0, 1e-6, 30.0, 60.0, 90.0, 135.0, 180.0):
        cases.extend(([tilt, *base[1:2], zen, *base[3:]], "-")
                     for zen in (0.0, 30.0, 60.0, 84.9, 85.1, 89.0, 100.0))
    for dni in (0.0, 50.0, 300.0, 800.0, 3000.0):
        for dhi in (10.0, 100.0, 500.0):
            cases.extend(([*base[:4], dni, dhi, base[6], am], "-") for am in (0.0, 1.0, 5.0))
    for dni in (6.5, 23.0, 50.0, 95.0, 180.0, 350.0, 520.0):
        for off in (0.0, -0.01, 0.01):
            cases.extend(([tilt, 180.0, 0.0, 180.0, dni + off, 100.0, 1361.0, 1.0], "-")
                         for tilt in (0.0, 45.0))
    cases.extend((
        ([90.0, 180.0, 40.0, 150.0, 3000.0, 500.0, 1361.0, 10.0], "-"),
        ([90.0, 180.0, 40.0, 150.0, 800.0, 0.0, 1361.0, 1.3], "-"),
        ([30.0, -360.0, 40.0, 360.0, 800.0, 100.0, 1361.0, 1.3], "-"),
    ))
    return cases + bad_inputs(base)


def write(date: str) -> None:
    """Write both data files."""
    target = HERE.parent.parent / "tests" / "data"
    with np.errstate(over="ignore", under="ignore", invalid="ignore", divide="ignore"):
        for dt, suffix, kind in ((np.float64, "", "f64"), (np.float32, "_f32", "f32")):
            eps = 2.0 ** (-23 if dt is np.float32 else -52)
            huge = float(np.finfo(dt).max)
            novalue = [[30.0, 180.0, 40.0, 150.0, 800.0, huge, 1361.0, huge]]
            rows = []
            cases = [*inputs(), *((a, "NoValue") for a in novalue)]
            for name, part in PARTS:
                for args, error in cases:
                    if error != "-" and part not in {"-", "0"}:
                        continue
                    fields = [name, *[repr(v) for v in args], part]
                    if error != "-":
                        rows.append([*fields, error, "-", "-", "-", "-"])
                        continue
                    rounded = [float(dt(v)) for v in args]
                    o, scale = oracle(name, part, [mp.mpf(v) for v in rounded])
                    scale = float(scale)
                    gap = abs(mirror(name, part, rounded, dt) - float(o))
                    k = 2 ** math.ceil(math.log2(max(16, 4 * gap / (eps * scale))))
                    x = mirror(name, part, rounded, np.float64, stable=False)
                    rows.append([*fields, "-", repr(float(o)), repr(scale), str(k), repr(x)])
            header = (f"# generator: tools/oracle/gen_perez.py 1.0; "
                      f"python {platform.python_version()}; "
                      f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}\n"
                      f"# {kind}; O: mpmath {mp.mp.dps} digits, rounded; "
                      "P: tests/perez_sky_diffuse.rs.\n"
                      "# |y-o| <= k eps scale; eps=2^-52 or 2^-23; scale=dhi*(1+sum of |parts|"
                      " and |D|); k>=16, power of two covering 4x numpy mirror error.\n"
                      "# X: numpy float64, searchsorted bins and textbook tilt factor. No Rust.\n")
            text = header + "\t".join(COLUMNS) + "\n"
            text += "".join("\t".join(row) + "\n" for row in rows)
            (target / f"perez_sky_diffuse{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    write(parser.parse_args().date)
