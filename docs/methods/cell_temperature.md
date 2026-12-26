# Methods: cell temperature

All functions here take the plane-of-array irradiance `E` (W/m2), the air temperature `Ta` (deg C) and, for most of them, the wind speed `WS` (m/s). Each one checks its inputs in argument order and returns `Error::InvalidInput` for a value outside the range given below. A result that is not finite gives `Error::NoValue`.

## sandia_module_temperature

**What it calculates.** The back-surface temperature of a module, in deg C, with the exponential wind model of the Sandia array performance model.

**Equation.** `T_m = E * exp(a + b * WS) + Ta`. `a` is dimensionless, `b` is in s/m. Both are fitted for a module type and mounting; the code does not derive them.

**Steps the code does.** Check `E >= 0`, `Ta` finite, `WS >= 0`, `a` and `b` finite. Compute `E * exp(a + b * WS) + Ta` in the type of the caller. Check that the result is finite.

**Valid range and errors.** `poa_global >= 0`, `temp_air` finite, `wind_speed >= 0`, `a` and `b` finite. Large `a + b * WS` can overflow the exponential: the result is then `NoValue`.

**Source.** An empirical model with fitted coefficients, so it cannot be derived here. The work that published it is registered as `king2004`; nobody has read it for this library, so the function stays in the gap list.

## sandia_cell_temperature

**What it calculates.** The cell temperature, in deg C: the module temperature plus the cell-to-module difference.

**Equation.** `T_c = T_m + E / 1000 * dT`, with `T_m` from `sandia_module_temperature` and `dT` in K, the difference between cell and back surface at 1000 W/m2.

**Steps the code does.** Check the inputs as `sandia_module_temperature` does, and check `dT` is finite. Call `sandia_module_temperature`. Add `E / 1000 * dT`. Check that the result is finite.

**Valid range and errors.** Those of `sandia_module_temperature`, and `delta_t` finite.

**Source.** The same published model as `sandia_module_temperature` (`king2004`, not read). The exponential part is a fit, so the function cannot be derived here and stays in the gap list.

## faiman_temperature

**What it calculates.** The module temperature, in deg C, from a steady heat balance with a loss coefficient that rises linearly with the wind speed.

**Equation.** `T_m = Ta + E / (u0 + u1 * WS)`. `u0` is in W/(m2 K), `u1` in W/(m2 K) per m/s.

**Steps the code does.** Check `E >= 0`, `Ta` finite, `WS >= 0`, `u0 > 0`, `u1 >= 0`. Compute the loss coefficient `U = u0 + u1 * WS`, then `Ta + E / U`. Check that the result is finite.

**Valid range and errors.** `poa_global >= 0`, `temp_air` finite, `wind_speed >= 0`, `u0 > 0`, `u1 >= 0`. Other values give `InvalidInput`.

**Derivation.** Start from two assumptions. (1) Steady state: the heat that the module takes in per unit area equals the heat it gives to the air, `Q_in = U (T_m - Ta)`. (2) The heat taken in is the plane-of-array irradiance, `Q_in = E` (the absorbed share and the electrical output are inside `U`), and the loss coefficient is linear in the wind speed, `U = u0 + u1 * WS`. Solve for `T_m`: `T_m = Ta + E / U`. The two coefficients are fitted to measurements and are inputs. Faiman (2008) published this form; `faiman2008` is registered as see-also and was not read.

## pvsyst_temperature

**What it calculates.** The cell temperature, in deg C, from a heat balance in which the absorbed light that is not turned into electricity heats the cell.

**Equation.** `T_c = Ta + E * alpha * (1 - eta) / (Uc + Uv * WS)`. `alpha` is the absorption coefficient, `eta` the module efficiency, `Uc` in W/(m2 K) and `Uv` in W/(m2 K) per m/s.

**Steps the code does.** Check `E >= 0`, `Ta` finite, `WS >= 0`, `Uc > 0`, `Uv >= 0`, `eta` in `[0, 1)`, `alpha` in `[0, 1]`. Compute `U = Uc + Uv * WS`, then `Ta + E * alpha * (1 - eta) / U`. Check that the result is finite.

**Valid range and errors.** As listed in the first step; other values give `InvalidInput`.

**Derivation.** Steady state: heat in = heat out. Heat in per unit area is the absorbed light `alpha * E` minus the electrical output `eta * alpha * E`, that is `alpha * E * (1 - eta)`. Heat out is `U (T_c - Ta)` with `U = Uc + Uv * WS`. Solve for `T_c`. The coefficients are inputs. No publication is cited for this function.

## ross_temperature

**What it calculates.** The cell temperature, in deg C, when the temperature rise above the air is proportional to the irradiance, scaled by the NOCT.

**Equation.** `T_c = Ta + (NOCT - 20) / 800 * E`. `NOCT` is in deg C.

**Steps the code does.** Check `E >= 0`, `Ta` finite and `NOCT - 20 > 0`. Compute the result and check that it is finite.

**Valid range and errors.** `poa_global >= 0`, `temp_air` finite, `noct > 20`. Other values give `InvalidInput`.

**Derivation.** Assume the rise `T_c - Ta` is proportional to `E`: `T_c - Ta = k * E`. The NOCT is the cell temperature at `E = 800 W/m2` and `Ta = 20 deg C`, so `NOCT - 20 = k * 800`, which gives `k = (NOCT - 20) / 800`.

## noct_simple_temperature

**What it calculates.** The cell temperature, in deg C, with the NOCT scaling and a correction for the electrical output.

**Equation.** `T_c = Ta + E / 800 * (NOCT - 20) * (1 - eta / ta)`. `ta` is the transmittance-absorptance product.

**Steps the code does.** Check `E >= 0`, `Ta` finite, `NOCT - 20 > 0`, `eta` in `[0, 1)`, `ta` in `(0, 1]`. Compute the result and check that it is finite.

**Valid range and errors.** As in the first step; other values give `InvalidInput`.

**Derivation.** Steady state with one loss coefficient `U`: `T_c - Ta = (ta - eta) * E / U`. At the NOCT test the module gives no power (`eta = 0`) at `E = 800`, so `NOCT - 20 = ta * 800 / U`, and `U = 800 * ta / (NOCT - 20)`. Put `U` back: `T_c - Ta = E * (ta - eta) * (NOCT - 20) / (800 * ta) = E / 800 * (NOCT - 20) * (1 - eta / ta)`. The assumptions are a constant `ta` and a `U` that does not change with the wind.

## generic_linear_temperature

**What it calculates.** The cell temperature, in deg C, with a loss coefficient that is linear in the wind speed.

**Equation.** `T_c = Ta + E * (alpha - eta) / (u_const + du_wind * WS)`.

**Steps the code does.** Check `E >= 0`, `Ta` finite, `WS >= 0`, `u_const > 0`, `du_wind >= 0`, `eta` in `[0, 1)`, `alpha` in `(0, 1]`. Compute the result and check that it is finite.

**Valid range and errors.** As in the first step; other values give `InvalidInput`.

**Derivation.** Steady state: absorbed light minus electrical output, `(alpha - eta) * E`, equals `U (T_c - Ta)` with `U = u_const + du_wind * WS`. Solve for `T_c`.
