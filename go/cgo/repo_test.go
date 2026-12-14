//go:build cgo && ricemath_capi

package odecgo

import (
	"io/fs"
	"os"
	"testing"
)

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	files, err := fs.Sub(os.DirFS("../.."), rel)
	if err != nil {
		t.Fatal(err)
	}
	info, err := fs.Stat(files, ".")
	if err != nil {
		if !os.IsNotExist(err) || os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: %v", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	if !info.IsDir() {
		t.Fatalf("%s: not a directory", rel)
	}
	return files
}
