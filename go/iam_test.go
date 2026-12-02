package solar

import (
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
		geometryCheck(t, rows == []int{38, 53, 75}[i] && errs == []int{8, 8, 16}[i], "replay coverage", name, rows, errs)
	}
	table, err := fixture.Read("../tests/data/iam_more" + suffix + ".tsv")
	geometryCheck(t, err == nil, err)
	for _, row := range table.Rows {
		a := make([]T, 11)
		for i := range a {
			if row[i+1] != "-" {
				a[i] = T(num(row[i+1]))
			}
		}
		y, err := iamEval(row[0], a)
		if row[12] != "-" {
			geometryCheck(t, replayError(row[12], err), row, err)
			continue
		}
		o, scale, k, x := num(row[13]), num(row[14]), num(row[15]), num(row[16])
		bound := k * float64(epsilon[T]()) * scale
		geometryCheck(t, err == nil && math.Abs(float64(y)-o) <= bound && math.Abs(float64(y)-x) <= bound+math.Abs(x-o), row, y, err)
	}
	t.Logf("IAM more%s: %d rows", suffix, len(table.Rows))
	geometryCheck(t, len(table.Rows) == 62, "IAM more coverage", len(table.Rows))
}

func TestAshraeIamMartinRuizIamPhysicalIamSapmIamSchlickIamTableIamReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) { iamReplay[float64](t, "") })
	t.Run("f32", func(t *testing.T) { iamReplay[float32](t, "_f32") })
}

func TestAshraeIamInputError(t *testing.T) {
	_, err := AshraeIam(-1.0, -1.0)
	geometryCheck(t, replayError("InvalidInput:aoi", err), err)
	_, err = AshraeIam(float32(120), -1)
	geometryCheck(t, replayError("InvalidInput:b0", err), err)
}
