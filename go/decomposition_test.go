package solar

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func pickC[T Float](f func(a, b, c T) (Components[T], error)) func(string, []T) (T, error) {
	return func(v string, a []T) (T, error) {
		c, err := f(a[0], a[1], a[2])
		return map[string]T{"ghi": c.Ghi, "dni": c.Dni, "dhi": c.Dhi}[v], err
	}
}

func suffix[T Float]() string {
	if is32[T]() {
		return "_f32"
	}
	return ""
}

func replayErbs[T Float](t *testing.T) {
	path := "../tests/fixtures/values" + suffix[T]() + ".tsv"
	for _, c := range []struct {
		name         string
		f            func(string, []T) (T, error)
		rows, errors int
	}{
		{"clearness_index", shape3(ClearnessIndex[T]), 82, 12},
		{"erbs_diffuse_fraction", func(_ string, a []T) (T, error) { return ErbsDiffuseFraction(a[0]) }, 15, 4},
		{"erbs", pickC(Erbs[T]), 92, 12},
	} {
		rows, bad, worst := replay(t, path, c.name, c.f)
		t.Logf("%s %s: rows=%d error rows=%d worst=%g", path, c.name, rows, bad, worst)
		if rows != c.rows || bad != c.errors {
			t.Errorf("%s: counts %d %d", c.name, rows, bad)
		}
	}
}
func TestReplayErbsF64(t *testing.T) { replayErbs[float64](t) }
func TestReplayErbsF32(t *testing.T) { replayErbs[float32](t) }

func replayBolandOrgill[T Float](t *testing.T) {
	path := "../tests/data/decomposition_more" + suffix[T]() + ".tsv"
	for _, c := range []struct {
		name string
		f    func(string, []T) (T, error)
		rows int
	}{
		{"boland_diffuse_fraction", shape3(BolandDiffuseFraction[T]), 115},
		{"orgill_hollands_diffuse_fraction", func(_ string, a []T) (T, error) { return OrgillHollandsDiffuseFraction(a[0]) }, 104},
		{"boland", pickComponent(Boland[T]), 186},
		{"orgill_hollands", pickC(OrgillHollands[T]), 168},
	} {
		rows, bad, worst := replay(t, path, c.name, c.f)
		t.Logf("%s %s: rows=%d error rows=%d worst=%g", path, c.name, rows, bad, worst)
		if rows != c.rows {
			t.Errorf("%s: rows %d", c.name, rows)
		}
	}
}
func TestReplayBolandOrgillHollandsF64(t *testing.T) { replayBolandOrgill[float64](t) }
func TestReplayBolandOrgillHollandsF32(t *testing.T) { replayBolandOrgill[float32](t) }

func closureCall[T Float](name string, a, b, c T) (T, error) {
	return map[string]func(T, T, T) (T, error){"closure_dni": ClosureDni[T], "closure_ghi": ClosureGhi[T], "closure_dhi": ClosureDhi[T], "clearsky_index": ClearskyIndex[T]}[name](a, b, c)
}

func replayClosure[T Float](t *testing.T) {
	data, err := os.ReadFile("../tests/data/closure" + suffix[T]() + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || line[0] == '#' {
			continue
		}
		c := strings.Split(line, "\t")
		n := func(i int) float64 { v, e := strconv.ParseFloat(c[i], 64); must(t, e); return v }
		got, err := closureCall(c[0], T(n(1)), T(n(2)), T(n(3)))
		count++
		if c[4] != "-" {
			if !replayError(c[4], err) {
				t.Errorf("%s: got %v", line, err)
			}
			continue
		}
		y, o, bound := float64(got), n(5), n(7)*float64(epsilon[T]())*n(6)
		if err != nil || math.Abs(y-o) > bound || math.Abs(y-n(8)) > bound+math.Abs(n(8)-o) {
			t.Errorf("%s: y=%g bound=%g err=%v", line, y, bound, err)
		}
	}
	t.Logf("closure%s rows=%d", suffix[T](), count)
	if count != 30 {
		t.Errorf("rows=%d", count)
	}
}

func must(t *testing.T, err error) {
	if err != nil {
		t.Fatal(err)
	}
}

func TestClosureDniGhiDhiClearskyIndexBothTypes(t *testing.T) {
	replayClosure[float64](t)
	replayClosure[float32](t)
}

func TestErbsComponentsConserveIrradiance(t *testing.T) {
	for z := 0.0; z <= 85; z += 5 {
		c, err := Erbs(500.0, z, 1361)
		if sum := c.Dni*math.Cos(z*math.Pi/180) + c.Dhi; err != nil || math.Abs(sum-500) > 1e-12*500 || c.Ghi != 500 {
			t.Errorf("z=%v %+v %v", z, c, err)
		}
	}
	for _, z := range []float64{87, 89, 90, 180} {
		if c, _ := Erbs(500.0, z, 1361); c != (Components[float64]{Ghi: 500, Dhi: 500}) {
			t.Errorf("z=%v %+v", z, c)
		}
	}
	if c, _ := Erbs(0.0, 45, 1361); c != (Components[float64]{}) {
		t.Error(c)
	}
}
