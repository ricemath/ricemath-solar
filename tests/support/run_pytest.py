"""Run pytest on the given paths against the repository build of the C library."""

import os
import sys
from pathlib import Path

import pytest

root = Path(__file__).resolve().parents[2]
os.environ.setdefault("RICEMATH_SOLAR_LIB", str(root / "target/release/libricemath_solar_capi.so"))
sys.path[:0] = [str(root / "python"), str(root / "tests/support")]
raise SystemExit(pytest.main(["-q", "-x", "-p", "no:cacheprovider", *sys.argv[1:]]))
