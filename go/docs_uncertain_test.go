package solar

import (
	"strings"
	"testing"
)

// The plain sections come first without uncertainty terms; the later section shows both calls and the no-change sentence.
func TestDocsGoUncertaintyIsOptionalAndLast(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	i := strings.Index(doc, "## Uncertain numbers")
	if i < 0 {
		t.Fatal("no uncertainty section")
	}
	if strings.Contains(strings.ToLower(doc[:i]), "uncertain") {
		t.Error("uncertainty terminology before the uncertainty section")
	}
	later := doc[i:]
	for _, want := range []string{"solar.RossTemperature(800.0", "solar.RossTemperatureU(", "Plain calls do not change"} {
		if !strings.Contains(later, want) {
			t.Errorf("uncertainty section lacks %q", want)
		}
	}
	if strings.Index(later, "solar.RossTemperature(") > strings.Index(later, "solar.RossTemperatureU(") {
		t.Error("plain call must come before the uncertain call")
	}
}

// Rust parity: an exact input at a range edge gives no warning; a near edge names the input.
func TestUncertainRustEdgeParity(t *testing.T) {
	ex := func(v float64) Measured[float64] { return Measured[float64]{v, 0} }
	r, err := RossTemperatureU(ex(0), ex(25), ex(45))
	if err != nil || r.Warning != nil {
		t.Fatalf("exact edge: %v %v", r, err)
	}
	r, err = RossTemperatureU(ex(800), ex(25), Measured[float64]{21, 0.6})
	if err != nil || r.Warning == nil || r.Warning.Input != "noct" {
		t.Fatalf("noct: %v %v", r, err)
	}
}
