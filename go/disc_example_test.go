package solar_test

import (
	"fmt"

	solar "ricemath.com/solar"
)

func ExampleAirmassKasten1966() {
	v, err := solar.AirmassKasten1966(40.0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("%.10g\n", v)
	// Output: 1.303679547
}

func ExampleDiscKn() {
	v, err := solar.DiscKn(0.5, 1.5)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("%.10g\n", v)
	// Output: 0.1604753327
}

func ExampleDisc() {
	v, err := solar.Disc(600.0, 40.0, 1361.0, 1.3)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("%.10g\n", v)
	// Output: 333.3651227
}
