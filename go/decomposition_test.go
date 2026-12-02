package solar

import (
	"errors"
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
		{"boland", pickComponent(func(g, z, e, a, b T) (Components[T], error) { return Boland(g, z, e, a, b) }), 186},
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
	if count != 29 {
		t.Errorf("rows=%d", count)
	}
}

func must(t *testing.T, err error) {
	if err != nil {
		t.Fatal(err)
	}
}

func closureProperties[T Float](t *testing.T) {
	close := func(a, b T) bool { return abs(a-b) <= 8*epsilon[T]()*fmax(abs(b), 1) }
	for _, z := range []T{0, 30, 60, 85, 87, 89.9, 90, 120, 180} {
		for _, g := range []T{0, 1, 500, 1200} {
			d := g / 2
			if z < 90 {
				dni, _ := ClosureDni(g, d, z)
				if back, _ := ClosureGhi(dni, d, z); !close(back, g) {
					t.Errorf("ghi round trip %v %v", g, z)
				}
			}
			ghi, _ := ClosureGhi(g, d, z)
			if back, _ := ClosureDhi(ghi, g, z); !close(back, d) {
				t.Errorf("dhi round trip %v %v", g, z)
			}
			if z >= 87 {
				e, _ := Erbs(g, z, 1361)
				if back, _ := ClosureGhi(e.Dni, e.Dhi, z); !close(back, e.Ghi) {
					t.Errorf("erbs closure %v %v", g, z)
				}
			}
			for _, clear := range []T{0, 0.01, 500} {
				if i, err := ClearskyIndex(g, clear, 1.5); err != nil || i < 0 || i > 1.5 {
					t.Errorf("index %v %v", i, err)
				}
			}
		}
	}
}

func closureBadInputs[T Float](t *testing.T) {
	for _, c := range []struct {
		f     string
		names [3]string
	}{{"closure_dni", [3]string{"ghi", "dhi", "zenith"}}, {"closure_ghi", [3]string{"dni", "dhi", "zenith"}}, {"closure_dhi", [3]string{"ghi", "dni", "zenith"}}, {"clearsky_index", [3]string{"ghi", "clearsky_ghi", "max_index"}}} {
		for i, name := range c.names {
			for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), -1} {
				a := [3]T{1, 1, 1}
				for j := i; j < 3; j++ {
					a[j] = bad
				}
				_, err := closureCall(c.f, a[0], a[1], a[2])
				var inv *InvalidInputError
				if !errors.As(err, &inv) || inv.Name != name {
					t.Errorf("%s %v: want %s got %v", c.f, a, name, err)
				}
			}
		}
	}
	maxT := T(math.MaxFloat32)
	if !is32[T]() {
		maxT = T(math.Float64frombits(0x7FEFFFFFFFFFFFFF))
	}
	if _, err := ClosureDni(maxT, 0, 89.9); !errors.Is(err, ErrNoValue) {
		t.Error(err)
	}
	if _, err := ClosureGhi(maxT, maxT, 0); !errors.Is(err, ErrNoValue) {
		t.Error(err)
	}
	if v, err := ClosureDni[T](1, 1, 89.9); v != 0 || err != nil {
		t.Error(v, err)
	}
	if _, err := ClosureDni[T](1, 1, 90); !errors.Is(err, ErrNoValue) {
		t.Error(err)
	}
	if _, err := ClosureDhi[T](1, 500, 0); !errors.Is(err, ErrNoValue) {
		t.Error(err)
	}
	if _, err := ClearskyIndex[T](1, 0, 0); !errors.Is(err, ErrInvalidInput) {
		t.Error(err)
	}
}

func TestClosureDniGhiDhiClearskyIndexBothTypes(t *testing.T) {
	replayClosure[float64](t)
	replayClosure[float32](t)
	closureProperties[float64](t)
	closureProperties[float32](t)
	closureBadInputs[float64](t)
	closureBadInputs[float32](t)
}

func TestErbsDiffuseFractionBoundsAndLimits(t *testing.T) {
	for i := 0; i <= 100; i++ {
		kt := float64(i) / 100
		d64, _ := ErbsDiffuseFraction(kt)
		d32, _ := ErbsDiffuseFraction(float32(kt))
		if d64 < 0.1645 || d64 > 1 || d32 < 0.1645 || d32 > 1 {
			t.Errorf("i=%d %v %v", i, d64, d32)
		}
	}
	m64, _ := ErbsDiffuseFraction(0.79223)
	m32, _ := ErbsDiffuseFraction(float32(0.79223))
	for _, df := range []float64{m64, float64(m32)} {
		if df < 0.1645 || df >= 0.165 {
			t.Errorf("minimum %v", df)
		}
	}
	zero, _ := ErbsDiffuseFraction(0.0)
	one, _ := ErbsDiffuseFraction(1.0)
	low, _ := ErbsDiffuseFraction(0.22)
	mid, _ := ErbsDiffuseFraction(0.8)
	if zero != 1 || one != 0.165 || math.Abs(low-(1-0.09*0.22)) > 2.3e-16 || mid <= 0.165 || mid >= 0.166 {
		t.Error(zero, one, low, mid)
	}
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

func TestClearnessIndexBoundsAndCosineClamp(t *testing.T) {
	for _, z := range []float64{0, 45, 85, 87, 90, 180} {
		for _, g := range []float64{0, 50, 500, 2000} {
			if kt, err := ClearnessIndex(g, z, 1361); err != nil || kt < 0 || kt > 1 {
				t.Errorf("%v %v %v", g, z, kt)
			}
		}
	}
	h, _ := ClearnessIndex(50.0, 90, 1361)
	top, _ := ClearnessIndex(2000.0, 0, 1361)
	if math.Abs(h-50/(1361*0.065)) > 2.3e-16 || top != 1 {
		t.Error(h, top)
	}
}

func TestErbsF32AgreesWithF64(t *testing.T) {
	for _, z := range []float32{0, 30, 60, 85, 87, 90} {
		k32, _ := ClearnessIndex[float32](500, z, 1361)
		k64, _ := ClearnessIndex(500.0, float64(z), 1361)
		d32, _ := ErbsDiffuseFraction(k32)
		d64, _ := ErbsDiffuseFraction(k64)
		c32, _ := Erbs[float32](500, z, 1361)
		c64, _ := Erbs(500.0, float64(z), 1361)
		eps := float64(epsilon[float32]())
		if math.Abs(float64(k32)-k64) > 8*eps || math.Abs(float64(d32)-d64) > 64*eps {
			t.Errorf("z=%v", z)
		}
		for _, p := range [][2]float64{{float64(c32.Ghi), c64.Ghi}, {float64(c32.Dni), c64.Dni}, {float64(c32.Dhi), c64.Dhi}} {
			if math.Abs(p[0]-p[1]) > 512*eps*math.Max(p[1], 1) {
				t.Errorf("z=%v %v", z, p)
			}
		}
	}
}

func TestErbsClearnessIndexInputsCheckedInOrder(t *testing.T) {
	nan := math.NaN()
	for _, c := range []struct {
		name string
		err  error
	}{
		{"ghi", func() error { _, e := ClearnessIndex(-1.0, nan, 0); return e }()},
		{"ghi", func() error { _, e := Erbs(-1.0, nan, 0); return e }()},
		{"zenith", func() error { _, e := ClearnessIndex(0.0, 181, 0); return e }()},
		{"zenith", func() error { _, e := Erbs(0.0, 181, 0); return e }()},
		{"dni_extra", func() error { _, e := Erbs(500.0, 90, 0); return e }()},
		{"clearness_index", func() error { _, e := ErbsDiffuseFraction(1.5); return e }()},
	} {
		var bad *InvalidInputError
		if !errors.As(c.err, &bad) || bad.Name != c.name {
			t.Errorf("want %s got %v", c.name, c.err)
		}
	}
}

func bolandOrgillProperties[T Float](t *testing.T) {
	previous := T(1)
	for i := 0; i <= 100; i++ {
		kt := T(float64(i) / 100)
		b, _ := BolandDiffuseFraction(kt, 6.63, T(5.38/6.63))
		o, _ := OrgillHollandsDiffuseFraction(kt)
		if b < 0 || b > previous || o < 0 || o > 1 {
			t.Fatalf("kt=%v %v %v", kt, b, o)
		}
		previous = b
	}
	for _, p := range []float64{0.35, 0.75} {
		at, _ := OrgillHollandsDiffuseFraction(T(p))
		l, _ := OrgillHollandsDiffuseFraction(T(p - 1e-5))
		r, _ := OrgillHollandsDiffuseFraction(T(p + 1e-5))
		if at != T(1.557)-T(1.84)*T(p) || abs(l-r) >= 0.01 {
			t.Errorf("breakpoint %v", p)
		}
	}
	for _, z := range []float64{0, 45, 80, 86.999, 87, 89.9, 180} {
		for _, g := range []float64{0, 1, 500, 1200} {
			b, _ := Boland(T(g), T(z), 1361, 6.63, T(5.38/6.63))
			o, _ := OrgillHollands(T(g), T(z), 1361)
			for _, c := range []Components[T]{b, o} {
				resid := abs(c.Dhi + T(c.Dni*cos(radians(T(z)))) - c.Ghi)
				if c.Ghi != T(g) || resid > T(16*math.Max(g, 1))*epsilon[T]() || (z >= 87 && (c.Dni != 0 || c.Dhi != T(g))) {
					t.Errorf("z=%v g=%v %+v", z, g, c)
				}
			}
		}
	}
}

func TestBolandOrgillHollandsRouteBothTypes(t *testing.T) {
	bolandOrgillProperties[float64](t)
	bolandOrgillProperties[float32](t)
}
