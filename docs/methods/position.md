# Methods: sun position and sun times

Angles are in degrees at the interface.

## solar_position

**What it calculates.** The topocentric position of the sun (hour angle, right ascension, declination, elevation without and with refraction, zenith, azimuth) for a Julian day, a delta T and a site.

**Equation.** None of its own. It is the sequence `spa_topocentric(spa_geocentric(jd, delta_t), site)`; the equations are in `docs/methods/spa_geocentric.md` and `docs/methods/spa_topocentric.md`.

**Steps the code does.** Call `spa_geocentric(jd, delta_t)`. Pass its result and the site to `spa_topocentric`. Check each field of the result for finite values and return them.

**Valid range and errors.** The ranges of the two functions. Their errors pass through.

**Source.** The solar position algorithm of Reda and Andreas (2004), `reda2004`. The work was not read here; the locator is missing.

## sun_rise_transit_set

**What it calculates.** The transit, sunrise and sunset of the sun on one day, as fractions of the day (0 to 1) after 0 h UT.

**Equation.** With `phi` latitude, `delta` declination at 0 h UT, horizon altitude `h0 = -0.8333` degrees: `cos(H0) = (sin h0 - sin phi sin delta) / (cos phi cos delta)`. Transit `m0 = (alpha - L - nu) / 360`; sunrise `m1 = m0 - H0 / 360`; sunset `m2 = m0 + H0 / 360`. Symbols: `alpha` right ascension, `L` longitude (east positive), `nu` apparent sidereal time at 0 h UT (degrees). Each `m` is corrected once: `nu_m = nu + 360.985647 m`, `n = m + delta_t / 86400`, `alpha` and `delta` are interpolated at `n` by `y(n) = y0 + n (a + b + n (b - a)) / 2`, with `a` and `b` the differences between the neighbour days (wrapped to `[-180, 180)`). Then `H = wrap(nu_m + L - alpha)`. Transit: `m += -H / 360`. Rise and set: `m += (alt - h0) / (360 cos delta cos phi sin H)` with `alt = asin(sin phi sin delta + cos phi cos delta cos H)`.

**Steps the code does.** Check `jd_0h_ut` in `[990557.5, 3912880.5]` and that it ends in `.5`. Compute the geocentric position of the day with `delta_t` (it gives the sidereal time and is passed to `spa_topocentric` only to check the site). Then compute the geocentric positions at 0 h of the day before, the day itself and the day after, with delta T = 0. If `|cos H0| >= 1`, give `NoValue`. Wrap the three fractions into `[0, 1)`. Do the single correction above for each. Check that the three results are finite.

**Valid range and errors.** `InvalidInput` for a bad Julian day or site. `NoValue` on a day with no sunrise and sunset (polar day or night). The code does one correction step and does not iterate.

**Source.** The sunrise, transit and sunset procedure that follows Reda and Andreas (2004), `reda2004`. The work was not read here; the locator is missing, and this section was written from the code.

## hour_angle

**What it calculates.** The hour angle of the true sun, in degrees in `[-180, 180)`.

**Equation.** `H = 15 (h - 12) + L + E / 4`, wrapped to `[-180, 180)`. Symbols: `h` hours UT, `L` longitude in degrees (east positive), `E` equation of time in minutes.

**Steps the code does.** Check `h` in `[0, 24]`, `L` in `[-180, 180]`, `E` in `[-30, 30]`. Evaluate the sum. Wrap by `a - 360 floor((a + 180) / 360)`.

**Valid range and errors.** As in the checks; other values give `InvalidInput`.

**Derivation.** The earth turns 15 degrees in one hour. True solar time is `h + L / 15 + E / 60` hours. The hour angle is 15 degrees per hour of the time from solar noon: `15 (h + L / 15 + E / 60 - 12) = 15 (h - 12) + L + E / 4`. The wrap puts the angle in one turn.

## analytic_sun_position

**What it calculates.** The solar zenith and the azimuth (eastward from north) for a latitude, a declination and an hour angle.

**Equation.** `cos z = sin phi sin delta + cos phi cos delta cos H`. `A = atan2(sin H, cos H sin phi - tan delta cos phi) + 180`, wrapped to `[0, 360)`. Symbols: `phi` latitude, `delta` declination, `H` hour angle (degrees).

**Steps the code does.** Check `phi` in `[-90, 90]`, `delta` in `[-24, 24]`, `H` in `[-180, 180]`. Clamp the cosine to `[-1, 1]`, take `acos` for `z`, evaluate the azimuth and wrap.

**Valid range and errors.** As in the checks. There is no refraction and no parallax.

**Derivation.** Write the sun unit vector in equatorial axes: `(cos delta cos H, cos delta sin H, sin delta)`. Rotate about the east axis by `90 - phi` to get the horizon axes. The vertical component is `cos z`, which gives the first equation. The south component is `cos delta cos H sin phi - sin delta cos phi` and the west component is `cos delta sin H`. Dividing both by `cos delta` gives the arguments of `atan2`. Adding 180 degrees turns the south-based angle into an angle from north.

## sunset_hour_angle

**What it calculates.** The hour angle of sunset, in degrees in `[0, 180]`.

**Equation.** `cos(ws) = -tan(phi) tan(delta)`. The code writes `a = sin phi sin delta`, `b = cos phi cos delta` and `ws = acos(-a / b)`; if `a >= b` the result is 180 (sun always up), if `-a >= b` it is 0 (sun always down).

**Steps the code does.** Check `phi` and `delta`, compute `a` and `b`, choose the case.

**Valid range and errors.** `phi` in `[-90, 90]`, `delta` in `[-24, 24]`.

**Derivation.** Set `z = 90` in the equation of `analytic_sun_position`: `0 = sin phi sin delta + cos phi cos delta cos H`. Solve for `cos H`. The outer cases are the values where the right side leaves `[-1, 1]`.

## daily_extraterrestrial_horizontal

**What it calculates.** The extraterrestrial radiation on a horizontal plane over one day, in the unit of `dni_extra` times hours.

**Equation.** `H0 = E (24 / pi) (cos phi cos delta sin ws + ws sin phi sin delta)`, floored at 0. Symbols: `E` normal extraterrestrial irradiance, `ws` sunset hour angle in rad.

**Steps the code does.** Check `phi`, `delta` and `E >= 0`. Compute `ws` with `sunset_hour_angle`. Evaluate the bracket, floor at 0, multiply by `E 24 / pi`. Check that the result is finite.

**Valid range and errors.** As in the checks.

**Derivation.** The irradiance on a horizontal plane is `E cos z`. With `E` and `delta` constant over the day and `dt = (12 / pi) dH` hours per radian, `H0 = E (12 / pi) integral from -ws to ws of (sin phi sin delta + cos phi cos delta cos H) dH`. The integral is `2 (ws sin phi sin delta + cos phi cos delta sin ws)`. This gives the equation.
