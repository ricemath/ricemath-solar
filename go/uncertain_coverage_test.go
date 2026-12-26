package solar

import (
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// goUncertainExempt lists the functions that have an uncertainty form in the C header and cannot
// have one in go/, each with its reason. "Not written yet" is not a reason.
var goUncertainExempt = map[string]string{
	"airmass_kasten1966": "go/ has no plain AirmassKasten1966; an uncertain form needs the plain function first, which is a separate port",
	"delta_t":            "go/ has no plain DeltaT; an uncertain form needs the plain function first, which is a separate port",
	"solar_position":     "go/ has no plain SolarPosition; an uncertain form needs the plain function first, which is a separate port",
	"perez_sky_diffuse":  "go/ has no plain Perez sky diffuse port yet; an uncertain form needs the plain function first, which is a separate port",
}

// cUncertainFunctions returns the base names (without the rm_solar_ prefix, _f32, _u and
// _propagate) of the functions that have a _u or _propagate form in the C header.
func cUncertainFunctions(t *testing.T) []string {
	t.Helper()
	data := repoFile(t, "capi/include/ricemath_solar_uncertain.h")
	re := regexp.MustCompile(`\brm_solar_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)\s*\(`)
	seen := map[string]bool{}
	var names []string
	for _, m := range re.FindAllStringSubmatch(string(data), -1) {
		if !seen[m[1]] {
			seen[m[1]] = true
			names = append(names, m[1])
		}
	}
	return names
}

func camel(s string) string {
	var b strings.Builder
	for _, p := range strings.Split(s, "_") {
		b.WriteString(strings.ToUpper(p[:1]) + p[1:])
	}
	return b.String()
}

// goSource returns the text of the non-test Go files of the package.
func goSource(t *testing.T) string {
	t.Helper()
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	var b strings.Builder
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		data, err := fs.ReadFile(os.DirFS("."), f)
		if err != nil {
			t.Fatal(err)
		}
		b.Write(data)
	}
	return b.String()
}

func hasGoForm(src, fn, suffix string) bool {
	return regexp.MustCompile(`(?m)^func ` + regexp.QuoteMeta(camel(fn)+suffix) + `[\[(]`).MatchString(src)
}

// Each function with an uncertainty form in the C header has the U and Propagate forms in go/,
// or is in the reasoned list above. Removing one form makes this test fail.
func TestGoHasEveryUncertainFunctionOfTheCHeader(t *testing.T) {
	names := cUncertainFunctions(t)
	if len(names) < 50 {
		t.Fatalf("the header lists %d functions, expected at least 50", len(names))
	}
	src := goSource(t)
	for _, fn := range names {
		if reason, ok := goUncertainExempt[fn]; ok {
			if strings.TrimSpace(reason) == "" || strings.Contains(strings.ToLower(reason), "not written") {
				t.Errorf("%s: the exemption needs a real reason", fn)
			}
			continue
		}
		for _, suffix := range []string{"U", "Propagate"} {
			if !hasGoForm(src, fn, suffix) {
				t.Errorf("%s has an uncertainty form in the C header and no %s%s in go/", fn, camel(fn), suffix)
			}
		}
	}
	for fn := range goUncertainExempt {
		found := false
		for _, n := range names {
			found = found || n == fn
		}
		if !found {
			t.Errorf("exempt function %s is not in the C header", fn)
		}
	}
}
