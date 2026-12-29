# First steps with pyrmathsolar

This notebook shows how to use the solar library from Python.
The library finds where the Sun is for a place and time.
It estimates the sunlight that reaches the ground and a tilted panel.
It also gives a result with its uncertainty.
Angles are in degrees. Irradiance is in W/m².

```python
%pip install -q pyrmathsolar==0.1.2
```

Import the package. The version tells you which release you use.

```python
import pyrmathsolar as solar

print("version", solar.__version__)
```

## Task 1: where is the Sun?

Give a site and a time. The site has latitude and longitude in degrees (north and east are positive), elevation in metres, pressure in millibar, temperature in °C and a refraction constant in degrees.
The time is a Julian day in UT. The value 67 is delta-T in seconds.
Zenith is the angle from straight up. Azimuth runs east from north.

```python
site = solar.Site(
    latitude=39.742476,
    longitude=-105.1786,
    elevation=1830.14,
    pressure=820,
    temperature=11,
    atmospheric_refraction=0.5667,
)
jd = solar.julian_day(2003, 10, 17 + 70230 / 86400)
position = solar.solar_position(jd, 67, site)
print("zenith", repr(position.zenith))
print("azimuth", repr(position.azimuth))
```

## Task 2: clear-sky irradiance

Take a Sun with a zenith of 60 degrees.
The relative air mass has no unit. The absolute air mass uses the pressure in Pa.
The Haurwitz model gives the global horizontal irradiance (GHI) in W/m².
The Ineichen and Perez model gives GHI, direct normal (DNI) and diffuse horizontal (DHI) irradiance. It needs a Linke turbidity, which you must supply.

```python
zenith = 60.0
relative = solar.relative_air_mass(zenith)
absolute = solar.absolute_air_mass(relative, 101325.0)
extra = solar.extraterrestrial_irradiance(1.0, 1361.0)
print("relative air mass", repr(relative))
print("haurwitz ghi", repr(solar.haurwitz_ghi(zenith)))
clear = solar.ineichen_perez(zenith, absolute, 3.0, 0.0, extra)
print("ineichen ghi", round(clear.ghi, 6), "dni", round(clear.dni, 6), "dhi", round(clear.dhi, 6))
```

## Task 3: irradiance on a tilted plane

A plane has a tilt of 30 degrees from horizontal and faces south (azimuth 180).
The Sun has a zenith of 30 degrees and an azimuth of 180.
The plane gets three parts: the beam, the sky diffuse light and the light that the ground reflects.
Use an albedo of 0.2.

```python
tilt, azimuth = 30.0, 180.0
beam = solar.beam_component(tilt, azimuth, 30.0, 180.0, 800.0)
sky = solar.isotropic_sky_diffuse(tilt, 500.0)
ground = solar.ground_diffuse(tilt, 800.0, 0.2)
print("beam", repr(beam))
print("sky diffuse", repr(sky))
print("ground", repr(ground))
print("total", repr(beam + sky + ground))
```

## A result with an uncertainty

You can give an input as a value with a standard deviation.
The result then has a nominal value and a standard deviation.
Here the irradiance of 800 W/m² has a standard deviation of 5 W/m².
The class below is small: it holds the two numbers and supports `+`, `-` and `*` with floats.

```python
class Value:
    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Value(self.nominal - other, self.std_dev)

    def __rmul__(self, k):
        return Value(k * self.nominal, abs(k) * self.std_dev)

    def __radd__(self, other):
        return Value(other + self.nominal, self.std_dev)


plain = solar.faiman_temperature(800.0, 25.0, 2.0, 25.0, 6.0)
measured = solar.faiman_temperature(Value(800.0, 5.0), 25.0, 2.0, 25.0, 6.0)
print(f"plain:     {plain:.4f}")
print(f"uncertain: {measured.nominal:.4f} +/- {measured.std_dev:.4f}")
```

## An error and how to read it

Zenith is an angle from straight up.
A Sun below the horizon has a zenith above 90 degrees, and air mass has no value there.
The library raises `NoValueError`. Its `reason` tells you why.

```python
try:
    solar.relative_air_mass(90.5)
except solar.NoValueError as error:
    print(error.reason)
```

## A table made with a loop

A loop gives the Haurwitz GHI for some zenith angles.

```python
for z in (0, 30, 45, 60, 75):
    print(f"{z:3d} deg  {solar.haurwitz_ghi(float(z)):9.4f} W/m2")
```

## Exercise

Make the plane flat: set the tilt to 0.
What is the total irradiance on it for the Sun of task 3?
The answer follows in the next cell.

```python
flat = solar.beam_component(0.0, 180.0, 30.0, 180.0, 800.0) + solar.isotropic_sky_diffuse(0.0, 500.0)
print("answer", round(flat, 6))
```

A picture is optional. The next cell draws one only when matplotlib is there. It prints nothing.

```python
try:
    import matplotlib.pyplot as plt

    angles = [float(a) for a in range(0, 90, 5)]
    plt.plot(angles, [solar.haurwitz_ghi(a) for a in angles])
    plt.xlabel("zenith (deg)")
    plt.ylabel("GHI (W/m2)")
    plt.close()
except ImportError:
    pass
```

## Links

Read the [function page](https://github.com/ricemath/ricemath-solar/blob/main/docs/pages/functions.md) for each function.
The [source](https://github.com/ricemath/ricemath-solar) is open.
