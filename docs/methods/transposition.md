# Methods: transposition to a tilted plane

Angles are in degrees at the interface. Irradiances are in W/m^2 (any one unit, used in all inputs). Symbols: `b` surface tilt, `z` solar zenith, `cos(aoi)` from `cos_angle_of_incidence`, `DNI`, `DHI`, `GHI` the beam, diffuse and global horizontal irradiances, `E0` the extraterrestrial normal irradiance.

## isotropic_sky_diffuse

**What it calculates.** The sky diffuse irradiance on a tilted plane when the sky is isotropic.

**Equation.** `Ed = DHI (1 + cos b) / 2`. The code evaluates `DHI cos^2(b / 2)`.

**Steps the code does.** Check `b` in `[0, 180]` and `DHI >= 0`. Compute `cos(b / 2)`, square, multiply.

**Valid range and errors.** As in the checks; other values give `InvalidInput`.

**Derivation.** The plane sees a fraction `(1 + cos b) / 2` of an isotropic sky (the view factor of a tilted plane to the sky dome). The half-angle identity gives the form `cos^2(b / 2)`.

## ground_diffuse

**What it calculates.** The irradiance that the ground reflects onto a tilted plane.

**Equation.** `Eg = GHI rho (1 - cos b) / 2`. The code evaluates `GHI rho sin^2(b / 2)`. `rho` is the albedo.

**Steps the code does.** Check `b` in `[0, 180]`, `GHI >= 0`, `rho` in `[0, 1]`. Compute `sin(b / 2)`, square, multiply.

**Valid range and errors.** As in the checks.

**Derivation.** The plane sees the ground with the view factor `(1 - cos b) / 2`. The ground is a diffuse reflector with albedo `rho` under the irradiance `GHI`. The product is the equation; the half-angle identity gives the code form.

## beam_component

**What it calculates.** The beam irradiance on a tilted plane.

**Equation.** `Eb = DNI max(cos(aoi), 0)`.

**Steps the code does.** Compute `cos(aoi)` (this checks the four angles), check `DNI >= 0`, multiply by the clipped cosine.

**Valid range and errors.** As in the checks.

**Derivation.** The beam irradiance on a plane is the normal irradiance times the cosine of the angle between the beam and the plane normal (Lambert's cosine law); a negative cosine means the sun is behind the plane and the beam is 0.

## hay_davies_sky_diffuse

**What it calculates.** The sky diffuse irradiance on a tilted plane by the Hay and Davies model.

**Equation.** `Ai = DNI / E0`, `Rb = max(cos(aoi), 0) / max(cos z, 0.01745)`, `Ed = DHI (Ai Rb + (1 - Ai) (1 + cos b) / 2)`.

**Steps the code does.** Compute `cos(aoi)`. Check `DNI >= 0`, `DHI >= 0`, `E0 > 0`. Evaluate `Ai`, `Rb` and `Ed`. The floor 0.01745 on `cos z` is about the cosine of 89 degrees.

**Valid range and errors.** As in the checks.

**Source.** Hay and Davies (1980), `hay1980`. The work was not read here (see `spec/transposition.yaml`); the locator is missing. The anisotropy index `Ai` splits the diffuse light into a circumsolar part (projected like the beam) and an isotropic part.

## reindl_sky_diffuse

**What it calculates.** The sky diffuse irradiance on a tilted plane by the Reindl model.

**Equation.** `Ed = DHI (Ai Rb + (1 - Ai) (1 + cos b) / 2 (1 + f sin^3(b / 2)))`, with `f = sqrt(DNI cos z / GHI)` (0 when `GHI = 0`), `Ai` and `Rb` as in Hay and Davies. The result is floored at 0.

**Steps the code does.** Compute `cos(aoi)`. Check `DNI`, `GHI`, `DHI >= 0`, `E0 > 0`. Compute `Ai`, `Rb`, `f`, the isotropic factor, then the sum. Each division is checked for a finite result.

**Valid range and errors.** As in the checks.

**Source.** The Reindl model; no work for it is registered here and none was read. The gap stays open.

## klucher_sky_diffuse

**What it calculates.** The sky diffuse irradiance on a tilted plane by the Klucher model.

**Equation.** `F = 1 - (DHI / GHI)^2` (with `DHI / GHI = 1` when `GHI = 0`), `Ed = DHI (1 + cos b) / 2 (1 + F sin^3(b / 2)) (1 + F cos^2(aoi) sin^3 z)`, floored at 0.

**Steps the code does.** Compute `cos(aoi)`. Check `GHI` and `DHI >= 0`. Compute `F`, the isotropic factor with `sin^3(b / 2)`, the factor with `cos^2(aoi) sin^3 z`, multiply and floor.

**Valid range and errors.** As in the checks. The code does not clamp `F`: a `DHI` above `GHI` makes `F` negative.

**Source.** The Klucher model; no work for it is registered here and none was read. The gap stays open.

## king_sky_diffuse

**What it calculates.** The sky diffuse irradiance on a tilted plane by the King model.

**Equation.** `Ed = DHI (1 + cos b) / 2 + GHI (0.012 z - 0.04) sin^2(b / 2)`, floored at 0 (`z` in degrees).

**Steps the code does.** Check `b` and `z` in `[0, 180]`, `GHI` and `DHI >= 0`. Evaluate in `f64` and round once to the caller type.

**Valid range and errors.** As in the checks.

**Source.** The King model of the Sandia work; no work for it is registered here and none was read. The constants 0.012 and 0.04 are fitted values.

## perez_components

**What it calculates.** The three sky diffuse parts on a tilted plane by the Perez model: isotropic, circumsolar and horizon.

**Equation.** With `kz = 1.041 z^3` (`z` in rad), `eps = ((DHI + DNI) / DHI + kz) / (1 + kz)`. The bin is the number of the 7 limits `[1.065, 1.230, 1.500, 1.950, 2.800, 4.500, 6.200]` that `eps` reaches or passes (0 to 7). The row `c` (6 numbers) of an 8-row table gives `Delta = DHI m / E0` (`m` absolute air mass), `F1 = max(0, c0 + c1 Delta + z c2)`, `F2 = c3 + c4 Delta + z c5`. With `a = max(cos(aoi), 0)` and `d = max(cos z, cos 85 deg)`: isotropic `DHI (1 - F1) cos^2(b / 2)`, circumsolar `DHI F1 a / d`, horizon `DHI F2 sin b`.

**Steps the code does.** Compute `cos(aoi)`. Check `DNI >= 0`, `DHI >= 0`, `E0 > 0`, `m >= 0`. If `DHI = 0`, return three zeros. Evaluate the equations above and check each part for a finite value.

**Valid range and errors.** As in the checks. The horizon part can be negative; the circumsolar part uses `cos 85 deg` as the smallest denominator.

**Source.** The Perez model (see `spec/perez_sky_diffuse.yaml`); no work for it is registered here and none was read. The 48 table values are fitted and cannot be derived.

## perez_sky_diffuse

**What it calculates.** The total Perez sky diffuse irradiance on a tilted plane.

**Equation.** `Ed = max(0, isotropic + circumsolar + horizon)`, the three parts of `perez_components`.

**Steps the code does.** Call `perez_components` with the same arguments, add the three parts, check that the sum is finite, floor at 0.

**Valid range and errors.** As `perez_components`.

**Source.** As `perez_components`; no work is registered here and none was read.
