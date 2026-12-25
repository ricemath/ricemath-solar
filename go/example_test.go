package solar_test

import (
	"errors"
	"fmt"
	"math"

	solar "ricemath.com/solar"
)

func ExampleSandiaModuleTemperature() {
	// docs:start
	t, err := solar.SandiaModuleTemperature(0.0, -20.0, 0.0, -3.47, -0.0594)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("module temperature: %.10g\n", t)
	// docs:end

	// Output:
	// module temperature: -20
}

func ExampleHaurwitzGhi() {
	ghi, err := solar.HaurwitzGhi(0.0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("ghi: %.10g\n", ghi)
	// Output:
	// ghi: 1035.092033
}

func ExampleCosAngleOfIncidence() {
	c, err := solar.CosAngleOfIncidence(0.0, 180.0, 0.0, 0.0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("cos aoi: %.10g\n", c)
	// Output:
	// cos aoi: 1
}

func ExampleAshraeIam() {
	m, err := solar.AshraeIam(0.0, 0.05)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("iam: %.10g\n", m)
	// Output:
	// iam: 1
}

func ExampleDisc() {
	dni, err := solar.Disc(600.0, 40, 1361, 1.3)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("dni: %.10g\n", dni)
	// Output:
	// dni: 333.3651227
}

func Example_errors() {
	// docs:start
	_, err := solar.JulianDay(2000, 1, math.NaN())
	var bad *solar.InvalidInputError
	fmt.Println(errors.Is(err, solar.ErrInvalidInput), errors.Is(err, solar.ErrNoValue))
	if errors.As(err, &bad) {
		fmt.Printf("name %s: %s\n", bad.Name, bad.Reason)
	}
	// docs:end

	// Output:
	// true false
	// name day: must be finite and in its stated half-open interval
}
