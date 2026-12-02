package solar

import (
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

func TestAshraeIamInputError(t *testing.T) {
	_, err := AshraeIam(-1.0, -1.0)
	if !replayError("InvalidInput:aoi", err) {
		t.Fatal(err)
	}
}
