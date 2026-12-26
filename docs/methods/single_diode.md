# Methods: single diode

Currents are in A, voltages in V, resistances in ohm, irradiance in W/m^2, temperature in degrees C. Symbols: `IL` photocurrent, `I0` diode saturation current, `a` modified ideality factor `n Ns k T / q` (V), `Rs` series resistance, `Rsh` shunt resistance (may be infinite).

**The circuit equation (all functions but `desoto_parameters`).** `I = IL - I0 (exp((V + I Rs) / a) - 1) - (V + I Rs) / Rsh`. With the diode voltage `w = V + I Rs` the code uses two explicit forms: `I(w) = IL - I0 expm1(w / a) - w / Rsh` and `V(w) = w - I(w) Rs`. `I` falls and `V` rises with `w`. Each solver finds a `w` in a bracket with a Newton step that falls back to bisection; it stops after at most 500 steps. No source work is registered for the circuit equation; it is the standard Shockley single-diode model as the Sandia page states it (`spec/single_diode.yaml`, not read).

## desoto_parameters

**What it calculates.** The five circuit parameters of a module at an irradiance and a cell temperature, from reference values.

**Equation.** With `dT = T - 25`, `Tk = T + 273.15`, `Tref = 298.15`: `IL = (S / 1000) (IL_ref + alpha_sc dT)`; `Eg = Eg_ref (1 + dEg dT)`; `I0 = I0_ref (Tk / Tref)^3 exp((Eg_ref / Tref - Eg / Tk) / k)` with `k` = 8.617333262e-5 eV/K (the exact SI Boltzmann constant over the elementary charge); `a = a_ref Tk / Tref`; `Rsh = Rsh_ref 1000 / S` (infinite at `S = 0`); `Rs = Rs_ref`.

**Steps the code does.** Check the ten inputs (`S >= 0`, `T` above -273.15, finite `alpha_sc` and `dEg`, positive `a_ref`, `I0_ref`, `Eg_ref`, `Rsh_ref`, non-negative `IL_ref` and `Rs`). Evaluate the equations. If `IL < 0`, give `NoValue`. Check `IL`, `I0` and `a` for finite values.

**Valid range and errors.** As in the checks.

**Source.** The De Soto five-parameter model as the Sandia PV Performance Modeling Collaborative page states it. The spec records the equations as given in the request text, `read: via`, with the locator missing; nobody read the page or the original paper. The function stays in the gap list.

## current_at_voltage

**What it calculates.** The current at a given terminal voltage.

**Steps the code does.** Check `V >= 0` and the circuit parameters. Solve `V(w) - V = 0` for `w` in `[0, V + IL Rs]`. Return `I(w)`.

**Valid range and errors.** `V >= 0`; `IL >= 0`, `I0 > 0`, `a > 0`, `Rs >= 0`, `Rsh > 0` (infinite allowed). Other values give `InvalidInput`. A non-finite result gives `NoValue`.

**Source.** The circuit equation above; no work is registered.

## voltage_at_current

**What it calculates.** The terminal voltage at a given current.

**Steps the code does.** Check the circuit parameters and `I` in `[0, IL]`. Find `w_oc`. Solve `I0 expm1(w / a) + w / Rsh = IL - I` for `w` in `[0, w_oc]` (this form has no cancellation at `I = IL`). Return `w - I Rs`.

**Valid range and errors.** As in the checks.

**Source.** The circuit equation above; no work is registered.

## open_circuit_voltage

**What it calculates.** The voltage at zero current.

**Steps the code does.** Check the circuit parameters. Solve `I(w) = 0` for `w` in `[0, a ln(1 + IL / I0)]`. With `I = 0`, `V = w`.

**Valid range and errors.** As in the checks.

**Source.** The circuit equation above; no work is registered.

## short_circuit_current

**What it calculates.** The current at zero voltage.

**Steps the code does.** Check the circuit parameters. Solve `V(w) = 0` for `w` in `[0, IL Rs]`. Return `I(w)`.

**Valid range and errors.** As in the checks.

**Source.** The circuit equation above; no work is registered.

## max_power_point

**What it calculates.** The maximum power point and the curve ends: `v_mp`, `i_mp`, `p_mp`, `i_sc`, `v_oc` and the fill factor `p_mp / (i_sc v_oc)` (0 if the denominator is not above 0).

**Steps the code does.** Check the circuit parameters. Find `w_sc` and `w_oc`. Solve `-dP/dw = -(I'(w) V(w) + I(w) V'(w)) = 0` for `w` between them by the same Newton and bisection solver, with the analytic slope. Evaluate `I`, `V` at that `w`, then the products. Check the five values for finite numbers.

**Valid range and errors.** As in the checks.

**Source.** The circuit equation above; no work is registered. The maximum of `P = I V` on the curve is found by setting its derivative to zero.
