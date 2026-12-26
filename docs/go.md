# Go library

The Go package `solar` in `go/` is a pure Go port of every public function of the Rust crate
`ricemath-solar`. It uses the standard library only.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Package base, `Float` type set, errors, types | done |
| 2 | Cell temperature models | done |
| 3 | Clear sky and decomposition | done |
| 4 | Geometry and incidence angle | done |
| 5 | Incidence angle modifiers | done |
| 6 | Solar position (geocentric and topocentric) | done |
| 7 | Position, time and transposition | done |
| 8 | This document, the checked example, the README line | done |
| 9 | cgo package | done |

## Use

Module path: `ricemath.com/solar`. Package name: `solar`. It needs Go 1.24 or
newer and the standard library only. Run this command in your project:

```sh
go get ricemath.com/solar@latest
```

Read the [Go module README](https://github.com/ricemath/ricemath-solar/blob/HEAD/go/README.md)
for complete programs and the function reference.

## API

The generic functions take `float32` or `float64` through the type set `Float`
(`~float32 | ~float64`). Six functions take `float64` only, as in Rust: `JulianDay`,
`UnixToJulianDay`, `SpaGeocentric`, `SpaTopocentric`, `Position` (Rust `solar_position`) and
`SunRiseTransitSet`. The other `position` functions (`HourAngle`, `AnalyticSunPosition`,
`SunsetHourAngle`, `DailyExtraterrestrialHorizontal`) are generic. Units are the units of the Rust
functions: angles in degrees, irradiance in W/m², temperature in degrees Celsius, wind speed in m/s,
pressure in Pa, Julian days in days. Every function
returns the result and an `error`.

Types: `Site`, `Geocentric`, `Topocentric`, `Components[T]` (the Rust structs of the same names) and
`SunTimes`. Errors: `ErrInvalidInput`, `ErrNoValue`, `InvalidInputError`, `NoValueError`.

| Rust function | Go function |
| --- | --- |
| `sandia_module_temperature` | `SandiaModuleTemperature` |
| `sandia_cell_temperature` | `SandiaCellTemperature` |
| `faiman_temperature` | `FaimanTemperature` |
| `pvsyst_temperature` | `PvsystTemperature` |
| `ross_temperature` | `RossTemperature` |
| `noct_simple_temperature` | `NoctSimpleTemperature` |
| `generic_linear_temperature` | `GenericLinearTemperature` |
| `haurwitz_ghi` | `HaurwitzGhi` |
| `ineichen_perez` | `IneichenPerez` |
| `clearness_index` | `ClearnessIndex` |
| `erbs_diffuse_fraction` | `ErbsDiffuseFraction` |
| `erbs` | `Erbs` |
| `boland_diffuse_fraction` | `BolandDiffuseFraction` |
| `boland` | `Boland` |
| `orgill_hollands_diffuse_fraction` | `OrgillHollandsDiffuseFraction` |
| `orgill_hollands` | `OrgillHollands` |
| `closure_dni` | `ClosureDni` |
| `closure_ghi` | `ClosureGhi` |
| `closure_dhi` | `ClosureDhi` |
| `clearsky_index` | `ClearskyIndex` |
| `cos_angle_of_incidence` | `CosAngleOfIncidence` |
| `relative_air_mass` | `RelativeAirMass` |
| `absolute_air_mass` | `AbsoluteAirMass` |
| `extraterrestrial_irradiance` | `ExtraterrestrialIrradiance` |
| `tracker_ideal_rotation` | `TrackerIdealRotation` |
| `tracker_rotation` | `TrackerRotation` |
| `tracker_surface` | `TrackerSurface` |
| `profile_angle` | `ProfileAngle` |
| `masking_angle` | `MaskingAngle` |
| `row_shaded_fraction` | `RowShadedFraction` |
| `masked_sky_view_factor` | `MaskedSkyViewFactor` |
| `ashrae_iam` | `AshraeIam` |
| `martin_ruiz_iam` | `MartinRuizIam` |
| `physical_iam` | `PhysicalIam` |
| `schlick_iam` | `SchlickIam` |
| `sapm_iam` | `SapmIam` |
| `table_iam` | `TableIam` |
| `solar_position` | `Position` |
| `sun_rise_transit_set` | `SunRiseTransitSet` |
| `hour_angle` | `HourAngle` |
| `analytic_sun_position` | `AnalyticSunPosition` |
| `sunset_hour_angle` | `SunsetHourAngle` |
| `daily_extraterrestrial_horizontal` | `DailyExtraterrestrialHorizontal` |
| `spa_geocentric` | `SpaGeocentric` |
| `spa_topocentric` | `SpaTopocentric` |
| `julian_day` | `JulianDay` |
| `unix_to_julian_day` | `UnixToJulianDay` |
| `isotropic_sky_diffuse` | `IsotropicSkyDiffuse` |
| `ground_diffuse` | `GroundDiffuse` |
| `beam_component` | `BeamComponent` |
| `hay_davies_sky_diffuse` | `HayDaviesSkyDiffuse` |
| `reindl_sky_diffuse` | `ReindlSkyDiffuse` |
| `klucher_sky_diffuse` | `KlucherSkyDiffuse` |
| `king_sky_diffuse` | `KingSkyDiffuse` |
| `perez_sky_diffuse` | `PerezSkyDiffuse` |
| `perez_components` | `PerezComponents` (returns a `PerezComponentsResult` struct) |
| `desoto_parameters` | `DesotoParameters` (returns a `DesotoParametersResult` struct with `Il`, `I0`, `A`, `Rs`, `Rsh`) |
| `current_at_voltage` | `CurrentAtVoltage` |
| `voltage_at_current` | `VoltageAtCurrent` |
| `open_circuit_voltage` | `OpenCircuitVoltage` |
| `short_circuit_current` | `ShortCircuitCurrent` |
| `max_power_point` | `MaxPowerPoint` (returns a `MaxPowerPointResult` struct with `VMp`, `IMp`, `PMp`, `ISc`, `VOc`, `FillFactor`) |
| `airmass_kasten1966` | `AirmassKasten1966` |
| `disc_kn` | `DiscKn` |
| `disc` | `Disc` |

### Single-diode module functions

The six single-diode functions take the circuit values in A, V and ohm: `DesotoParameters(s, tCell, alphaSc, aRef, ilRef, i0Ref, rshRef, rs, egRef, degDt)` gives the five values of the module at one irradiance (W/m²) and cell temperature (°C). `CurrentAtVoltage(v, il, i0, a, rs, rsh)` and `VoltageAtCurrent(i, il, i0, a, rs, rsh)` give one point of the curve. `OpenCircuitVoltage`, `ShortCircuitCurrent` and `MaxPowerPoint` take `(il, i0, a, rs, rsh)`. `rsh` may be `math.Inf(1)`. An invalid input gives `ErrInvalidInput` with the name of the input; a result that is not finite gives `ErrNoValue`. The tests `TestSingleDiodeReplayF64` and `TestSingleDiodeReplayF32` replay `tests/data/single_diode.tsv` and `single_diode_f32.tsv` with the tolerance of the Rust test.

```go
p, err := solar.DesotoParameters(1000.0, 25, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677)
// err is nil; p.Il is 6 and p.Rsh is 300.
m, err := solar.MaxPowerPoint(p.Il, p.I0, p.A, p.Rs, p.Rsh)
// err is nil; m.PMp is about 209.5 W and m.FillFactor is about 0.783.
```

The same circuit gives these values; `TestSingleDiodeExample` checks the call.

### DISC direct normal irradiance

`AirmassKasten1966(zenith)` gives the relative air mass for a zenith angle in degrees (at least 0 and below 90). `DiscKn(kt, airmass)` gives the direct beam transmittance Kn (no unit, at least 0) for a clearness index from 0 to 1 and an absolute air mass above 0 (above 12 is set to 12). `Disc(ghi, zenith, i0Normal, airmassAbsolute)` gives the direct normal irradiance in W/m² from the global horizontal irradiance in W/m² (at least 0), the zenith in degrees, the irradiance outside the air on a surface facing the Sun in W/m² (above 0) and the absolute air mass; it is 0 when `ghi` is 0. An input outside its limits gives `ErrInvalidInput` with the name of the input; a result that is not finite gives `ErrNoValue`. The tests `TestDiscReplayF64` and `TestDiscReplayF32` replay `tests/data/disc.tsv` and `disc_f32.tsv` with the tolerance of the Rust test, and `TestDiscInvalidInput` checks bad inputs. `TestDiscExample` checks the call below.

```go
dni, err := solar.Disc(600.0, 40, 1361, 1.3)
// err is nil; dni is about 333.365 W/m².
```

## Errors

The Rust error has 2 variants. Each has a sentinel and a type in Go:

| Rust variant | Sentinel | Type |
| --- | --- | --- |
| `InvalidInput { name, reason }` | `ErrInvalidInput` | `*InvalidInputError` (`Name`, `Reason`) |
| `NoValue { reason }` | `ErrNoValue` | `*NoValueError` (`Reason`) |

Test the kind with `errors.Is` and read the fields with `errors.As`. The texts are the texts of the Rust
`Display`: `invalid input <name>: <reason>` and `no value: <reason>`.

## Results and bits

The Go functions take the steps of the Rust code. But the transcendental functions of Go's `math` are not
the libm algorithms, and Go computes the `float32` ones in `float64`. So a Go result can differ from the
Rust result in the last bits. The Go results are within the tolerance of each fixture row, the same bounds
as the Rust tests; they are not bit-identical to the Rust results. A product that feeds a sum is written
`T(x*y) + z`, so that no architecture fuses it into an FMA (fused multiply-add).

## Tests

The Go tests replay the fixture files of `tests/fixtures`. The Go steps of `tools/gate.sh` run, in `go/`:

```sh
gofumpt -l .
goimports -l .
go vet ./...
staticcheck ./...
golangci-lint run ./...   # uses go/.golangci.yml
go test -race -count=1 ./...
```

and the cross builds `CGO_ENABLED=0 GOOS=<os> GOARCH=<arch> go build ./...` for linux/arm64, darwin/arm64,
windows/amd64, js/wasm and big-endian linux/s390x. `go/docs_test.go` keeps the example below equal to
`go/example_test.go`.

## Example

Module temperature of a cell (`ExampleSandiaModuleTemperature`):

```go
t, err := solar.SandiaModuleTemperature(0.0, -20.0, 0.0, -3.47, -0.0594)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("module temperature: %.10g\n", t)
```

Errors (`Example_errors`):

```go
_, err := solar.JulianDay(2000, 1, math.NaN())
var bad *solar.InvalidInputError
fmt.Println(errors.Is(err, solar.ErrInvalidInput), errors.Is(err, solar.ErrNoValue))
if errors.As(err, &bad) {
	fmt.Printf("name %s: %s\n", bad.Name, bad.Reason)
}
```

Output of the two examples:

<!-- expected output of go/example_test.go -->
```text
module temperature: -20
true false
name day: must be finite and in its stated half-open interval
```

## cgo package

The optional package `solarcgo` has import path
`ricemath.com/solar/cgo`. It returns the Rust results through the C
library. Build the static library before building or testing the Go package:

```sh
cargo build --release -p ricemath-solar-capi
cd go
go test -tags ricemath_capi -race ./cgo/
go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./cgo/
```

It needs cgo and a C compiler. Its linker flags link the static library in `target/release`
with `dl`, `pthread`, and `m`, following the C library's Linux link command. It wraps the
25 numerical C functions, including their 20 float32 variants. Names match `solar`; the
float32 variants have an `F32` suffix. It accepts and returns the types of `solar`, including
`Site`, `Geocentric`, `Topocentric`, and `Components[float64]` or `Components[float32]`.
The callable exports are function values bound at package initialization with the same signatures as
`solar`; keep these bindings unchanged. Errors support the same `errors.Is` and `errors.As` checks. Each call owns its C error record;
struct fields and error strings are copied into Go values. C boundary failures report the
status name and code. The package comment lists the models available only in pure Go.

One run of the four benchmarks above on an Intel Xeon E5-2699 v4 @ 2.20GHz:

| Benchmark | ns/op |
| --- | ---: |
| `BenchmarkSolarPositionGo` | 31528 |
| `BenchmarkSolarPositionCgo` | 60062 |
| `BenchmarkSandiaModuleTemperatureGo` | 1992 |
| `BenchmarkSandiaModuleTemperatureCgo` | 5529 |

These single-iteration measurements include first-call overhead and vary between runs;
they are not steady-state estimates. Each benchmark takes the first successful fixture row.
Choose the pure Go package by default for its complete API, simple builds, and cross compilation.
Choose `solarcgo` when the exact Rust results are required for the functions exposed by the C
library. With `CGO_ENABLED=0`, this subpackage builds its documentation alone and exports no
wrappers; the pure Go package remains available.

### Statistics in a bulk call

Go has no optional parameters, so `solarcgo.BulkCallStats(name, inputs, out, status, opt)` is a second
function; `solarcgo.BulkCall` does not change. `opt` is a `*BulkStatsOptions` (`Summary`, `Limits`,
`Histogram`, `Groups`, `GroupIDs`, `FirstRow`); a nil value or one that asks for nothing gives the result of
`BulkCall`. The result has the named fields `Summary`, `Limits`, `Histogram` and `Groups`, calculated by the
C library in the same pass. `solarcgo.MergeBulkStats(dst, src)` joins the statistics of two parts. The
statistics describe the results of the formula only.

## Uncertain numbers (smooth functions)

`Measured[T]{Value, StdDev}` is an input with a standard deviation. Each `...U` function takes one
`Measured` for each plain input, in the same order, and returns `Uncertain[T]` (value with the bits of
the plain call, `StdDev`, `Warning`). Each `...Propagate` function takes `values`, `stdDevs` and an
optional correlation matrix (`nil` is the identity) and returns `Propagated[T]` with the full gradient.
A `near_limit` warning comes with a full result and a nil error; read it with `String`. Errors are typed:
`*InvalidStdDevError`, `*InvalidCorrelationError`, `*UnavailableError`, `*ShapeError` (read with
`errors.As`); plain errors pass through. Covered: the seven cell temperature functions,
`AbsoluteAirMass`, `ExtraterrestrialIrradiance`, `MaskedSkyViewFactor`, `IsotropicSkyDiffuse`, `GroundDiffuse`.

Seam-bearing functions (a floor, cap, clamp or branch) have the same two forms and follow the seam rule: near a
seam (within two standard deviations of the deciding quantity) a corner (step at most 1 % of the larger side
standard deviation) returns the plain value with `near_limit` and the widened winning-side gradient, and a jump
makes the output unavailable (NaN and `*UnavailableError`; an error when no output remains). Covered:
`HaurwitzGhi`, `IneichenPerez`, `ClearnessIndex`, the Erbs, Orgill-Hollands and Boland functions, the four incidence
angle modifiers, `CosAngleOfIncidence`, `BeamComponent`, the Hay-Davies, Reindl, Klucher and King models, the three
closure functions, `ClearskyIndex`, `RelativeAirMass`, `ProfileAngle`, `RowShadedFraction`, `HourAngle`,
`SunsetHourAngle`, `DailyExtraterrestrialHorizontal` and `TrackerRotation` (`TrackerRotationU` takes `backtrack` last).

### Geometry and angle functions

`BolandDiffuseFraction`, `MaskingAngle`, `UnixToJulianDay`, `TrackerIdealRotation`, `AnalyticSunPosition` and
`TrackerSurface` have a `U` and a `Propagate` form too. The last two return two angles; each angle is available or
has its own reason (`AnglesU`, `TrackerSurfaceOut`). A wrap of an angle is a jump seam: near it the angle is unavailable.

```go
// Plain call.
z, a, err := solar.AnalyticSunPosition(40.0, 10.0, 30.0)

// Uncertain call: the zenith has the bits of the plain zenith.
r, err := solar.AnalyticSunPositionU(
	solar.Measured[float64]{Value: 40, StdDev: 0.1},
	solar.Measured[float64]{Value: 10, StdDev: 0.1},
	solar.Measured[float64]{Value: 30, StdDev: 0.5},
)
fmt.Println(z, a, r.Zenith.Value, r.Zenith.StdDev)
```

### Plain and uncertain calls side by side

The plain call and the uncertain call take the same inputs in the same order. The uncertain call wraps each input
in `Measured` and returns the same value with a standard deviation:

```go
// Plain call.
t, err := solar.RossTemperature(800.0, 25.0, 45.0)

// Uncertain call: the value has the bits of the plain call.
u, err := solar.RossTemperatureU(
	solar.Measured[float64]{Value: 800, StdDev: 20},
	solar.Measured[float64]{Value: 25, StdDev: 1},
	solar.Measured[float64]{Value: 45, StdDev: 0},
)
fmt.Println(t, u.Value, u.StdDev)
```

Plain calls do not change: their signatures, results, errors and speed stay as in the sections above, and the
uncertain forms are optional additions that you can ignore.
