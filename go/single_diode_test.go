package solar

import (
	"errors"
	"math"
	"testing"

	"ricemath.com/solar/internal/fixture"
)

func singleDiodeEval[T Float](name, field string, a []T) (T, error) {
	switch name {
	case "desoto_parameters":
		p, err := DesotoParametersAt(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9])
		return map[string]T{"il": p.Il, "i0": p.I0, "a": p.A, "rs": p.Rs, "rsh": p.Rsh}[field], err
	case "current_at_voltage":
		return CurrentAtVoltage(a[0], a[1], a[2], a[3], a[4], a[5])
	case "voltage_at_current":
		return VoltageAtCurrent(a[0], a[1], a[2], a[3], a[4], a[5])
	case "open_circuit_voltage":
		return OpenCircuitVoltage(a[0], a[1], a[2], a[3], a[4])
	case "short_circuit_current":
		return ShortCircuitCurrent(a[0], a[1], a[2], a[3], a[4])
	}
	m, err := MaxPowerPointOf(a[0], a[1], a[2], a[3], a[4])
	return map[string]T{"v_mp": m.VMp, "i_mp": m.IMp, "p_mp": m.PMp, "i_sc": m.ISc, "v_oc": m.VOc, "fill_factor": m.FillFactor}[field], err
}

func singleDiodeReplay[T Float](t *testing.T, file string) {
	table, err := fixture.Read(repoPath(t, file))
	if err != nil {
		t.Fatal(err)
	}
	for _, row := range table.Rows {
		n := map[string]int{"desoto_parameters": 10, "current_at_voltage": 6, "voltage_at_current": 6}[row[0]]
		if n == 0 {
			n = 5
		}
		a := make([]T, n)
		for i := range a {
			a[i] = T(num(row[i+1]))
		}
		y, err := singleDiodeEval(row[0], row[15], a)
		if want := row[11]; want != "-" {
			var invalid *InvalidInputError
			if !errors.As(err, &invalid) || "InvalidInput:"+invalid.Name != want {
				t.Errorf("%v: want %s, got %v", row, want, err)
			}
			continue
		}
		o, tol := num(row[12]), num(row[13])
		if err != nil || math.Abs(float64(y)-o) > tol {
			t.Errorf("%v: got %g (%v), want %g tol %g", row, y, err, o, tol)
			continue
		}
		if x, ok := opt(row[14]); ok && math.Abs(float64(y)-x) > tol+math.Abs(x-o) {
			t.Errorf("%v: route X got %g", row, y)
		}
	}
	if len(table.Rows) < 200 {
		t.Errorf("only %d rows", len(table.Rows))
	}
}

func TestSingleDiodeReplayF64(t *testing.T) {
	singleDiodeReplay[float64](t, "tests/data/single_diode.tsv")
}
func TestSingleDiodeReplayF32(t *testing.T) {
	singleDiodeReplay[float32](t, "tests/data/single_diode_f32.tsv")
}

func TestSingleDiodeInvalidInput(t *testing.T) {
	_, err := CurrentAtVoltage(-1.0, 6, 1e-10, 1.8, 0.3, 300)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "v" || !errors.Is(err, ErrInvalidInput) {
		t.Errorf("got %v", err)
	}
	if _, err := VoltageAtCurrent(7.0, 6, 1e-10, 1.8, 0.3, 300); !errors.As(err, &invalid) || invalid.Name != "i" {
		t.Errorf("got %v", err)
	}
	if _, err := DesotoParametersAt(1000.0, -300, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677); !errors.As(err, &invalid) || invalid.Name != "t_cell" {
		t.Errorf("got %v", err)
	}
}

func TestSingleDiodeExample(t *testing.T) {
	p, err := DesotoParametersAt(1000.0, 25, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677)
	if err != nil || math.Abs(p.Il-6) > 1e-12 || math.Abs(p.Rsh-300) > 1e-9 {
		t.Fatalf("%+v %v", p, err)
	}
	m, err := MaxPowerPointOf(p.Il, p.I0, p.A, p.Rs, p.Rsh)
	if err != nil || m.PMp <= 0 || m.FillFactor <= 0 || m.FillFactor >= 1 {
		t.Fatalf("%+v %v", m, err)
	}
}
