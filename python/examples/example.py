"""Print the C example calculations through the Python package."""

import sys

import ricemath_solar as solar

site = solar.Site(39.742476, -105.1786, 1830.14, 820, 11, 0.5667)
jd = solar.julian_day(2003, 10, 17 + 70230 / 86400.0)
sys.stdout.write(f"julian_day {jd:.17g}\n")
pos = solar.solar_position(jd, 67, site)
sys.stdout.write(f"zenith {pos.zenith:.15g} azimuth {pos.azimuth:.15g}\n")
et = solar.extraterrestrial_irradiance(1, 1361)
sys.stdout.write(f"extraterrestrial_irradiance {et:.17g}\n")
c = solar.ineichen_perez(40, 1.5, 3, 500, 1367)
sys.stdout.write(f"ineichen_perez ghi {c.ghi:.17g} dni {c.dni:.17g} dhi {c.dhi:.17g}\n")
e = solar.erbs_f32(500, 40, 1367)
sys.stdout.write(f"erbs_f32 ghi {e.ghi:.9g} dni {e.dni:.9g} dhi {e.dhi:.9g}\n")
try:
    solar.relative_air_mass(90.5)
except solar.NoValueError as error:
    sys.stdout.write(
        f"relative_air_mass(90.5): code {error.status} "
        f"kind {error.kind_name} reason {error.reason}\n"
    )
sys.stdout.write(f"version {solar.__version__}\n")
