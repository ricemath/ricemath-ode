package ode

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

// Given the module, when its license files are read, then each exists and is not empty.
func TestLicenceFiles(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		t.Run(name, func(t *testing.T) {
			data, err := fs.ReadFile(os.DirFS("."), name)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if len(data) == 0 {
				t.Fatalf("%s: file is empty", name)
			}

			// Given a clone, when the root copy is read, then its bytes equal the module copy.
			t.Run("RootCopy", func(t *testing.T) {
				if !bytes.Equal(data, repoFile(t, name)) {
					t.Errorf("%s: module copy differs from the root file", name)
				}
			})
		})
	}
}
