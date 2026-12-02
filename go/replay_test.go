package solar

import (
	"errors"
	"fmt"
	"math"
	"strings"

	"github.com/ricemath/ricemath-solar-rust/go/internal/fixture"
)

// num accepts round-trip decimals, nan, inf and -inf; opt treats '-' as absent.
func num(s string) float64 {
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		panic("bad number: " + s)
	}
	return v
}

func opt(s string) (float64, bool) {
	if s == "-" {
		return 0, false
	}
	return num(s), true
}

// args rounds present a1..a10 to T, in signature order.
func args[T Float](table *fixture.Table, row []string) []T {
	out := []T{}
	for i := 1; i <= 10; i++ {
		col := table.Col(fmt.Sprintf("a%d", i))
		if col >= 0 {
			if v, ok := opt(row[col]); ok {
				out = append(out, T(v))
			}
		}
	}
	return out
}

type (
	replayReporter interface{ Errorf(string, ...any) }
	replayPrevious struct{ y, bound float64 }
)

// replay returns rows, error rows and worst route O error in eps*scale units.
// O: |y-o| <= k*eps*scale (zero scale requires equality).
// X: |y-x| <= k*eps*scale + |x-o|. P groups variant and a2..a10
// in file order; a backward step may not exceed twice the larger row bound.
// Error rows match the error kind and, for InvalidInput, the input name.
// All failures, including absence of rows, are reported in one Errorf.
func replay[T Float](t replayReporter, path, function string, f func(string, []T) (T, error)) (rows, errorRows int, worst float64) {
	table, err := fixture.Read(path)
	if err != nil {
		t.Errorf("failed rows: %v", err)
		return
	}
	failures := []string{}
	last := map[string]replayPrevious{}
	for _, row := range table.Rows {
		field := func(name string) string {
			col := table.Col(name)
			if col < 0 {
				return "-"
			}
			return row[col]
		}
		if field("function") != function {
			continue
		}
		rows++
		variant := field("variant")
		a := args[T](table, row)
		at := fmt.Sprintf("%s %s %s %v", path, function, variant, a)
		got, err := f(variant, a)
		if want := field("error"); want != "-" {
			errorRows++

			if !replayError(want, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, want, err))
			}
			continue
		}
		o := num(field("o"))
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected %g, got %v", at, o, err))
			continue
		}
		y := float64(got)
		unit := float64(epsilon[T]()) * num(field("scale"))
		bound := num(field("k")) * unit
		if unit > 0 {
			worst = math.Max(worst, math.Abs(y-o)/unit)
		}
		if math.Abs(y-o) > bound || math.IsNaN(y) {
			failures = append(failures, fmt.Sprintf("%s: route O got %g oracle %g bound %g", at, y, o, bound))
		}
		if x, ok := opt(field("x")); ok {
			if math.Abs(y-x) > bound+math.Abs(x-o) || math.IsNaN(y) {
				failures = append(failures, at+": route X")
			}
		}
		if failure := replayMono(at, variant, field, y, bound, last); failure != "" {
			failures = append(failures, failure)
		}
	}
	if rows == 0 {
		failures = append(failures, path+": no rows of "+function)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return
}

func replayError(want string, err error) bool {
	var invalid *InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return errors.Is(err, ErrNoValue)
}

func replayMono(at, variant string, field func(string) string, y, bound float64, last map[string]replayPrevious) string {
	way := field("mono")
	if way == "-" {
		return ""
	}
	key := variant
	for i := 2; i <= 10; i++ {
		key += "\t" + field(fmt.Sprintf("a%d", i))
	}
	prev, ok := last[key]
	last[key] = replayPrevious{y, bound}
	step := y - prev.y
	if way == "up" {
		step = prev.y - y
	}
	if ok && step > 2*math.Max(bound, prev.bound) {
		return at + ": route P not " + way
	}
	return ""
}

func shape3[T Float](f func(T, T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2]) }
}

func shape5[T Float](f func(T, T, T, T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2], a[3], a[4]) }
}

func shape6[T Float](f func(T, T, T, T, T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2], a[3], a[4], a[5]) }
}

func shape7[T Float](f func(T, T, T, T, T, T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2], a[3], a[4], a[5], a[6]) }
}
