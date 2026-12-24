package solar

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// Smooth reference parity: replay the rows of tests/data/uncertain_reference.tsv (made by
// tools/oracle/uncertain_reference.py and replayed by the Rust test tests/uncertain.rs) for the
// functions that have a Go Propagate form.
func TestUncertainReferenceRows(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "tests/data/uncertain_reference.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	type prop = func(v, u []float64) (Propagated[float64], error)
	wrap := func(f func(v, u []float64, c [][]float64) (Propagated[float64], error)) prop {
		return func(v, u []float64) (Propagated[float64], error) { return f(v, u, nil) }
	}
	fns := map[string]prop{
		"sandia_module_temperature":   wrap(SandiaModuleTemperaturePropagate[float64]),
		"sandia_cell_temperature":     wrap(SandiaCellTemperaturePropagate[float64]),
		"faiman_temperature":          wrap(FaimanTemperaturePropagate[float64]),
		"pvsyst_temperature":          wrap(PvsystTemperaturePropagate[float64]),
		"ross_temperature":            wrap(RossTemperaturePropagate[float64]),
		"noct_simple_temperature":     wrap(NoctSimpleTemperaturePropagate[float64]),
		"generic_linear_temperature":  wrap(GenericLinearTemperaturePropagate[float64]),
		"absolute_air_mass":           wrap(AbsoluteAirMassPropagate[float64]),
		"extraterrestrial_irradiance": wrap(ExtraterrestrialIrradiancePropagate[float64]),
		"masked_sky_view_factor":      wrap(MaskedSkyViewFactorPropagate[float64]),
		"isotropic_sky_diffuse":       wrap(IsotropicSkyDiffusePropagate[float64]),
		"ground_diffuse":              wrap(GroundDiffusePropagate[float64]),
	}
	seen := map[string]int{}
	cell := func(s string) float64 {
		x, err := strconv.ParseFloat(s, 64)
		if err != nil {
			return math.NaN()
		}
		return x
	}
	close := func(a, b, tol float64) bool {
		return a == b || math.Abs(a-b) <= tol*math.Max(math.Abs(b), 1e-300)
	}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n")[1:] {
		f := strings.Split(line, "\t")
		fn, ok := fns[f[0]]
		if !ok {
			continue
		}
		var v, u, d []float64
		for i := 0; i < 7; i++ {
			if x := cell(f[2+i]); !math.IsNaN(x) {
				v = append(v, x)
				u = append(u, cell(f[9+i]))
				d = append(d, cell(f[16+i]))
			}
		}
		sd := cell(f[23])
		r, err := fn(v, u)
		if err != nil {
			t.Fatalf("%s row %s: %v", f[0], f[1], err)
		}
		if len(r.Gradient) != len(d) {
			t.Fatalf("%s: gradient length %d, want %d", f[0], len(r.Gradient), len(d))
		}
		floor := 0.0
		for _, x := range d {
			floor = math.Max(floor, math.Abs(x))
		}
		floor *= 1e-12
		for i, g := range r.Gradient {
			if !close(g, d[i], 1e-9) && math.Abs(g-d[i]) > floor {
				t.Errorf("%s row %s d%d: %v vs %v", f[0], f[1], i, g, d[i])
			}
		}
		if !close(r.StdDev, sd, 1e-9) {
			t.Errorf("%s row %s std_dev: %v vs %v", f[0], f[1], r.StdDev, sd)
		}
		seen[f[0]]++
	}
	for name := range fns {
		if seen[name] == 0 {
			t.Errorf("no reference row for %s", name)
		}
	}
}
