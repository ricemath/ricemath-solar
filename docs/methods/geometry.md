# Methods: geometry

Angles are in degrees at the interface. The code converts them to radians inside.

## cos_angle_of_incidence

**What it calculates.** The cosine of the angle between the sun beam and the normal of a tilted plane. It is dimensionless.

**Equation.** `cos(aoi) = cos(b) cos(z) + sin(b) sin(z) cos(g_s - g_p)`. Symbols: `b` surface tilt, `z` solar zenith, `g_s` solar azimuth, `g_p` surface azimuth, all in degrees.

**Steps the code does.** Check the four angles in argument order. Convert them to radians. Evaluate the equation. Clamp the result to `[-1, 1]`.

**Valid range and errors.** Tilt and zenith in `[0, 180]`; azimuths in `[-360, 360]`. Other values give `InvalidInput`. A negative result means the sun is behind the plane.

**Derivation.** Take east, north and up axes. The sun unit vector is `(sin z sin g_s, sin z cos g_s, cos z)`. The plane normal is `(sin b sin g_p, sin b cos g_p, cos b)`. The cosine of the angle between two unit vectors is their dot product: `sin z sin b (sin g_s sin g_p + cos g_s cos g_p) + cos z cos b`. The bracket is `cos(g_s - g_p)`. This gives the equation. No fitted value is used.

## relative_air_mass

**What it calculates.** The relative optical air mass `m` for an apparent zenith angle, dimensionless (1 at the zenith).

**Equation.** `m = 1 / (cos z + 0.50572 (96.07995 - z)^(-1.6364))`, `z` in degrees.

**Steps the code does.** Check `z` in `[0, 180]`. If `z > 90`, give `NoValue`. Compute the power term, then the sum with `cos z`, then the reciprocal. All of it runs in `f64`; the result is rounded once to the caller type. Check that the result is finite.

**Valid range and errors.** `z` in `[0, 90]`. Above 90 degrees there is no value. Outside `[0, 180]` the input is invalid.

**Source.** Kasten and Young (1989), `kasten1989`. The three constants are fitted values; they cannot be derived. The work was not read on this machine, so the locator is missing. The same equation is quoted in the literature as one of the two formulas of Young (1994), `young1994`; that work was not read either.

## absolute_air_mass

**What it calculates.** The pressure-corrected air mass, dimensionless.

**Equation.** `m_abs = m * (p / 101325)`. Symbols: `m` relative air mass, `p` local pressure in Pa.

**Steps the code does.** Check that `m` and `p` are finite and above zero. Multiply `m` by `p` divided by 101325 Pa. Check that the result is finite.

**Valid range and errors.** `m > 0`, `p > 0`. Other values give `InvalidInput`. An overflow gives `NoValue`.

**Source.** A definition: 101325 Pa is the standard sea-level pressure, and the air mass grows in proportion to the mass of air above the site. No fitted value is used.

## extraterrestrial_irradiance

**What it calculates.** The irradiance on a plane normal to the sun, outside the air, for a day of the year, in the unit of `solar_constant`.

**Equation.** `E = S0 (1.00011 + 0.034221 cos g + 0.00128 sin g + 0.000719 cos 2g + 0.000077 sin 2g)`, with `g = 2 pi (d - 1) / 365` in rad. Symbols: `S0` solar constant (W/m^2), `d` day of the year.

**Steps the code does.** Check `d` in `[1, 367)` and `S0 > 0`. Compute `g`, then the five-term series in `f64`, multiply by `S0`, round once to the caller type, check that the value is finite.

**Valid range and errors.** `d` in `[1, 367)`; fractions of a day are allowed. Other values give `InvalidInput`.

**Source.** The Fourier series of the Earth-Sun distance factor of Spencer (1971), `spencer1971`. The six coefficients are fitted values. The work was not read here, so the locator is missing.

## tracker_ideal_rotation

**What it calculates.** The rotation of a single-axis tracker that points the panel normal at the sun, in degrees.

**Equation.** `theta = atan2(sin z sin(g_s - g_a), cos b cos z - sin b sin z cos(g_s - g_a))`. Symbols: `z` solar zenith, `g_s` solar azimuth, `b` axis tilt, `g_a` axis azimuth (degrees).

**Steps the code does.** Check the four angles in argument order (`z` in `[0, 180]`, azimuths in `[-360, 360]`, `b` in `[0, 90)`). Convert to radians. Build the two arguments of `atan2` and convert the result to degrees. Check that it is finite.

**Valid range and errors.** As in the checks above. The sign is positive for a clockwise turn when you look along the axis azimuth.

**Derivation.** Write the sun vector in the tracker frame: the first axis along the tracker axis, the second across it in the horizontal plane, the third up. The panel normal moves in the plane that is normal to the tracker axis. The two components of the sun vector in that plane are the sine part across the axis, `sin z sin(g_s - g_a)`, and the part along the rotated vertical, `cos b cos z - sin b sin z cos(g_s - g_a)`. The normal points at the sun when its angle equals the angle of this projection, which is the `atan2` of the two parts. This is the vector projection that the usual one-axis tracker papers use (`marion2013`, `anderson2020`; not read here).

## tracker_rotation

**What it calculates.** The tracker rotation with optional backtracking and a travel limit, in degrees.

**Equation.** Start from `theta` of `tracker_ideal_rotation`. With backtracking and `r = |cos theta| / gcr < 1`: `theta' = theta - sign(theta) acos(r)`. Then `theta_out = clamp(theta', -max, +max)`.

**Steps the code does.** Check the angles, then `max_angle` in `(0, 90]` and `gcr` in `(0, 1]`. If `z >= 90`, give `NoValue`. Compute `theta`. If `backtrack` is true and `r < 1`, move `theta` toward zero by `acos(r)` (for `theta = 0` the code subtracts). Clamp. Check that the result is finite.

**Valid range and errors.** `z < 90`. Other values give `InvalidInput` or `NoValue`.

**Source.** The backtracking law of Marion and Dobos (2013), `marion2013`. The work was not read here, so the locator is missing. The code uses the axis tilt in the ideal angle but not the slope-aware backtracking of Anderson and Mikofski (2020), `anderson2020`; that work is see-also only.

## tracker_surface

**What it calculates.** The tilt and azimuth of the panel normal of a tracker, in degrees: tilt in `[0, 180]`, azimuth in `[0, 360)` eastward from north.

**Equation.** With `b` axis tilt, `g` axis azimuth and `t` rotation: `east = cos g sin t - sin b sin g cos t`, `north = -sin b cos g cos t - sin g sin t`, `up = cos b cos t`. Tilt `= atan2(sqrt(east^2 + north^2), up)`. Azimuth `= atan2(east, north)`, moved into `[0, 360)`.

**Steps the code does.** Check `t` in `[-180, 180]`, `b` in `[0, 90)`, `g` in `[-360, 360]`. Evaluate the three components, the two `atan2` values and convert to degrees. Add 360 to a negative azimuth; a result of 360 is set to 0. A flat panel (east and north both zero) gives azimuth 0.

**Valid range and errors.** As above. A non-finite result gives `NoValue`.

**Derivation.** The normal of the panel at rotation zero is the vertical in the plane that is normal to the axis. Rotating that vector about the tracker axis by `t` and writing it in east, north, up axes gives the three components. Tilt is the angle to the vertical; azimuth is the angle of the horizontal part from north.

## profile_angle

**What it calculates.** The sun elevation in the vertical plane that is perpendicular to fixed rows, in degrees, in `[0, 180]`.

**Equation.** `a = atan2(max(cos z, 0), sin z cos(g_s - g_p))`.

**Steps the code does.** Check the three angles. If `z > 90`, give `NoValue`. Compute the across-row part `sin z cos(g_s - g_p)` and the vertical part, then `atan2` and convert to degrees.

**Valid range and errors.** `z` in `[0, 90]`; azimuths in `[-360, 360]`. Above 90 degrees there is no value.

**Source.** This is the projection of the sun vector on the plane normal to the row axis: its horizontal part across the rows is `sin z cos(g_s - g_p)`, its vertical part is `cos z`. The profile angle is the angle of this projected vector above the horizontal. Passias and Källbäck (1984), `passias1984`, treat row shading; the work was not read here and it is see-also only.

## masking_angle

**What it calculates.** The angle from a point on a panel to the top of the adjacent row, in degrees.

**Equation.** With `s = gcr (1 - h)`: `psi = atan2(s sin b, 1 - s cos b)`. Symbols: `b` tilt, `gcr` ground coverage ratio, `h` fractional height on the slant `[0, 1]`.

**Steps the code does.** Check tilt in `[0, 90]`, `gcr` in `(0, 1]` and `h` in `[0, 1]`. Compute `s`, then the `atan2`, then degrees.

**Valid range and errors.** As above; other values give `InvalidInput`.

**Source.** The geometry of rows of equal height on flat ground, in the form of a row-to-row obstruction angle. The code states the equation; the work that it follows is `passias1984` (Passias and Källbäck, 1984), which was not read here. The locator is missing.

## row_shaded_fraction

**What it calculates.** The part of a fixed row shaded by the row in front, in `[0, 1]`.

**Equation.** `f = 1 - sin(a) / (gcr sin(a + b))`, clamped to `[0, 1]`. Symbols: `a` profile angle, `b` tilt, `gcr` ground coverage ratio.

**Steps the code does.** Check `a` in `[0, 180]`, `b` in `[0, 90]`, `gcr` in `(0, 1]`. If `a + b >= 180` or `a + b = 0`, give `NoValue`. Evaluate the equation and clamp.

**Valid range and errors.** As above.

**Source.** The shading of rows of panels of Passias and Källbäck (1984), `passias1984`. The work was not read here; the locator is missing.

## masked_sky_view_factor

**What it calculates.** The isotropic sky view factor of a tilted plane with a masking angle, dimensionless, in `[0, 1]`.

**Equation.** `F = (1 + cos(b + psi)) / 2 = cos^2((b + psi) / 2)`. Symbols: `b` tilt, `psi` masking angle (degrees).

**Steps the code does.** Check `b` and `psi` in `[0, 90]`. Compute `cos((b + psi) / 2)` and square it.

**Valid range and errors.** Both angles in `[0, 90]`. Other values give `InvalidInput`.

**Derivation.** The view factor of a plane with tilt `b` to an open isotropic sky is `(1 + cos b) / 2` (the unit hemisphere cut by the plane, in cosine-weighted area). A mask raises the visible horizon edge by `psi`, which acts as a plane with tilt `b + psi`. The half-angle identity `(1 + cos x) / 2 = cos^2(x / 2)` gives the form that the code evaluates. The step that treats the mask as an added tilt is a model assumption for long rows, stated here and not checked against a publication.
