# Methods: SPA geocentric

## spa_geocentric

**What it calculates.** The geocentric sun quantities for a Julian day (UT) and a delta T: heliocentric longitude, latitude and radius vector of the Earth, nutation in longitude and obliquity, true obliquity, apparent longitude, apparent sidereal time at Greenwich, right ascension, declination and equation of time.

**Equation.** `JDE = JD + dT / 86400`; `JC = (JD - 2451545) / 36525`; `JCE = (JDE - 2451545) / 36525`; `JME = JCE / 10`. Heliocentric `L`, `B`, `R` are sums of periodic terms `sum A cos(B' + C' JME)` in six power groups of `JME`, divided by 1e8; the groups are combined by Horner's rule. The sun is opposite: `theta = L + 180`, `beta = -B`. Nutation `dpsi`, `deps` come from a table of terms in the five arguments (mean elongation, anomalies of sun and moon, argument of latitude, ascending node; each a cubic in `JCE`), divided by 36000000. True obliquity `eps = poly(JME / 10) / 3600 + deps` (the polynomial has 11 coefficients, in arc seconds). Aberration `dtau = -20.4898 / (3600 R)`. Apparent longitude `lambda = theta + dpsi + dtau`. Mean sidereal time `nu0 = 280.46061837 + 360.98564736629 (JD - 2451545) + JC^2 (0.000387933 - JC / 38710000)`, wrapped; `nu = nu0 + dpsi cos(eps)`. `alpha = atan2(sin lambda cos eps - tan beta sin eps, cos lambda)`, `delta = asin(sin beta cos eps + cos beta sin eps sin lambda)`. The equation of time is `4 (L0 - 0.0057183 - alpha + dpsi cos eps)` minutes with `L0` the mean longitude of the sun (a polynomial in `JME`), moved into `[-20, 20]` minutes by adding or subtracting 1440 outside it.

**Steps the code does.** Check `jd` in `[990557.5, 3912880.5]` and `delta_t` in `[-8000, 8000]`. Compute the four time scales. Sum the term tables in `src/spa_geocentric/generated/spa_terms.rs`. Apply the equations in the order above. Wrap angles into `[0, 360)` where the algorithm does so. Check each output for finite values.

**Valid range and errors.** The Julian day range is the range of the algorithm (years -2000 to 6000). Other values give `InvalidInput`.

**Source.** The solar position algorithm of Reda and Andreas (2004), `reda2004`. The work was not read here. The term tables in `tools/oracle/spa_terms.py` were written from memory and checked by values against an independent implementation (see `spec/spa_geocentric.yaml`); they are fitted data and cannot be derived. The locator is missing, so the function stays in the gap list.
