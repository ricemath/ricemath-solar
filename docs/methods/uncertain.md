# Methods: uncertain-value helpers

These helpers only move values between the `P` types (propagation results) and the `U` types (the public result types). They do no physics. No publication gives them.

## OutputP::into_output

**What it calculates.** The public `Output` of a propagation result.

**Equation.** None.

**Steps the code does.** If the result is `Available(p)`, return `Output::Available(p.into_uncertain())`. If it is `Unavailable { reason }`, return `Output::Unavailable { reason }` with the same reason.

**Valid range and errors.** It cannot fail.

**Source.** A definition of a type conversion.

## ComponentsP::into_components

**What it calculates.** The public `ComponentsU` of a three-part result (GHI, DNI, DHI).

**Equation.** None.

**Steps the code does.** Call `into_output` on each of the `ghi`, `dni` and `dhi` fields and put the three results in a `ComponentsU`.

**Valid range and errors.** It cannot fail.

**Source.** A definition of a type conversion.

## AnglesP::into_angles

**What it calculates.** The public `AnglesU` (zenith and azimuth) of a propagation result.

**Equation.** None.

**Steps the code does.** Call `into_output` on the `zenith` and the `azimuth` fields and put the two results in an `AnglesU`.

**Valid range and errors.** It cannot fail.

**Source.** A definition of a type conversion.

## SiteU::exact

**What it calculates.** A `SiteU` whose six fields have no uncertainty, from a plain `Site`.

**Equation.** None.

**Steps the code does.** Make `Measured::exact(value)` of the latitude, longitude, elevation, pressure, temperature and atmospheric refraction of the site.

**Valid range and errors.** It cannot fail and does not check the site; the position functions check it.

**Source.** A definition of a type conversion.
