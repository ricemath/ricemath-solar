package solar

import (
	"errors"
	"fmt"
	"math"
	"strings"

	"github.com/ricemath/ricemath-solar-rust/go/internal/fixture"
)

// num parses decimals and nan/inf; opt treats '-' as absent.
func num(s string) float64 {
	v, ok := opt(s)
	if !ok {
		panic("missing number")
	}
	return v
}

func opt(s string) (float64, bool) {
	v, ok, err := fixture.Float(s)
	if err != nil {
		panic(err)
	}
	return v, ok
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

// replay checks O: |y-o|<=k*eps*scale, X: |y-x|<=bound+|x-o|,
// and P: no backward step exceeding twice the larger bound for variant/a2..a10.
// Errors match kind/name; one Errorf collects all failures, including no rows.
// Returns row count, error count and worst O error in eps*scale units.
func replay[T Float](t replayReporter, path, function string, f func(string, []T) (T, error)) (rows, errorRows int, worst float64) {
	table, err := fixture.Read(path)
	if err != nil {
		t.Errorf("failed rows: %v", err)
		return
	}
	failures := []string{}
	check := func(ok bool, message string) {
		if !ok {
			failures = append(failures, message)
		}
	}
	last := map[string]replayPrevious{}
	for _, row := range table.Rows {
		field := rowField(table, row)
		if field("function") != function {
			continue
		}
		rows++
		variant, a := field("variant"), args[T](table, row)
		at := fmt.Sprintf("%s %s %s %v", path, function, variant, a)
		got, err := f(variant, a)
		if want := field("error"); want != "-" {
			errorRows++
			check(replayError(want, err), fmt.Sprintf("%s: expected %s, got %v", at, want, err))
			continue
		}
		o := num(field("o"))
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected %g, got %v", at, o, err))
			continue
		}
		y, unit := float64(got), float64(epsilon[T]())*num(field("scale"))
		bound := num(field("k")) * unit
		if unit > 0 {
			worst = math.Max(worst, math.Abs(y-o)/unit)
		}
		check(math.Abs(y-o) <= bound, fmt.Sprintf("%s: route O got %g oracle %g bound %g", at, y, o, bound))
		if x, ok := opt(field("x")); ok {
			check(math.Abs(y-x) <= bound+math.Abs(x-o), at+": route X")
		}
		check(replayMono(variant, field, y, bound, last), at+": route P not "+field("mono"))
	}
	check(rows > 0, path+": no rows of "+function)
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return
}

func rowField(table *fixture.Table, row []string) func(string) string {
	return func(name string) string {
		if col := table.Col(name); col >= 0 {
			return row[col]
		}
		return "-"
	}
}

func replayError(want string, err error) bool {
	var invalid *InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return errors.Is(err, ErrNoValue)
}

func replayMono(variant string, field func(string) string, y, bound float64, last map[string]replayPrevious) bool {
	way := field("mono")
	if way == "-" {
		return true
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
	return !ok || step <= 2*math.Max(bound, prev.bound)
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
