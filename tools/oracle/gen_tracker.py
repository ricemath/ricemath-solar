"""Generate reference rows for the single-axis tracker functions; never calls Rust.

Route O: mpmath at 70 digits on the rounded inputs. Route S: a vector check of the panel normal
(Rodrigues rotation about the axis vector). Route X: numpy float64 with vectors.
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
mp.mp.dps = 70
COLUMNS = ["function"] + [f"a{i}" for i in range(1, 8)] + ["error", "o", "scale", "k", "x"]
AXES = [(0.0, 180.0), (10.0, 180.0), (0.0, 90.0), (20.0, 200.0)]
GCRS = [0.3, 0.5, 1.0]
MAX_ANGLES = [45.0, 90.0]
ROTATIONS = [-75.0, -60.0, -45.0, -30.0, -12.5, -5.0, 5.0, 12.5, 30.0, 45.0, 60.0, 75.0]
TINY = mp.mpf(10) ** -40


def suns() -> list:
    """Thirty sun places (zenith, azimuth), fixed by a formula."""
    return [(float(12 + (i * 23) % 75), round(45 + i * 270 / 29, 1)) for i in range(30)]


def frame_mp(tilt: mp.mpf, az: mp.mpf) -> tuple:
    """Return the axis vector and the in-plane normal at 70 digits."""
    b, g = tilt * mp.pi / 180, az * mp.pi / 180
    axis = [mp.cos(b) * mp.sin(g), mp.cos(b) * mp.cos(g), mp.sin(b)]
    zp = [-mp.sin(b) * mp.sin(g), -mp.sin(b) * mp.cos(g), mp.cos(b)]
    return axis, zp


def ideal_mp(a: list) -> mp.mpf:
    """Ideal rotation: the sun vector in the tracker frame, atan2(x, z) in degrees."""
    z, d, b = a[0] * mp.pi / 180, (a[1] - a[3]) * mp.pi / 180, a[2] * mp.pi / 180
    across = mp.sin(z) * mp.sin(d)
    normal = mp.cos(b) * mp.cos(z) - mp.sin(b) * mp.sin(z) * mp.cos(d)
    return mp.atan2(across, normal) * 180 / mp.pi


def surface_mp(rot: mp.mpf, tilt: mp.mpf, az: mp.mpf) -> tuple:
    """Panel normal tilt and azimuth in degrees (azimuth in [0, 360))."""
    b, g, t = tilt * mp.pi / 180, az * mp.pi / 180, rot * mp.pi / 180
    east = mp.cos(g) * mp.sin(t) - mp.sin(b) * mp.sin(g) * mp.cos(t)
    north = -mp.sin(b) * mp.cos(g) * mp.cos(t) - mp.sin(g) * mp.sin(t)
    up = mp.cos(b) * mp.cos(t)
    tl = mp.atan2(mp.sqrt(east * east + north * north), up) * 180 / mp.pi
    ac = mp.atan2(east, north) * 180 / mp.pi
    return tl, ac + 360 if ac < 0 else ac


def route_s(rot: mp.mpf, tilt: mp.mpf, az: mp.mpf, sun: list | None) -> None:
    """Route S: Rodrigues rotation of the in-plane normal; the ideal angle maximizes n . s."""
    axis, zp = frame_mp(tilt, az)
    t = rot * mp.pi / 180
    cross = [axis[1] * zp[2] - axis[2] * zp[1], axis[2] * zp[0] - axis[0] * zp[2],
             axis[0] * zp[1] - axis[1] * zp[0]]
    n = [zp[i] * mp.cos(t) + cross[i] * mp.sin(t) for i in range(3)]
    tl, _ = surface_mp(rot, tilt, az)
    assert abs(mp.acos(n[2]) * 180 / mp.pi - tl) < TINY or tl < 1e-20
    if sun is not None:
        s = [mp.sin(sun[0]) * mp.sin(sun[1]), mp.sin(sun[0]) * mp.cos(sun[1]), mp.cos(sun[0])]
        best = sum(n[i] * s[i] for i in range(3))
        along = sum(axis[i] * s[i] for i in range(3))
        assert abs(best - mp.sqrt(1 - along * along)) < TINY


def oracle(name: str, a: list, *, check: bool = False) -> mp.mpf:
    """Evaluate the closed forms at 70 digits."""
    if name == "tracker_ideal_rotation":
        return ideal_mp(a)
    if name == "tracker_rotation":
        th = ideal_mp(a)
        if check:
            route_s(th, a[2], a[3], [a[0] * mp.pi / 180, a[1] * mp.pi / 180])
        ratio = abs(mp.cos(th * mp.pi / 180)) / a[5]
        if a[6] and ratio < 1:
            turn = mp.acos(ratio) * 180 / mp.pi
            th = th + turn if th < 0 else th - turn
        return max(-a[4], min(a[4], th))
    tl, ac = surface_mp(*a)
    return tl if name == "tracker_surface" else ac


def mirror(name: str, a: list, dt: type) -> float:
    """Rust operation order in numpy at the given float type."""
    f = fm.Backend("f64" if dt is np.float64 else "f32")
    x = [f.c(v) for v in a]
    if name in ("tracker_ideal_rotation", "tracker_rotation"):
        z, d, b = f.rad(x[0]), f.rad(x[1] - x[3]), f.rad(x[2])
        th = f.deg(np.arctan2(np.sin(z) * np.sin(d),
                              np.cos(b) * np.cos(z) - np.sin(b) * np.sin(z) * np.cos(d)))
        if name == "tracker_ideal_rotation":
            return float(th)
        ratio = np.abs(np.cos(f.rad(th))) / x[5]
        if a[6] and ratio < 1:
            turn = f.deg(np.arccos(ratio))
            th = th + turn if th < 0 else th - turn
        return float(min(max(th, -x[4]), x[4]))
    b, g, t = f.rad(x[1]), f.rad(x[2]), f.rad(x[0])
    sb, cb, sg, cg, st, ct = np.sin(b), np.cos(b), np.sin(g), np.cos(g), np.sin(t), np.cos(t)
    east = cg * st - sb * sg * ct
    north = -(sb * cg * ct) - sg * st
    if name == "tracker_surface":
        return float(f.deg(np.arctan2(np.sqrt(east * east + north * north), cb * ct)))
    az = float(f.deg(np.arctan2(east, north)))
    return az + 360 if az < 0 else az


def textbook(name: str, a: list) -> float:
    """Route X: numpy float64 vectors, no shared code with the formulas above."""
    r = np.radians
    if name in ("tracker_ideal_rotation", "tracker_rotation"):
        z, sa = r(a[0]), r(a[1])
        sun = np.array([np.sin(z) * np.sin(sa), np.sin(z) * np.cos(sa), np.cos(z)])
        b, g = r(a[2]), r(a[3])
        axis = np.array([np.cos(b) * np.sin(g), np.cos(b) * np.cos(g), np.sin(b)])
        zp = np.array([-np.sin(b) * np.sin(g), -np.sin(b) * np.cos(g), np.cos(b)])
        th = float(np.degrees(np.arctan2(sun @ np.cross(axis, zp), sun @ zp)))
        if name == "tracker_ideal_rotation":
            return th
        ratio = abs(math.cos(math.radians(th))) / a[5]
        if a[6] and ratio < 1:
            th -= math.copysign(math.degrees(math.acos(ratio)), th)
        return max(-a[4], min(a[4], th))
    b, g, t = r(a[1]), r(a[2]), r(a[0])
    axis = np.array([np.cos(b) * np.sin(g), np.cos(b) * np.cos(g), np.sin(b)])
    zp = np.array([-np.sin(b) * np.sin(g), -np.sin(b) * np.cos(g), np.cos(b)])
    n = zp * np.cos(t) + np.cross(axis, zp) * np.sin(t)
    if name == "tracker_surface":
        return float(np.degrees(np.arccos(np.clip(n[2], -1, 1))))
    return float(np.degrees(np.arctan2(n[0], n[1])) % 360)


def inputs() -> list:
    """Return (function, args, error) rows; error is '-' for a normal row."""
    rows = []
    for tilt, az in AXES:
        for zen, sun_az in suns():
            rows.append(("tracker_ideal_rotation", [zen, sun_az, tilt, az], "-"))
            for gcr in GCRS:
                rows.extend(("tracker_rotation", [zen, sun_az, tilt, az, mx, gcr, bt], "-")
                            for mx in MAX_ANGLES for bt in (0.0, 1.0))
        for rot in ROTATIONS:
            rows.append(("tracker_surface", [rot, tilt, az], "-"))
            rows.append(("tracker_surface_azimuth", [rot, tilt, az], "-"))
    return rows + error_rows()


def error_rows() -> list:
    """Return the rows that must give an error."""
    rows = []
    base = [50.0, 120.0, 10.0, 180.0, 60.0, 0.5, 1.0]
    nan = math.nan
    bad = [(0, nan, "solar_zenith"), (0, 181.0, "solar_zenith"), (1, 400.0, "solar_azimuth"),
           (2, 90.0, "axis_tilt"), (2, -1.0, "axis_tilt"), (3, nan, "axis_azimuth"),
           (4, 0.0, "max_angle"), (4, 91.0, "max_angle"), (5, 0.0, "gcr"), (5, 1.5, "gcr")]
    for i, v, nm in bad:
        a = [*base[:i], v, *base[i + 1:]]
        rows.append(("tracker_rotation", a, f"InvalidInput:{nm}"))
        if i < 4:
            rows.append(("tracker_ideal_rotation", a[:4], f"InvalidInput:{nm}"))
    for zen in (90.0, 120.0):
        rows.append(("tracker_rotation", [zen, *base[1:]], "NoValue"))
    for nm, a in (("rotation", [181.0, 10.0, 180.0]), ("axis_tilt", [10.0, 90.0, 180.0]),
                  ("axis_azimuth", [10.0, 10.0, nan])):
        rows.append(("tracker_surface", a, f"InvalidInput:{nm}"))
        rows.append(("tracker_surface_azimuth", a, f"InvalidInput:{nm}"))
    return rows


def partial(name: str, exact: list, i: int) -> Callable[[mp.mpf], mp.mpf]:
    """Return the function of argument i alone, the others fixed."""
    def g(u: mp.mpf) -> mp.mpf:
        return oracle(name, [u if j == i else w for j, w in enumerate(exact)])
    return g


def make_rows(dt: type) -> list:
    """Measure each row: C8 bound k against the numpy mirror of the same float type."""
    eps = 2.0 ** (-23 if dt is np.float32 else -52)
    f = fm.Backend("f32" if dt is np.float32 else "f64")
    rows = []
    for name, args, error in inputs():
        fields = [name, *[repr(v) for v in args], *(["-"] * (7 - len(args)))]
        if error != "-":
            rows.append([*fields, error, "-", "-", "-", "-"])
            continue
        rounded = [float(f.c(v)) for v in args]
        if name == "tracker_rotation":
            rounded[6] = args[6]
        exact = [mp.mpf(v) for v in rounded]
        o = oracle(name, exact, check=dt is np.float64)
        if name.startswith("tracker_surface") and dt is np.float64:
            route_s(exact[0], exact[1], exact[2], None)
        scale = abs(o)
        for i, v in enumerate(exact):
            if name == "tracker_rotation" and i == 6:
                continue
            scale += abs(v * mp.diff(partial(name, exact, i), v))
        scale = float(scale) or 1.0
        gap = abs(mirror(name, rounded, dt) - float(o))
        if name == "tracker_surface_azimuth":
            gap = min(gap, 360 - gap)
        k = 2 ** math.ceil(math.log2(max(16, 4 * gap / (eps * scale))))
        rows.append([*fields, "-", repr(float(o)), repr(scale), str(k),
                     repr(textbook(name, rounded))])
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
            header = (f"# generator: tools/oracle/gen_tracker.py 1.0; "
                      f"python {platform.python_version()}; mpmath {mp.__version__}; "
                      f"numpy {np.__version__}; date {date}\n"
                      f"# {kind}; route O: mpmath 70 digits on the rounded inputs; "
                      "route S: vector check of the panel normal; route P in tests/tracker.rs.\n"
                      "# C8: |y-o| <= k eps scale; eps=2^-52 or 2^-23; "
                      "scale=|o|+sum |a do/da| (1 for exact zero); k >=16, "
                      "power of two covering 4 times the numpy mirror error. "
                      "a7 of tracker_rotation is backtrack (1 or 0). Azimuth compares modulo 360.\n"
                      "# Route X: numpy float64 vectors; "
                      "|y-x| <= k eps scale + |x-o|. No Rust is called.\n")
            text = header + "\t".join(COLUMNS) + "\n"
            text += "".join("\t".join(row) + "\n" for row in rows)
            (target / f"tracker{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
