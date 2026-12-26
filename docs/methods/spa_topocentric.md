# Methods: SPA topocentric

## spa_topocentric

**What it calculates.** The sun position as seen from a site: hour angle, right ascension, declination, elevation without and with refraction, zenith and azimuth (eastward from north), in degrees.

**Equation.** Local hour angle `H = wrap(nu + L - alpha)`. Parallax of the sun: `xi = 8.794 / (3600 R)` (degrees, `R` in AU). Site terms: `u = atan(0.99664719 tan phi)`, `he = E / 6378140`, `x = cos u + he cos phi`, `y = 0.99664719 sin u + he sin phi`, with `E` the elevation in m. `d_alpha = atan2(-x sin xi sin H, cos delta - x sin xi cos H)`, `delta' = atan2((sin delta - y sin xi) cos d_alpha, cos delta - x sin xi cos H)`. `H' = H - d_alpha`. Elevation without refraction `e0 = asin(sin phi sin delta' + cos phi cos delta' cos H')`. Refraction `de = (P / 1010) (283 / (273 + T)) 1.02 / (60 tan(e0 + 10.3 / (e0 + 5.11)))`, and 0 when `e0 < -(0.26667 + r0)`. Elevation `e = e0 + de`, zenith `90 - e`, azimuth `wrap(atan2(sin H', cos H' sin phi - tan delta' cos phi) + 180)`.

**Steps the code does.** Check the geocentric input (finite right ascension and sidereal time, declination in `[-90, 90]`, radius above 0) and the site (latitude, longitude, elevation, pressure in `(0, 5000]` mbar, temperature, refraction limit `r0` in `[-5, 5]`). Compute `H`, the parallax terms, `d_alpha`, `delta'`, `H'`, `e0`, `de`, then the outputs. Check each output for finite values.

**Valid range and errors.** As in the checks; other values give `InvalidInput`.

**Source.** The solar position algorithm of Reda and Andreas (2004), `reda2004`. The work was not read here; the locator is missing. The constants (8.794, 0.99664719, 6378140, 1.02, 10.3, 5.11, 0.26667) are given by that algorithm and are not derived here.
