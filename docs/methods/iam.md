# Methods: incidence angle modifier (IAM)

Every function takes the angle of incidence `aoi` in degrees, in `[0, 180]`. Every function except `table_iam` gives 0 for `aoi >= 90`. The result is dimensionless; 1 means no loss.

## ashrae_iam

**What it calculates.** The one-parameter ASHRAE-type IAM.

**Equation.** `IAM = max(0, 1 - b0 (1 / cos(t) - 1))`, `t = aoi` in rad. The code writes `1 / cos(t) - 1` as `2 sin^2(t / 2) / cos(t)`.

**Steps the code does.** Check `aoi` in `[0, 180]` and `b0 >= 0`. If `aoi >= 90`, return 0. Evaluate the equation and clamp at 0.

**Valid range and errors.** `b0 >= 0` (finite). Other values give `InvalidInput`.

**Source.** No work for this form is registered. The form is stated here; it is not derived, because `b0` is an empirical constant of the module.

## martin_ruiz_iam

**What it calculates.** The IAM of Martin and Ruiz.

**Equation.** `IAM = (1 - exp(-cos(t) / a_r)) / (1 - exp(-1 / a_r))`. Symbols: `a_r` angular loss coefficient (dimensionless, above 0).

**Steps the code does.** Check `aoi` and `a_r > 0`. If `aoi >= 90`, return 0. Compute the two terms with `expm1` for small `a_r` accuracy and divide.

**Valid range and errors.** `a_r > 0`. Other values give `InvalidInput`.

**Source.** Martin and Ruiz (2001), `martin2001`. The work was not read here; the locator is missing. `a_r` is a fitted value.

## physical_iam

**What it calculates.** The IAM from the reflection and absorption of one glass cover, normalised to normal incidence.

**Equation.** Snell: `sin(tr) = sin(t) / n`. Fresnel for one interface: `rs = sin^2(tr - t) / sin^2(tr + t)`, `rp = tan^2(tr - t) / tan^2(tr + t)`. Absorption: `exp(-K L (1 / cos(tr) - 1))`. Result: `IAM = exp(-K L (1/cos tr - 1)) (1 - (rs + rp) / 2) (n + 1)^2 / (4 n)`. Symbols: `n` refractive index (at least 1), `K` extinction coefficient (1/m), `L` thickness (m), `t` incidence angle, `tr` refraction angle.

**Steps the code does.** Check `aoi`, `n >= 1`, `K >= 0`, `L >= 0`. Return 0 at `aoi >= 90` and 1 at `aoi = 0`. Compute `tr`, `rs`, `rp`, the absorption term with `2 sin^2(tr / 2)` for `1 - cos(tr)`, and the factor `(n + 1)^2 / (4 n)`.

**Valid range and errors.** As in the checks. The model has one interface; it has no second interface and no multiple reflections.

**Derivation.** Start from three textbook equations: Snell's law, the Fresnel equations for unpolarised light at one interface, and the Beer-Lambert law `T = exp(-K x)` for a path `x = L / cos(tr)`. The transmittance at angle `t` is `tau(t) = exp(-K L / cos tr) (1 - (rs + rp) / 2)`. At normal incidence `rs = rp = ((n - 1) / (n + 1))^2` and `tau(0) = exp(-K L) 4 n / (n + 1)^2`. The IAM is `tau(t) / tau(0)`, which gives the equation. No source text was read; the three starting equations are standard optics.

## schlick_iam

**What it calculates.** The IAM from the Schlick approximation of the Fresnel reflectance.

**Equation.** `IAM = 1 - (1 - cos(t))^5`. The code writes `1 - cos(t)` as `2 sin^2(t / 2)`.

**Steps the code does.** Check `aoi`. Return 0 at `aoi >= 90`. Compute `r = 2 sin^2(t / 2)` and `1 - r^5` by `r^2 r^2 r`.

**Valid range and errors.** `aoi` in `[0, 180]`; no other parameter.

**Source.** Schlick (1994), `schlick1994`. The exponent 5 is the fitted part of the approximation. The work was not read here; the locator is missing.

## sapm_iam

**What it calculates.** The IAM of the Sandia array performance model: a polynomial of the angle of incidence.

**Equation.** `IAM = max(0, b0 + b1 a + b2 a^2 + b3 a^3 + b4 a^4 + b5 a^5)`, `a = aoi` in degrees.

**Steps the code does.** Check `aoi` and that the six coefficients are finite. Return 0 at `aoi >= 90`. Evaluate by Horner's rule and clamp at 0.

**Valid range and errors.** Any finite coefficients. The result may be above 1 when the coefficients say so.

**Source.** The Sandia model of King and others (2004), `king2004`. The work was not read here; the locator is missing. The coefficients are fitted values.

## table_iam

**What it calculates.** The IAM by linear interpolation of a table of angles and values.

**Equation.** For `a_i <= aoi < a_(i+1)`: `IAM = v_i + (v_(i+1) - v_i) (aoi - a_i) / (a_(i+1) - a_i)`. Below the first knot the first value is used; at or above the last knot the last value is used.

**Steps the code does.** Check `aoi` in `[0, 180]`. Check at least 2 knots, equal length, each knot in `[0, 90]`, strictly rising knots, values at least 0. The code does not special-case 90 degrees; it uses the last value for `aoi >=` the last knot. Find the interval and interpolate.

**Valid range and errors.** As in the checks; an error names the argument.

**Source.** A definition: linear interpolation of a user table. No publication is needed.
