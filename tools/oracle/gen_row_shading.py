"""Generate fixed-row shading references (O: 70 digits, X: independent geometry)."""
import argparse
import importlib
import pathlib
import platform
import sys
from importlib.metadata import version

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")
mp = fm.mp
NAMES = ["profile_angle", "masking_angle", "row_shaded_fraction", "masked_sky_view_factor"]
CASES = [
    (0, [0, 180, 180]), (0, [60, 180, 180]), (0, [60, 0, 180]),
    (0, [80, 100, 180]), (0, [90, 180, 180]), (0, [91, 0, 0], "NoValue"),
    (0, [-1, 0, 0], "solar_zenith"), (0, [30, 361, 0], "solar_azimuth"),
    (1, [0, 1, 0]), (1, [30, 0.3, 0]), (1, [45, 0.5, 0.5]),
    (1, [90, 1, 0]), (1, [45, 1, 1]), (1, [30, 0, 0], "gcr"),
    (1, [91, 0.5, 0], "surface_tilt"), (1, [30, 0.5, 2], "slant_height"),
    (2, [5, 45, 0.5]), (2, [60, 30, 0.3]), (2, [0, 90, 1]),
    (2, [90, 0, 1]), (2, [120, 20, 0.5]), (2, [90, 90, 1], "NoValue"),
    (2, [181, 30, 0.5], "profile_angle"), (2, [20, 30, 2], "gcr"),
    (3, [0, 0, 0]), (3, [30, 20, 0]), (3, [90, 90, 0]),
    (3, [30, 91, 0], "masking_angle"),
]


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [(f"# gen_row_shading.py v1; date {args.date}; Python {platform.python_version()}; "
                 f"mpmath {mp.__version__}; numpy {np.__version__}; "
                 f"fluids {version('fluids')}; 70 digits"),
                 "# function a1 a2 a3 error o scale k x; bound k*eps*scale; X adds abs(x-o)"]
        for kind, inputs, *error in CASES:
            a = [float(dtype(v)) for v in inputs]
            expected = error[0] if error else "-"
            o = x = 0.0
            if not error:
                p, q, r = map(mp.mpf, a)
                d = mp.pi / 180
                if kind == 0:
                    exact = mp.atan2(mp.cos(p*d), mp.sin(p*d)*mp.cos((q-r)*d)) / d
                elif kind == 1:
                    exact = mp.atan2((1-r)*mp.sin(p*d), 1/q-(1-r)*mp.cos(p*d)) / d
                elif kind == 2:
                    exact = max(mp.mpf(0), min(mp.mpf(1), 1-mp.sin(p*d)/(r*mp.sin((p+q)*d))))
                else:
                    exact = fm.isotropic_sky_diffuse(fm.MP, p+q, mp.mpf(1))
                o = float(exact)
                # Route X uses independent vectors, shadow rays and sky integration.
                p, q, r = a
                if kind == 0:
                    z, az, surface = np.deg2rad(a)
                    sun = np.array([np.sin(z)*np.cos(az), np.sin(z)*np.sin(az), np.cos(z)])
                    across = np.array([np.cos(surface), np.sin(surface), 0])
                    x = float(np.rad2deg(np.arctan2(sun[2], sun @ across)))
                elif kind == 1:
                    b = np.deg2rad(p)
                    obstacle = np.array([1/q, 0]) + (1-r)*np.array([-np.cos(b), np.sin(b)])
                    x = float(np.rad2deg(np.arctan2(obstacle[1], obstacle[0])))
                elif kind == 2:
                    angle, tilt = np.deg2rad([p, q])
                    panel = np.array([-np.cos(tilt), np.sin(tilt)])
                    sun = np.array([np.cos(angle), np.sin(angle)])
                    intersection = np.linalg.solve(
                        np.column_stack((panel, sun)), panel + np.array([1/r, 0]))
                    x = float(np.clip(intersection[0], 0, 1))
                else:
                    lower = np.deg2rad(p+q)
                    nodes, weights = np.polynomial.legendre.leggauss(32)
                    theta = lower + (nodes+1)*(np.pi-lower)/2
                    x = float((weights @ np.sin(theta))*(np.pi-lower)/4)
                assert abs(o-x) <= 1e-12 * max(1, abs(o)), (kind, a, o, x)
            scale = 180 if kind < 2 else 1
            fields = [NAMES[kind], *map(repr, a), expected, repr(o), str(scale), "16", repr(x)]
            lines.append("\t".join(fields))
        (root / f"row_shading{suffix}.tsv").write_text("\n".join(lines) + "\n")

