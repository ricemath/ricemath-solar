# Single-diode PV model (Rust)

Module `ricemath_solar::single_diode`. Units: A, V, ohm, W/m², degrees C. Types: `f32` and `f64` (generic over `Float`). No allocation; the solvers use scalars only.

## Signatures

```text
pub fn desoto_parameters<T: Float>(s: T, t_cell: T, alpha_sc: T, a_ref: T, il_ref: T, i0_ref: T, rsh_ref: T, rs: T, eg_ref: T, deg_dt: T) -> Result<DesotoParameters<T>, Error>
pub fn current_at_voltage<T: Float>(v: T, il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error>
pub fn voltage_at_current<T: Float>(i: T, il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error>
pub fn open_circuit_voltage<T: Float>(il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error>
pub fn short_circuit_current<T: Float>(il: T, i0: T, a: T, rs: T, rsh: T) -> Result<T, Error>
pub fn max_power_point<T: Float>(il: T, i0: T, a: T, rs: T, rsh: T) -> Result<MaxPowerPoint<T>, Error>
```

`DesotoParameters { il, i0, a, rs, rsh }` and `MaxPowerPoint { v_mp, i_mp, p_mp, i_sc, v_oc, fill_factor }` are plain structs. `rsh` may be infinite (and is, at `s = 0`).

## Method

The diode voltage `w = V + I Rs` is the variable. `I(w) = IL - I0 expm1(w/a) - w/Rsh` and `V(w) = w - I(w) Rs` are explicit; `I` falls and `V` rises with `w`. Each solver brackets the root and takes a Newton step, with bisection when the step leaves the bracket or the bracket does not halve in two steps. At most 500 steps, so every call ends. `voltage_at_current` solves `I0 expm1(w/a) + w/Rsh = IL - i`, which keeps full precision at `i = IL`.

## Measured accuracy

Reference: mpmath at 60 digits (`tools/oracle/gen_single_diode.py`, `tests/data/single_diode.tsv` and `_f32.tsv`). Stated tolerance: `256 eps max(|o|, 1)`. Worst measured error over all rows: about 42 eps scale (f64 and f32 each in their own eps). The route P tests check the circuit equation (residual below 1e-9 A), a 1000-point power scan, and `Voc = a ln(1 + IL/I0)` at `Rs = 0` with infinite `Rsh`.

## Left out, with the reason

- `_u` and `_propagate` forms: the roots are implicit; a first-order rule needs the implicit-function derivatives for each output, and the uncertain-forms tables of the crate (`src/uncertain/`) and the C, wasm and language bindings are other tasks. Not added here.
- `current_at_voltage` takes `v >= 0` and `voltage_at_current` takes `0 <= i <= il`: the reverse-bias branch is not part of the task.
- Citation: the Sandia page was not read; its equations came with the task text (`read: via`, locator `missing`).
- Language status: the C library (`capi/`, `double` and `f32`), Python, C#, Java, Perl, MATLAB and Octave, R, Fortran, COBOL, the Excel XLL, Go, Ada, WebAssembly and JavaScript (`wasm/`) and the Excel add-in (`excel/`) have the six functions now. Go and Ada are native ports; the Excel add-in and JavaScript call the WebAssembly module. Each of those pages names every function. No function is missing in any of those languages. The uncertain forms (`_u`, `_propagate`) are still not in any language.
