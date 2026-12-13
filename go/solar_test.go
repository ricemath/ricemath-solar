package solar

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-solar-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-solar-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "latitude", Reason: "must be finite"}
	missing := &NoValueError{Reason: "below horizon"}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input latitude: must be finite"},
		{missing, ErrNoValue, ErrInvalidInput, "no value: below horizon"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("other")) {
			t.Fatalf("sentinel mismatch: %v", wrapped)
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("error text: %v", tc.err)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	var gotMissing *NoValueError
	if !errors.As(fmt.Errorf("context: %w", missing), &gotMissing) || *gotMissing != *missing {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Fields("function variant a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 error o o_dec scale k x mono")
	for _, tc := range []struct {
		name string
		rows int
	}{{"values.tsv", 2941}, {"values_f32.tsv", 1994}} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", tc.name))
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, columns) {
				t.Fatalf("table: %d rows, columns %v", len(table.Rows), table.Columns)
			}
			for i, name := range columns {
				if table.Col(name) != i {
					t.Fatalf("column %s", name)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureReadEdges(t *testing.T) {
	for _, tc := range []struct {
		text  string
		valid bool
	}{
		{"# comment\na\tb\n1\n", false},
		{"a\tb\n1\t2\t3\n", false},
		{"# no header\n", false},
		{"", false},
		{"# comment\r\na\tb\r\n# comment\r\n1\t\r\n", true},
	} {
		path := filepath.Join(t.TempDir(), "input.tsv")
		if err := os.WriteFile(path, []byte(tc.text), 0o600); err != nil {
			t.Fatal(err)
		}
		table, err := fixture.Read(path)
		if (err == nil) != tc.valid {
			t.Fatalf("Read(%q): %v", tc.text, err)
		}
		if tc.valid && !reflect.DeepEqual(table.Rows, [][]string{{"1", ""}}) {
			t.Fatalf("rows: %v", table.Rows)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		text    string
		want    float64
		ok, bad bool
	}{
		{"-", 0, false, false},
		{"nan", math.NaN(), true, false},
		{"inf", math.Inf(1), true, false},
		{"-inf", math.Inf(-1), true, false},
		{"1.25", 1.25, true, false},
		{"broken", 0, false, true},
		{"1e999", 0, false, true},
	} {
		got, ok, err := fixture.Float(tc.text)
		if (err != nil) != tc.bad || ok != tc.ok {
			t.Fatalf("Float(%q): %v, %v, %v", tc.text, got, ok, err)
		}
		if ok && got != tc.want && !(math.IsNaN(got) && math.IsNaN(tc.want)) {
			t.Fatalf("Float(%q): %v", tc.text, got)
		}
	}
	got, err := fixture.Floats("1.25;-inf;nan", ";")
	if err != nil || len(got) != 3 || got[0] != 1.25 || !math.IsInf(got[1], -1) || !math.IsNaN(got[2]) {
		t.Fatalf("Floats: %v, %v", got, err)
	}
	got, err = fixture.Floats("-", ",")
	if err != nil || len(got) != 0 {
		t.Fatalf("absent list: %v, %v", got, err)
	}
	for _, text := range []string{"bad", "1,-", "1,"} {
		if _, err := fixture.Floats(text, ","); err == nil {
			t.Fatalf("invalid list accepted: %q", text)
		}
	}
}
