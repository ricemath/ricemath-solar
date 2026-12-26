# Methods: delta T

## delta_t

**What it calculates.** The difference `TT - UT`, in seconds, for a decimal year `y`.

**Equation.** A piecewise polynomial of the year. The code holds the intervals and the coefficients in `src/delta_t.rs`; each interval uses a variable `t` that is a shifted (and for two ranges a scaled) year. The forms are:
parabola `-20 + 32 u^2`, `u = (y - 1820) / 100` for `y < -500` and for `y >= 2150`;
sixth-degree polynomials in `y / 100` for `[-500, 500)` and in `(y - 1000) / 100` for `[500, 1600)`;
a quadratic plus a `t^3 / 7129` term for `[1600, 1700)` (`t = y - 1600`);
a cubic minus a `t^4 / 1174000` term for `[1700, 1800)` (`t = y - 1700`);
a degree-7 polynomial for `[1800, 1860)`, a degree-4 polynomial plus a `t^5 / 233174` term for `[1860, 1900)`, a degree-4 polynomial for `[1900, 1920)`, a cubic for `[1920, 1941)`;
a linear term with a `t^2` and a `t^3` term for `[1941, 1961)` (`t = y - 1950`) and for `[1961, 1986)` (`t = y - 1975`);
a degree-5 polynomial for `[1986, 2005)` and a quadratic for `[2005, 2050)` (`t = y - 2000`);
`parabola(y) - 0.5628 * (2150 - y)` for `[2050, 2150)`.

**Steps the code does.** Check `y` in `[-2000, 6000]`. If `y < 1700` choose the interval among those below 1700; otherwise choose among those from 1700. Every interval is half-open `[lo, hi)`. Evaluate the polynomial by Horner's rule. Check that the result is finite.

**Valid range and errors.** `year` in `[-2000, 6000]`; other values give `InvalidInput`. The source gives -1999 to 3000; the parabola extrapolates beyond it. The lunar-acceleration correction of the Canon is not applied.

**Source.** The expressions by year range of the NASA page "Polynomial Expressions for Delta T" (`nasa-deltat-polynomials`), saved as `docs/sources/nasa-delta-t-polynomials.html`. The page has no equation numbers, so the locator is the section name.
