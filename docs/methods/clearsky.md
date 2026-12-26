# Methods: clear sky

## haurwitz_ghi

**What it calculates.** The global horizontal irradiance of a clear sky, in W/m2, from the zenith angle alone.

**Equation.** `GHI = 1098 * cos(z) * exp(-0.059 / cos(z))` for `z < 90`, and `0` for `z >= 90`. `z` is the zenith in degrees.

**Steps the code does.** Convert the input to `f64` (owner decision D45). Check `z` in `[0, 180]`. Return 0 at `z >= 90`. Otherwise compute `cos(z)` from the angle in radians and evaluate the equation. Round once to the type of the caller and check that the result is finite.

**Valid range and errors.** `zenith` in `[0, 180]`; other values give `InvalidInput`.

**Source.** A published correlation (`haurwitz1945`). The function is not complete: nobody has read the paper for this library, and the locator is missing.

## ineichen_perez

**What it calculates.** Clear-sky GHI, DNI and DHI, in W/m2, from the zenith, the air mass, the Linke turbidity, the altitude and the extraterrestrial normal irradiance `I0`.

**Equations.** With `h` = altitude in m, `TL` = Linke turbidity, `AM` = air mass, `cz = cos(z)`:
`fh1 = exp(-h/8000)`, `fh2 = exp(-h/1250)`, `cg1 = 5.09e-5 h + 0.868`, `cg2 = 3.92e-5 h + 0.0387`;
`GHI = cg1 * I0 * cz * exp(-cg2 * AM * (fh1 + fh2 * (TL - 1)))`;
`b = 0.664 + 0.163 / fh1`, `DNI1 = b * I0 * exp(-0.09 * AM * (TL - 1))`;
`q = (0.1 - 0.2 * exp(-TL)) / (0.1 + 0.882 / fh1)`, `DNI2 = GHI * (1 - q) / cz`.

**Steps the code does.** Check `z` in `[0, 180]`, `AM > 0`, `TL >= 1`, `h` in `[-1000, 10000]`, `I0 > 0`. If `z >= 90` return GHI, DNI and DHI equal to 0. Compute the equations above. If `DNI2 <= DNI1`, then `DNI = DNI2` and `DHI = GHI * q`. Otherwise `DNI = DNI1` and `DHI = GHI - DNI1 * cz`. Check that each result is finite.

**Valid range and errors.** As in the first step; other values give `InvalidInput`.

**Source.** A published correlation (`ineichen2002`). Not complete: the paper was not read and the locator is missing.
