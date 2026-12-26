# Methods: decomposition and closure

Irradiances are in W/m2 and angles in degrees. Each function checks its inputs in argument order and returns `Error::InvalidInput` for a value outside the range given. A result that is not finite gives `Error::NoValue`.

## clearness_index

**What it calculates.** The clearness index `kt`, the ratio of GHI to the extraterrestrial irradiance on a horizontal plane.

**Equation.** `kt = min(GHI / (I0 * max(cos z, 0.065)), 1)`. `I0` is the extraterrestrial normal irradiance, `z` the zenith.

**Steps the code does.** Check the inputs. Compute `cos z` from the angle in radians and raise it to at least 0.065. Divide, cap at 1.

**Valid range and errors.** `ghi >= 0`, `zenith` in `[0, 180]`, `dni_extra > 0`.

**Source.** A definition: the ratio of the measured to the extraterrestrial horizontal irradiance, `I0 * cos z` by the geometry of a horizontal plane. The floor 0.065 and the cap 1 are choices of this library that keep the ratio finite and below 1.

## erbs_diffuse_fraction

**What it calculates.** The diffuse fraction `DF = DHI / GHI` from `kt`.

**Equation.** `DF = 1 - 0.09 kt` for `kt <= 0.22`; `DF = 0.9511 - 0.1604 kt + 4.388 kt^2 - 16.638 kt^3 + 12.336 kt^4` for `0.22 < kt <= 0.8`; `DF = 0.165` above 0.8.

**Steps the code does.** Check `kt` in `[0, 1]`, choose the branch, evaluate the quartic by Horner's rule.

**Valid range and errors.** `kt` in `[0, 1]`.

**Source.** A published correlation (`erbs1982`). Not complete: the paper was not read; the locator is missing.

## erbs

**What it calculates.** GHI, DNI and DHI from GHI by the Erbs correlation.

**Equation.** `kt` from `clearness_index`, `DF` from `erbs_diffuse_fraction`, `DHI = DF * GHI`, `DNI = GHI * (1 - DF) / cos z`.

**Steps the code does.** Compute `kt` and `DF`. If `z >= 87` return `DNI = 0` and `DHI = GHI`. Otherwise compute the two components. Check that each result is finite.

**Valid range and errors.** `ghi >= 0`, `zenith` in `[0, 180]`, `dni_extra > 0`.

**Source.** `erbs1982` (not read), as for `erbs_diffuse_fraction`. The 87 degree cut-off is a rule of this library.

## boland_diffuse_fraction

**What it calculates.** The diffuse fraction by a logistic function of `kt`.

**Equation.** `DF = 1 / (1 + exp(a * (kt - b)))`, with fitted `a`, `b`.

**Steps the code does.** Check `kt` in `[0, 1]` and `a`, `b` finite; evaluate; check the result.

**Valid range and errors.** As above. A large exponent can overflow to `NoValue`.

**Source.** A published model (`boland2008`). Not complete: not read; locator missing; the coefficients are fitted.

## boland

**What it calculates.** GHI, DNI and DHI by the Boland model.

**Equation.** As `erbs`, with `DF` from `boland_diffuse_fraction`.

**Steps the code does.** `kt` from `clearness_index`, `DF` from `boland_diffuse_fraction`, then the component arithmetic and the 87 degree cut-off of `erbs`.

**Valid range and errors.** As `erbs`, and `a`, `b` finite.

**Source.** `boland2008` (not read).

## orgill_hollands_diffuse_fraction

**What it calculates.** The diffuse fraction by the Orgill and Hollands correlation.

**Equation.** `DF = 1 - 0.249 kt` for `kt < 0.35`; `DF = 1.557 - 1.84 kt` for `0.35 <= kt <= 0.75`; `DF = 0.177` above 0.75.

**Steps the code does.** Check `kt`, choose the branch, evaluate.

**Valid range and errors.** `kt` in `[0, 1]`.

**Source.** A published correlation (`orgill1977`). Not complete: not read; locator missing.

## orgill_hollands

**What it calculates.** GHI, DNI and DHI by the Orgill and Hollands model.

**Equation.** As `erbs`, with `DF` from `orgill_hollands_diffuse_fraction`.

**Steps the code does.** `kt`, `DF`, then the component arithmetic and the 87 degree cut-off of `erbs`.

**Valid range and errors.** As `erbs`.

**Source.** `orgill1977` (not read).

## closure_dni

**What it calculates.** DNI from the closure relation, given GHI and DHI.

**Equation.** `DNI = (GHI - DHI) / cos z`.

**Steps the code does.** Check the inputs. If `z >= 90` return `NoValue` ("DNI closure requires zenith below 90 degrees"). Divide and check the result. There is no 87 degree cut-off.

**Valid range and errors.** `ghi`, `dhi >= 0`, `dhi <= ghi`, `zenith` in `[0, 90)`.

**Derivation.** The horizontal irradiance is the diffuse part plus the beam projected on the horizontal plane: `GHI = DHI + DNI * cos z`. Solve for `DNI`.

## closure_ghi

**What it calculates.** GHI from DNI and DHI.

**Equation.** `GHI = DHI + DNI * max(cos z, 0)`.

**Steps the code does.** Check the inputs, take `cos z` and raise it to at least 0, add, check the result.

**Valid range and errors.** `dni`, `dhi >= 0`, `zenith` in `[0, 180]`.

**Derivation.** The same relation as `closure_dni`; the Sun below the horizon (`cos z < 0`) puts no beam on the plane, so the projection is floored at 0.

## closure_dhi

**What it calculates.** DHI from GHI and DNI.

**Equation.** `DHI = GHI - DNI * max(cos z, 0)`.

**Steps the code does.** Check the inputs, compute, and return `NoValue` ("closure gives negative diffuse irradiance") if the result is below 0.

**Valid range and errors.** `ghi`, `dni >= 0`, `zenith` in `[0, 180]`.

**Derivation.** Solve `GHI = DHI + DNI * cos z` for `DHI`; the floor of `cos z` is as in `closure_ghi`.

## clearsky_index

**What it calculates.** The ratio of measured GHI to clear-sky GHI, capped.

**Equation.** `Kc = min(GHI / GHI_clear, max_index)`, and `Kc = 0` when `GHI_clear = 0`.

**Steps the code does.** Check the inputs (`ghi >= 0`, `clearsky_ghi >= 0`, `max_index > 0`, all finite). Return 0 when the clear-sky value is exactly 0. Otherwise divide and cap.

**Valid range and errors.** As in the first step.

**Source.** A definition of a ratio with a cap. The zero rule and the cap are choices of this library.

## airmass_kasten1966

**What it calculates.** The relative air mass `AM` from the zenith.

**Equation.** `AM = 1 / (cos z + 0.15 * (93.885 - z)^(-1.253))`, `z` in degrees.

**Steps the code does.** Return `InvalidInput` for `z >= 90`. Compute in `f64` with `libm`, round once to the type of the caller, check the result.

**Valid range and errors.** `zenith` in `[0, 90)`.

**Source.** The spec cites Maxwell (1987), equations (3-3) and (3-8) to (3-17), with `read: via`; the text that asked for the function gave the equations, and the report itself was not read (see the note in the register).

## disc_kn

**What it calculates.** The DISC direct-beam transmittance index `Kn` from `kt` and the air mass.

**Equation.** `Knc = 0.866 - 0.122 AM + 0.0121 AM^2 - 0.000653 AM^3 + 0.000014 AM^4`; `Kn = max(Knc - (a + b * exp(c * AM)), 0)`, with `AM` capped at 12. `a`, `b` and `c` are cubic or quadratic polynomials of `kt`; one set of polynomials is used for `kt <= 0.60` and another above 0.60 (the tables are in `disc_fit` of `src/decomposition.rs`).

**Steps the code does.** Cap `AM` at 12, evaluate `Knc` by Horner's rule, choose the `kt` branch, evaluate `a`, `b`, `c` and the exponential with `libm`, subtract, floor at 0, round once to the type of the caller.

**Valid range and errors.** `kt` in `[0, 1]`, `airmass > 0`.

**Source.** As `airmass_kasten1966` (Maxwell 1987, via).

## disc

**What it calculates.** DNI by the DISC model, in W/m2.

**Equation.** `kt = min(GHI / (I0n * cos z), 1)`; `DNI = I0n * Kn(kt, AM_abs)`.

**Steps the code does.** Return `InvalidInput` for `z >= 90`. Return 0 when `GHI = 0`. Compute `kt` in `f64`, cap at 1, call the `Kn` function with the absolute air mass, multiply by `I0n`, round once.

**Valid range and errors.** `zenith` in `[0, 90)`, `ghi >= 0`, `i0_normal > 0`, `airmass_absolute > 0`.

**Source.** As `airmass_kasten1966` (Maxwell 1987, via).
