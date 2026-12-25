package solar

import ("testing";"fmt")

func TestDbg(t *testing.T) {
	v := []float64{2458849.5, 69, 39.74, -105.18, 1830, 820, 11, 0.5667}
	m := sunTimesModel(v, 0)
	s, _ := SunRiseTransitSet(v[0], v[1], &Site{v[2], v[3], v[4], v[5], v[6], v[7]})
	fmt.Println(m.out[0].v, s.Transit, m.out[1].v, s.Sunrise)
	w := append([]float64(nil), v...); w[3] += 1e-5
	m2 := sunTimesModel(w, 0)
	fmt.Println((m2.out[0].v-m.out[0].v)/1e-5, m.out[0].g[3])
}
