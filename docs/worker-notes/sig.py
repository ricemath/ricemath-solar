import os, sys, inspect
os.environ["RICEMATH_SOLAR_LIB"] = os.path.abspath("target/release/libricemath_solar_capi.so")
sys.path.insert(0, 'python')
import pyrmathsolar as p
for n in ('spa_geocentric','spa_topocentric','solar_position','sun_rise_transit_set','table_iam','sapm_iam','tracker_rotation','hour_angle'):
    f = getattr(p, n); print(n, inspect.signature(f))
print([x for x in dir(p) if x[0].isupper()])
print(p.erbs(800,30,1367))
