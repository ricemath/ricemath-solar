package solar

import (
	"errors"
	"fmt"
	"strings"
	"testing"

	"ricemath.com/solar/internal/fixture"
)

func replayPerez[T Float](t *testing.T) {
	file := "perez_sky_diffuse"
	if is32[T]() {
		file += "_f32"
	}
	table, e := fixture.Read(repoPath(t, "tests/data/"+file+".tsv"))
	geometryCheck(t, e == nil, e)
	for _, row := range table.Rows {
		f := rowField(table, row)
		a := args[T](table, row)
		var y T
		var err error
		if f("function") == "perez_sky_diffuse" {
			y, err = PerezSkyDiffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
		} else {
			var p PerezComponentsResult[T]
			p, err = PerezComponents(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
			y = []T{p.Isotropic, p.Circumsolar, p.Horizon}[int(num(f("part")))]
		}
		if f("error") != "-" {
			want := f("error")
			geometryCheck(t, replayError(want, err), file, row, err)
			continue
		}
		o, x := num(f("o")), num(f("x"))
		bound := num(f("k")) * float64(epsilon[T]()) * num(f("scale"))
		gap := func(p, q float64) float64 { return geometryGap("perez", p, q) }
		geometryCheck(t, err == nil && gap(float64(y), o) <= bound && gap(float64(y), x) <= bound+gap(x, o), file, row, y, bound)
	}
	geometryCheck(t, len(table.Rows) >= 500, file, len(table.Rows))
}

func TestPerezReplay(t *testing.T) {
	replayPerez[float64](t)
	replayPerez[float32](t)
}

func TestPerezInvalidInput(t *testing.T) {
	_, err := PerezSkyDiffuse(30.0, 180, 40, 180, 800, 100, 0, 1.3)
	var bad *InvalidInputError
	if !errors.As(err, &bad) || !strings.Contains(bad.Name, "dni_extra") {
		t.Fatalf("want InvalidInputError for dni_extra, got %v", err)
	}
	_, err = PerezComponents(30.0, 180, 40, 180, 800, 100, 1361, -1)
	if !errors.As(err, &bad) || bad.Name != "airmass_absolute" {
		t.Fatalf("want InvalidInputError for airmass_absolute, got %v", err)
	}
}

func TestPerezFlatPlaneIsDhi(t *testing.T) {
	y, err := PerezSkyDiffuse(0.0, 180, 40, 180, 800, 100, 1361, 1.3)
	if err != nil || y < 100-1e-9 || y > 100+1e-9 {
		t.Fatalf("y=%v err=%v", y, err)
	}
}

func ExamplePerezSkyDiffuse() {
	v, err := PerezSkyDiffuse(30.0, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("%.10g\n", v)
	// Output:
	// 119.9355632
}

func ExamplePerezComponents() {
	p, err := PerezComponents(30.0, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g\n", p.Isotropic, p.Circumsolar, p.Horizon)
	// Output:
	// 49.24136054 60.70906419 9.985138444
}
