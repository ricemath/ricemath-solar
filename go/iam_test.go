package solar

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-solar-rust/go/internal/fixture"
)

func iamEval[T Float](name string, a []T) (T, error) {
	f := map[string]func() (T, error){
		"ashrae_iam":      func() (T, error) { return AshraeIam(a[0], a[1]) },
		"martin_ruiz_iam": func() (T, error) { return MartinRuizIam(a[0], a[1]) },
		"physical_iam":    func() (T, error) { return PhysicalIam(a[0], a[1], a[2], a[3]) },
		"schlick_iam":     func() (T, error) { return SchlickIam(a[0]) },
		"sapm_iam":        func() (T, error) { return SapmIam(a[0], [6]T{a[1], a[2], a[3], a[4], a[5], a[6]}) },
		"table_iam":       func() (T, error) { return TableIam(a[0], a[1:6], a[6:11]) },
	}
	return f[name]()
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
		if err != nil || !(math.Abs(float64(y)-o) <= bound && math.Abs(float64(y)-x) <= bound+math.Abs(x-o)) {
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

func TestAshraeIamInputError(t *testing.T) {
	_, err := AshraeIam(-1.0, -1.0)
	if !replayError("InvalidInput:aoi", err) {
		t.Fatal(err)
	}
}

// Given invalid inputs, when evaluated, then errors.As identifies the first argument.
func iamInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != name {
		t.Fatalf("want InvalidInput:%s, got %v", name, err)
	}
}

func iamModifiers[T Float](t *testing.T, angle T) [3]T {
	t.Helper()
	var out [3]T
	for i, c := range []struct {
		name string
		args []T
	}{
		{"ashrae_iam", []T{angle, T(0.05)}},
		{"martin_ruiz_iam", []T{angle, T(0.16)}},
		{"physical_iam", []T{angle, T(1.526), 4, T(0.002)}},
	} {
		y, err := iamEval(c.name, c.args)
		if err != nil {
			t.Fatal(err)
		}
		out[i] = y
	}
	return out
}

func iamProperties[T Float](t *testing.T) {
	t.Helper()
	if iamModifiers(t, T(0)) != [3]T{1, 1, 1} {
		t.Fatal("normal incidence")
	}
	previous := [3]T{1, 1, 1}
	for angle := 0; angle < 90; angle++ {
		current := iamModifiers(t, T(angle))
		for i, y := range current {
			if y < 0 || y > 1+4*epsilon[T]() || y > previous[i]+4*epsilon[T]() {
				t.Fatalf("angle=%d modifier=%d: %g", angle, i, y)
			}
		}
		previous = current
	}
	for _, a := range []T{90, 120, 180} {
		if iamModifiers(t, a) != [3]T{} {
			t.Fatal("backside modifier")
		}
	}
	iamMoreProperties[T](t)
}

func iamMoreProperties[T Float](t *testing.T) {
	t.Helper()
	for _, a := range []T{0, 90, 120} {
		y, err := SchlickIam(a)
		want := T(0)
		if a == 0 {
			want = 1
		}
		if err != nil || y != want {
			t.Fatal("Schlick limit", y, err)
		}
		b := [6]T{T(0.9), T(-0.001)}
		y, err = SapmIam(a, b)
		want = 0
		if a == 0 {
			want = b[0]
		}
		if err != nil || y != want {
			t.Fatal("SAPM limit", y, err)
		}
	}
	angles, values := []T{0, 30, 60, 90}, []T{1, T(0.9), T(0.6), 0}
	for i, a := range angles {
		y, err := TableIam(a, angles, values)
		if err != nil || y != values[i] {
			t.Fatal("table knot", a, y, err)
		}
	}
	for _, a := range []T{T(math.Copysign(0, -1)), 180} {
		y, err := TableIam(a, angles, values)
		want := T(0)
		if a == 0 {
			want = 1
		}
		if err != nil || y != want {
			t.Fatal("table endpoint", y, err)
		}
	}
}

func TestAshraeIamMartinRuizIamPhysicalIamSchlickIamSapmIamTableIamProperties(t *testing.T) {
	t.Run("f64", func(t *testing.T) { iamProperties[float64](t) })
	t.Run("f32", func(t *testing.T) { iamProperties[float32](t) })
	for angle := 0; angle < 90; angle++ {
		single, double := iamModifiers(t, float32(angle)), iamModifiers(t, float64(angle))
		for i, y := range single {
			if math.Abs(float64(y)-double[i]) > 16*float64(epsilon[float32]()) {
				t.Fatalf("f32 agreement at %d", angle)
			}
		}
	}
}

func iamInputChecks[T Float](t *testing.T) {
	t.Helper()
	cases := []struct {
		name  string
		args  []T
		field string
	}{
		{"martin_ruiz_iam", []T{0, 0}, "a_r"},
		{"physical_iam", []T{0, T(0.9), 0, 0}, "n"},
		{"ashrae_iam", []T{-1, -1}, "aoi"},
		{"martin_ruiz_iam", []T{-1, 0}, "aoi"},
		{"physical_iam", []T{-1, 0, -1, -1}, "aoi"},
		{"ashrae_iam", []T{120, -1}, "b0"},
		{"martin_ruiz_iam", []T{120, 0}, "a_r"},
	}
	for _, a := range []T{0, 120} {
		for i, field := range []string{"n", "extinction", "thickness"} {
			args := []T{a, 0, -1, -1}
			if i > 0 {
				args[1] = 1
			}
			if i > 1 {
				args[2] = 0
			}
			_, err := PhysicalIam(args[0], args[1], args[2], args[3])
			iamInvalid(t, err, field)
		}
	}
	for _, c := range cases {
		_, err := iamEval(c.name, c.args)
		iamInvalid(t, err, c.field)
	}
	for _, a := range []T{T(math.NaN()), -1, 181, T(math.Inf(1))} {
		_, err := SchlickIam(a)
		iamInvalid(t, err, "aoi")
	}
	for i := 0; i < 6; i++ {
		b := [6]T{1}
		b[i] = T(math.NaN())
		_, err := SapmIam(T(120), b)
		iamInvalid(t, err, "b")
	}
	for _, c := range []struct {
		a              T
		angles, values []T
		field          string
	}{
		{10, []T{0}, []T{1}, "angles"},
		{10, []T{0, 90}, []T{1}, "values"},
		{10, []T{0, 30, 30, 90}, []T{1, 1, 1, 0}, "angles"},
		{10, []T{0, 95}, []T{1, 0}, "angles"},
		{10, []T{0, 90}, []T{1, -1}, "values"},
		{T(math.NaN()), nil, nil, "aoi"},
		{10, []T{0, T(math.NaN())}, []T{1, 0}, "angles"},
		{10, []T{0, 90}, []T{1, T(math.Inf(1))}, "values"},
	} {
		_, err := TableIam(c.a, c.angles, c.values)
		iamInvalid(t, err, c.field)
	}
}

func TestAshraeIamMartinRuizIamPhysicalIamSchlickIamSapmIamTableIamInputChecks(t *testing.T) {
	t.Run("f64", func(t *testing.T) { iamInputChecks[float64](t) })
	t.Run("f32", func(t *testing.T) { iamInputChecks[float32](t) })
}
