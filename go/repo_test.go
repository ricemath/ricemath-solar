package solar

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the parent folder of the folder that holds go.mod, found upward from the test folder.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, e := os.Stat(filepath.Join(dir, "go.mod")); e == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found above the test folder")
		}
		dir = parent
	}
}

// repoPath returns the path of rel (from the repository root). A missing path fails when RICEMATH_REPO_TESTS is 1, else it skips.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: not found", path)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatal(err)
	}
	return data
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}
