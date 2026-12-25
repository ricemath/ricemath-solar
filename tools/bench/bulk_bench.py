"""Measure ns for each row of a Python loop, one bulk call and a Rust loop (ross_temperature).

Run: python3 tools/bench/bulk_bench.py --rows 1000
It prints one line: `function rows python_loop_ns bulk_call_ns rust_loop_ns` (best of seven runs).
Needs the C library (RICEMATH_SOLAR_LIB or target/release) and cargo for the Rust loop.
"""

import argparse
import asyncio
import importlib
import os
import sys
import time
from array import array
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
os.environ.setdefault("RICEMATH_SOLAR_LIB", str(ROOT / "target/release/libricemath_solar_capi.so"))
sys.path[:0] = [str(ROOT / "python")]
solar = importlib.import_module("pyrmathsolar")

NAME = "ross_temperature"


def best(run: Callable[[], None], rows: int, reps: int) -> float:
    """Return the best ns for each row over seven runs of reps calls."""
    least = float("inf")
    for _ in range(7):
        start = time.perf_counter()
        for _ in range(reps):
            run()
        least = min(least, (time.perf_counter() - start) * 1e9 / (reps * rows))
    return least


async def _cargo(command: list[str]) -> str:
    """Run the cargo command in the repository and return its stdout."""
    proc = await asyncio.create_subprocess_exec(*command, cwd=ROOT, stdout=asyncio.subprocess.PIPE)
    out, _ = await proc.communicate()
    if proc.returncode:
        message = f"cargo bench failed with status {proc.returncode}"
        raise SystemExit(message)
    return out.decode()


def rust_loop(rows: int) -> float:
    """Run the Rust bench for the loop and return its ns for each row."""
    command = ["cargo", "bench", "--offline", "--bench", "bulk_rows", "--", str(rows)]
    done = asyncio.run(_cargo(command))
    for line in done.splitlines():
        if line.startswith("rust_loop "):
            return float(line.split()[2])
    message = "no rust_loop line in the output of the bench"
    raise SystemExit(message)


def main() -> None:
    """Parse the row count, measure the three forms and print one line."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--rows", type=int, default=1000)
    rows = parser.parse_args().rows
    ghi = array("d", [100.0 + (i % 900) for i in range(rows)])
    plain = solar.ross_temperature
    reps = max(1, 200_000 // rows)

    def loop() -> None:
        for g in ghi:
            plain(g, 20.0, 45.0)

    out, status = array("d", bytes(8 * rows)), array("i", bytes(4 * rows))
    cols = [ghi, array("d", [20.0]), array("d", [45.0])]

    def bulk() -> None:
        solar.call_batch(NAME, cols, [out], status)

    line = (NAME, rows, best(loop, rows, reps), best(bulk, rows, reps), rust_loop(rows))
    sys.stdout.write("{} {} {:.2f} {:.2f} {:.2f}\n".format(*line))


if __name__ == "__main__":
    main()
