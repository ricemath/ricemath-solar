package solar

import (
	"os"
	"strings"
	"testing"
)

const docsMarker = "<!-- expected output of go/example_test.go -->"

// docsMarked returns the code between each docs:start and docs:end line, and the Output lines of the examples that have them.
func docsMarked(t *testing.T, src string) (parts, outputs []string) {
	t.Helper()
	code := make([]string, 0)
	inCode, inOutput := false, false
	for _, line := range strings.Split(src, "\n") {
		text := strings.TrimSpace(line)
		switch {
		case text == "// docs:start":
			inCode, code = true, code[:0]
		case text == "// docs:end":
			inCode = false
			parts = append(parts, strings.Join(code, "\n"))
			code = code[:0]
		case inCode:
			code = append(code, strings.TrimPrefix(line, "\t"))
		case text == "// Output:":
			inOutput = true
		case inOutput && strings.HasPrefix(text, "// "):
			outputs = append(outputs, strings.TrimPrefix(text, "// "))
		default:
			inOutput = false
		}
	}
	return parts, outputs
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "docs/go.md"))
	if err != nil {
		t.Fatal(err)
	}
	doc := string(data)
	src, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	parts, outputs := docsMarked(t, string(src))
	if len(parts) != 2 {
		t.Fatalf("want 2 marked code parts, got %d", len(parts))
	}
	for _, part := range parts {
		if !strings.Contains(doc, "```go\n"+part+"\n```") {
			t.Errorf("docs/go.md has no go block holding the marked code:\n%s", part)
		}
	}
	_, after, found := strings.Cut(doc, docsMarker+"\n")
	if !found {
		t.Fatal("docs/go.md has no expected-output marker line")
	}
	block := strings.TrimPrefix(after, "\n")
	block = strings.TrimPrefix(block, "```text\n")
	block, _, _ = strings.Cut(block, "```")
	got := strings.Split(strings.TrimSuffix(block, "\n"), "\n")
	// The document shows the output of the two marked examples, in order.
	if len(outputs) < 3 {
		t.Fatalf("want the output lines of the examples, got %v", outputs)
	}
	want := append([]string{outputs[0]}, outputs[len(outputs)-2:]...)
	if len(got) != len(want) {
		t.Fatalf("docs/go.md shows %d output lines, example_test.go has %d", len(got), len(want))
	}
	for i := range want {
		if got[i] != want[i] {
			t.Errorf("output line %d differs: docs/go.md has %q, example_test.go has %q", i+1, got[i], want[i])
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "docs/go.md"))
	if err != nil {
		t.Fatal(err)
	}
	doc := string(data)
	for name := range ports[float64]() {
		var goName strings.Builder
		// The Go function Position is the port of the Rust function solar_position.
		for _, word := range strings.Split(strings.TrimPrefix(name, "solar_"), "_") {
			goName.WriteString(strings.ToUpper(word[:1]) + word[1:])
		}
		if !strings.Contains(doc, "`"+goName.String()+"`") {
			t.Errorf("docs/go.md does not name %s (Rust %s)", goName.String(), name)
		}
	}
}
