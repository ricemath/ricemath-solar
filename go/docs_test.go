package solar

import (
	"fmt"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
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
	data := repoFile(t, "docs/go.md")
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
	data := repoFile(t, "docs/go.md")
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

// moduleDoc reads only the module folder, including when it is in the module cache.
func moduleDoc(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestPackageDocFile(t *testing.T) {
	file, err := parser.ParseFile(token.NewFileSet(), "doc.go", nil, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	if file.Doc == nil || !strings.HasPrefix(file.Doc.Text(), "Package solar ") || len(file.Decls) != 0 {
		t.Fatal("doc.go must contain the package comment and package clause only")
	}
	old, err := parser.ParseFile(token.NewFileSet(), "solar.go", nil, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	if old.Doc != nil {
		t.Fatal("solar.go still has a package comment")
	}
}

func TestModuleReadmeSections(t *testing.T) {
	doc := moduleDoc(t, "README.md")
	// The owner-standard page keeps its existing heading names and full function reference.
	for _, heading := range []string{"## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"} {
		_, after, found := strings.Cut(doc, "\n"+heading+"\n")
		if !found {
			t.Fatalf("README.md: missing or out-of-order heading %s", heading)
		}
		doc = after
	}
}

func docFence(t *testing.T, doc, language string) string {
	t.Helper()
	_, after, found := strings.Cut(doc, "```"+language+"\n")
	if !found {
		t.Fatalf("missing %s block", language)
	}
	block, _, found := strings.Cut(after, "\n```")
	if !found {
		t.Fatal("unclosed code block")
	}
	return block
}

func outputDifference(got, want string) error {
	gotLines, wantLines := strings.Split(got, "\n"), strings.Split(want, "\n")
	for i, line := range wantLines {
		if i >= len(gotLines) {
			return fmt.Errorf("output line %d missing: want %q", i+1, line)
		}
		if gotLines[i] != line {
			return fmt.Errorf("output line %d differs: README.md has %q, example_test.go has %q", i+1, gotLines[i], line)
		}
	}
	if len(gotLines) != len(wantLines) {
		return fmt.Errorf("output line %d is extra: %q", len(wantLines)+1, gotLines[len(wantLines)])
	}
	return nil
}

func TestModuleReadmeExample(t *testing.T) {
	doc := moduleDoc(t, "README.md")
	_, doc, found := strings.Cut(doc, "\n## Quick start\n")
	if !found {
		t.Fatal("missing Quick start")
	}
	parts, outputs := docsMarked(t, moduleDoc(t, "example_test.go"))
	if len(parts) == 0 || len(outputs) == 0 {
		t.Fatal("missing marked example or output")
	}
	program := docFence(t, doc, "go")
	file, err := parser.ParseFile(token.NewFileSet(), "example.go", program, 0)
	if err != nil || file.Name.Name != "main" {
		t.Fatalf("README.md example is not a complete main program: %v", err)
	}
	_, body, found := strings.Cut(program, "func main() {\n")
	if !found {
		t.Fatal("README.md example has no main function")
	}
	body = strings.TrimSuffix(body, "\n}")
	lines := strings.Split(body, "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	if strings.Join(lines, "\n") != parts[0] {
		t.Fatal("README.md main body differs from the first marked example")
	}
	// The first example has one output block, ending at the next function.
	first, _, _ := strings.Cut(moduleDoc(t, "example_test.go"), "\n}\n")
	_, firstOutputs := docsMarked(t, first)
	if err := outputDifference(docFence(t, doc, "text"), strings.Join(firstOutputs, "\n")); err != nil {
		t.Fatal(err)
	}
}

func TestModuleReadmeOutputMismatch(t *testing.T) {
	for _, tc := range []struct{ got, want, line string }{
		{"changed", "expected", "line 1 differs"},
		{"one", "one\ntwo", "line 2 missing"},
		{"one\ntwo", "one", "line 2 is extra"},
	} {
		if err := outputDifference(tc.got, tc.want); err == nil || !strings.Contains(err.Error(), tc.line) {
			t.Fatalf("outputDifference(%q, %q): %v; want %s", tc.got, tc.want, err, tc.line)
		}
	}
}

// stripFences removes closed fenced code blocks, keeping the newline after each.
func stripFences(doc string) string {
	isFence := func(line string) bool {
		return strings.HasPrefix(strings.TrimLeft(line, " "), "```")
	}
	lines := strings.Split(doc, "\n")
	var kept []string
	for i := 0; i < len(lines); i++ {
		if isFence(lines[i]) {
			end := -1
			for j := i + 1; j < len(lines); j++ {
				if isFence(lines[j]) {
					end = j
					break
				}
			}
			if end >= 0 {
				kept = append(kept, "")
				i = end
				continue
			}
		}
		kept = append(kept, lines[i])
	}
	return strings.Join(kept, "\n")
}

func TestModuleDocLinks(t *testing.T) {
	links := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, match := range links.FindAllStringSubmatch(stripFences(moduleDoc(t, name)), -1) {
			link := match[1]
			if strings.HasPrefix(link, "https://") {
				continue
			}
			path, _, _ := strings.Cut(link, "#")
			if path == "" {
				path = name
			}
			if !filepath.IsLocal(path) {
				t.Errorf("%s: link leaves module: %s", name, link)
				continue
			}
			if _, err := os.Stat(path); err != nil {
				t.Errorf("%s: link %s: %v", name, link, err)
			}
		}
	}
}

func TestModuleChangelogVersion(t *testing.T) {
	doc := moduleDoc(t, "CHANGELOG.md")
	_, after, found := strings.Cut(doc, "\n## [")
	if !found || !strings.HasPrefix(after, Version+"]") {
		t.Fatalf("CHANGELOG.md: first release must be %s", Version)
	}
	if !strings.Contains(doc, "go/v"+Version) || !strings.Contains(doc, "go/v<version>") {
		t.Fatal("CHANGELOG.md: missing release tag or tag form")
	}
}

func TestModuleHasNoLocalInstall(t *testing.T) {
	local := regexp.MustCompile(`(?m)(?:re` + `place|-(?:re` + `place))[^\n]*ricemath\.com/solar`)
	oldPath := "github.com/ricemath/" + "ricemath-solar-rust/go"
	err := filepath.WalkDir(".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() {
			return nil
		}
		text := moduleDoc(t, path)
		if local.MatchString(text) || strings.Contains(text, oldPath) {
			t.Errorf("%s: obsolete local install instructions", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

func TestDocsGoModuleInstall(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	if !strings.Contains(doc, "go get ricemath.com/solar@latest") || strings.Contains(doc, "replace ") {
		t.Fatal("docs/go.md must install from the module proxy without a local override")
	}
	if !strings.Contains(doc, "/go/README.md") {
		t.Fatal("docs/go.md must link to the module README")
	}
}
