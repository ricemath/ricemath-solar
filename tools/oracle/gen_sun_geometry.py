"""Generate analytic solar geometry data; no Rust calls or library solar code."""
import argparse
import pathlib
import platform
from functools import partial
from importlib import import_module

import numpy as np

mp = import_module("mpmath")


def oracle(name: str, *args: object) -> object:
    """Route O: closed forms at 70 digits on rounded inputs."""
    a = [mp.mpf(v) for v in args]
    if name == "hour_angle":
        return (15 * (a[0] - 12) + a[1] + a[2] / 4 + 180) % 360 - 180
    p, d = [v * mp.pi / 180 for v in a[:2]]
    u, v = mp.sin(p) * mp.sin(d), mp.cos(p) * mp.cos(d)
    ws = mp.pi if u >= v else 0 if -u >= v else mp.acos(-u / v)
    if name == "sunset_hour_angle":
        return ws * 180 / mp.pi
    if name == "daily_extraterrestrial_horizontal":
        return 24 / mp.pi * a[2] * (v * mp.sin(ws) + ws * u)
    h = a[2] * mp.pi / 180
    if name == "analytic_sun_position":
        return mp.acos(min(1, max(-1, u + v * mp.cos(h)))) * 180 / mp.pi
    az = mp.atan2(mp.sin(h), mp.cos(h) * mp.sin(p) - mp.tan(d) * mp.cos(p))
    return (az * 180 / mp.pi + 180) % 360


def textbook(name: str, a: list) -> float:
    """Route X: rotated equatorial vector; daily 20000-step trapezoid."""
    if name == "hour_angle":
        return float(((a[0] / 24 + a[1] / 360 + a[2] / 1440) % 1) * 360 - 180)
    p, d = np.radians(a[:2])
    rotation = np.array([[-np.sin(p), 0, np.cos(p)], [0, -1, 0], [np.cos(p), 0, np.sin(p)]])
    if name == "daily_extraterrestrial_horizontal":
        h = np.linspace(-np.pi, np.pi, 20001)
        sun = [np.cos(d) * np.cos(h), np.cos(d) * np.sin(h), np.full_like(h, np.sin(d))]
        up = (rotation @ np.array(sun))[2]
        return float(a[2] * 12 / np.pi * np.trapezoid(np.maximum(up, 0), h))
    if name == "sunset_hour_angle":
        ratio = np.clip(-np.tan(p) * np.tan(d), -1, 1)
        return float(np.degrees(np.arctan2(np.sqrt(1 - ratio * ratio), ratio)))
    h = np.radians(a[2])
    north, east, up = rotation @ np.array([np.cos(d) * np.cos(h), np.cos(d) * np.sin(h), np.sin(d)])
    angle = (np.arccos(np.clip(up, -1, 1)) if name == "analytic_sun_position"
             else np.arctan2(east, north) % (2 * np.pi))
    return float(np.degrees(angle))


if __name__ == "__main__":
    # Write both data files with the same precision for values and sensitivity bounds.
    mp.mp.dps = 70
    hours = [(0, 0, 0), (24, 180, 30), (0, -180, -30)]
    rows = [("hour_angle", list(a), "-") for a in hours]
    for a in ((40, 20, -60), (-40, -20, 60)):
        rows.extend((name, list(a), "-") for name in ("analytic_sun_position", "azimuth"))
    for p, d in ((40, 20), (80, 24), (80, -24), (-90, -24), (90, -24)):
        rows.extend([( "sunset_hour_angle", [p, d, 0], "-"),
                     ("daily_extraterrestrial_horizontal", [p, d, 1361], "-")])
    rows = [*rows,
            ("hour_angle", [25, 0, 0], "hours_ut"),
            ("hour_angle", [12, 181, 0], "longitude"),
            ("hour_angle", [12, 0, 31], "equation_of_time"),
            ("analytic_sun_position", [91, 0, 0], "latitude"),
            ("analytic_sun_position", [0, 25, 0], "declination"),
            ("analytic_sun_position", [0, 0, 181], "hour_angle"),
            ("sunset_hour_angle", [float("nan"), 0, 0], "latitude"),
            ("sunset_hour_angle", [0, 25, 0], "declination"),
            ("daily_extraterrestrial_horizontal", [91, 0, 1361], "latitude"),
            ("daily_extraterrestrial_horizontal", [0, -25, 1361], "declination"),
            ("daily_extraterrestrial_horizontal", [0, 0, -1], "dni_extra")]

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for kind, suffix in ((np.float64, ""), (np.float32, "_f32")):
        header = (f"# generator: tools/oracle/gen_sun_geometry.py 1.1; date {date}; "
                  f"{kind.__name__}; python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                  "O: mpmath 70 digits rounded inputs; X: numpy vector / 20000-step trapezoid; "
                  "P: tests/sun_geometry.rs; "
                  "# C8: |y-o| <= k eps scale; eps=2^-52 or 2^-23; "
                  "scale=max(|o|,1)+sum|a do/da|; k=16.\n"
                  "# X bound: k eps scale + |x-o|; azimuth modulo 360; errors name invalid input.\n"
                  "function\ta1\ta2\ta3\terror\to\tscale\tk\tx\n")
        lines = []
        for name, args, error in rows:
            a = [mp.mpf(float(kind(v))) for v in args]
            fields = [name, *[repr(float(v)) for v in a], error]
            if error == "-":
                o = mp.mpf(oracle(name, *a))
                scale = max(abs(o), 1)
                for i, v in enumerate(a):
                    orders = tuple(int(j == i) for j in range(len(a)))
                    scale += abs(v * mp.diff(partial(oracle, name), tuple(a), orders))
                x = textbook(name, [float(v) for v in a])
                fields += [repr(float(o)), repr(float(scale)), "16", repr(x)]
            else:
                fields += ["-"] * 4
            lines.append("\t".join(fields))
        target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        target /= f"sun_geometry{suffix}.tsv"
        target.write_text(header + "\n".join(lines) + "\n", encoding="utf-8")

