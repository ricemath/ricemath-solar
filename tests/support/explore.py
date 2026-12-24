import os
import sys
import warnings
from pathlib import Path

root = Path(__file__).resolve().parents[2]
os.environ.setdefault("RICEMATH_SOLAR_LIB", str(root / "target/release/libricemath_solar_capi.so"))
sys.path[:0] = [str(root / "python"), str(root / "tests/support")]
import pyrmathsolar as s
from lin_uncertain import Lin

warnings.simplefilter("always")
A = Lin.atom
print(s.faiman_temperature(A(800.0, 5), 25.0, 2.0, 25.0, 6.0).std_dev)
print(s.erbs(A(500.0, 5), 40.0, 1361.0))
print(s.erbs(A(500.0, 5), 95.0, 1361.0))
for f in (lambda: s.erbs_diffuse_fraction(A(0.22, 0.01)), lambda: s.erbs_diffuse_fraction(A(0.22, 1e-9)), lambda: s.erbs_diffuse_fraction(A(0.5, 0.01))):
    try:
        print(f())
    except Exception as e:
        print(type(e), e, getattr(e, "position", None))
print(s.relative_air_mass(A(90.0, 1.0)))
print(s.haurwitz_ghi(A(90.0, 1.0)))
print(s.solar_position(2451545.0, 69.0, s.Site(40.0, -100.0, 0.0, 1013.25, 15.0, A(0.5667, 0.01))))
print(s.tracker_rotation(A(40.0, 1), 100.0, 0.0, 180.0, 60.0, 0.4, True))
for f in (
    lambda: s.faiman_temperature(A(800.0, -1), 25.0, 2.0, 25.0, 6.0),
    lambda: s.sapm_iam(30.0, [A(1.0, 1)] * 6),
    lambda: s.julian_day(2000, 1, A(1.0, 1)),
):
    try:
        f()
    except Exception as e:
        print(type(e), e)
