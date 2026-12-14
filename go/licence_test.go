package solar

import (
	"bytes"
	"os"
	"testing"
)

func TestLicenceFiles(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		t.Run(name, func(t *testing.T) {
			data, err := os.ReadFile(name)
			if err != nil {
				t.Fatal(err)
			}
			if len(data) == 0 {
				t.Fatalf("%s is empty", name)
			}
		})
	}
}

func TestLicenceCopiesMatchRoot(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		t.Run(name, func(t *testing.T) {
			root := repoFile(t, name)
			data, err := os.ReadFile(name)
			if err != nil {
				t.Fatal(err)
			}
			if !bytes.Equal(data, root) {
				t.Errorf("%s differs from the root file", name)
			}
		})
	}
}
