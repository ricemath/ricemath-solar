package solar

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-solar-rust/go/internal/fixture"
)

func iamEval[T Float](name string, a []T) (T, error) {
	switch name {
	case "ashrae_iam":
		return AshraeIam(a[0], a[1])
	case "martin_ruiz_iam":
		return MartinRuizIam(a[0], a[1])
	case "physical_iam":
		return PhysicalIam(a[0], a[1], a[2], a[3])
	case "schlick_iam":
		return SchlickIam(a[0])
	case "sapm_iam":
		return SapmIam(a[0], [6]T{a[1], a[2], a[3], a[4], a[5], a[6]})
	default:
		return TableIam(a[0], a[1:6], a[6:11])
	}
}

func iamReplay[T Float](t *testing.T, suffix string) {
	t.Helper()
	for i, name := range []string{"ashrae_iam", "martin_ruiz_iam", "physical_iam"} {
		rows, errs, worst := replay(t, "../tests/fixtures/values"+suffix+".tsv", name, func(_ string, a []T) (T, error) { return iamEval(name, a) })
		t.Logf("%s%s rows=%d errors=%d worst=%g", name, suffix, rows, errs, worst)
		if rows != []int{38, 53, 75}[i] || errs != []int{8, 8, 16}[i] {
			t.Fatal("replay coverage")
		}
	}
	table, err := fixture.Read("../tests/data/iam_more" + suffix + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	for _, row := range table.Rows {
		a := make([]T, 11)
		for i := range a {
			if row[i+1] != "-" {
				a[i] = T(num(row[i+1]))
			}
		}
		y, err := iamEval(row[0], a)
		if row[12] != "-" {
			if !replayError(row[12], err) {
				t.Errorf("%v: %v", row, err)
			}
			continue
		}
		o, scale, k, x := num(row[13]), num(row[14]), num(row[15]), num(row[16])
		bound := k * float64(epsilon[T]()) * scale
		if err != nil || math.Abs(float64(y)-o) > bound || math.Abs(float64(y)-x) > bound+math.Abs(x-o) {
			t.Errorf("%v: got %g %v", row, y, err)
		}
	}
	t.Logf("IAM more%s: %d rows", suffix, len(table.Rows))
	if len(table.Rows) != 62 {
		t.Fatal("IAM more coverage")
	}
}

func TestAshraeIamMartinRuizIamPhysicalIamSapmIamSchlickIamTableIamReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) { iamReplay[float64](t, "") })
	t.Run("f32", func(t *testing.T) { iamReplay[float32](t, "_f32") })
}

func iamModifiers[T Float](t *testing.T, a T) [3]T {
	t.Helper()
	x, ex := AshraeIam(a, T(0.05))
	y, ey := MartinRuizIam(a, T(0.16))
	z, ez := PhysicalIam(a, T(1.526), T(4), T(0.002))
	if err := temperatureChecks(ex, ey, ez); err != nil {
		t.Fatal(err)
	}
	return [3]T{x, y, z}
}

func iamProperties[T Float](t *testing.T) {
	t.Helper()
	previous := [3]T{1, 1, 1}
	if iamModifiers(t, T(0)) != previous {
		t.Fatal("normal incidence")
	}
	for a := 0; a < 90; a++ {
		current := iamModifiers(t, T(a))
		for i, v := range current {
			if v < 0 || v > 1+4*epsilon[T]() || v > previous[i]+4*epsilon[T]() {
				t.Fatalf("angle %d: %v", a, current)
			}
		}
		previous = current
	}
	for _, a := range []T{90, 120, 180} {
		if iamModifiers(t, a) != [3]T{} {
			t.Fatal("backside")
		}
	}
}

func iamMoreProperties[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct{ a, w T }{{0, 1}, {90, 0}, {120, 0}} {
		if y, e := SchlickIam(tc.a); e != nil || y != tc.w {
			t.Fatal("Schlick limit", y, e)
		}
	}
	b := [6]T{T(0.9), T(-0.001)}
	for _, a := range []T{0, 90} {
		w := T(0)
		if a == 0 {
			w = b[0]
		}
		if y, e := SapmIam(a, b); e != nil || y != w {
			t.Fatal("SAPM limit")
		}
	}
	angles, values := []T{0, 30, 60, 90}, []T{1, T(0.9), T(0.6), 0}
	for i, a := range angles {
		if y, e := TableIam(a, angles, values); e != nil || y != values[i] {
			t.Fatal("table knot")
		}
	}
	for _, a := range []T{180, T(math.Copysign(0, -1))} {
		w := T(0)
		if a == 0 {
			w = 1
		}
		if y, e := TableIam(a, angles, values); e != nil || y != w {
			t.Fatal("table limit")
		}
	}
}

func TestAshraeIamPhysicalIamSchlickIamSapmIamTableIamProperties(t *testing.T) {
	iamProperties[float64](t)
	iamProperties[float32](t)
	iamMoreProperties[float64](t)
	iamMoreProperties[float32](t)
	for a := 0; a < 90; a++ {
		single, double := iamModifiers(t, float32(a)), iamModifiers(t, float64(a))
		for i, v := range single {
			if math.Abs(float64(v)-double[i]) > 16*0x1p-23 {
				t.Fatal("precision agreement", a)
			}
		}
	}
}

func iamInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != name {
		t.Fatalf("expected invalid %s: %v", name, err)
	}
}

func iamInputChecks[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name, want string
		a          []T
	}{
		{"martin_ruiz_iam", "a_r", []T{0, 0}},
		{"physical_iam", "n", []T{0, T(0.9), 0, 0}},
		{"ashrae_iam", "aoi", []T{-1, -1}},
		{"martin_ruiz_iam", "aoi", []T{-1, 0}},
		{"physical_iam", "aoi", []T{-1, 0, -1, -1}},
		{"ashrae_iam", "b0", []T{120, -1}},
		{"martin_ruiz_iam", "a_r", []T{120, 0}},
	} {
		_, err := iamEval(tc.name, tc.a)
		iamInvalid(t, err, tc.want)
	}
	for _, a := range []T{0, 120} {
		for i, name := range []string{"n", "extinction", "thickness"} {
			args := []T{a, 0, -1, -1}
			if i > 0 {
				args[1] = 1
			}
			if i > 1 {
				args[2] = 0
			}
			_, err := iamEval("physical_iam", args)
			iamInvalid(t, err, name)
		}
	}
	for _, a := range []T{T(math.NaN()), -1, 181} {
		_, err := SchlickIam(a)
		iamInvalid(t, err, "aoi")
	}
	b := [6]T{1, 0, 0, 0, 0, T(math.NaN())}
	_, err := SapmIam(T(10), b)
	iamInvalid(t, err, "b")
	for _, tc := range []struct {
		a              T
		angles, values []T
		want           string
	}{
		{10, []T{0}, []T{1}, "angles"},
		{10, []T{0, 30, 60, 90}, []T{1, T(0.9), T(0.6)}, "values"},
		{10, []T{0, 30, 30, 90}, []T{1, T(0.9), T(0.6), 0}, "angles"},
		{10, []T{0, 30, 60, 95}, []T{1, T(0.9), T(0.6), 0}, "angles"},
		{10, []T{0, 30, 60, 90}, []T{1, T(0.9), T(-0.1), 0}, "values"},
		{T(math.NaN()), []T{0, 90}, []T{1, 0}, "aoi"},
	} {
		_, err := TableIam(tc.a, tc.angles, tc.values)
		iamInvalid(t, err, tc.want)
	}
}

func TestAshraeIamMartinRuizIamPhysicalIamSchlickIamSapmIamTableIamInputs(t *testing.T) {
	iamInputChecks[float64](t)
	iamInputChecks[float32](t)
}
