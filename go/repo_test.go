package ode

import (
	"io/fs"
	"os"
	"os/exec"
	"strings"
	"testing"
)

// Given the module file, when read, then it declares the public module path.
func TestModulePath(t *testing.T) {
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(string(data), "module ricemath.com/ode\n") {
		t.Fatalf("unexpected module path: %s", data)
	}
}

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(".."), rel)
	if err != nil {
		repoInputError(t, rel, err)
	}
	return data
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	files, err := fs.Sub(os.DirFS(".."), rel)
	if err != nil {
		t.Fatal(err)
	}
	info, err := fs.Stat(files, ".")
	if err != nil {
		repoInputError(t, rel, err)
	}
	if !info.IsDir() {
		t.Fatalf("%s: not a directory", rel)
	}
	return files
}

func repoInputError(t *testing.T, rel string, err error) {
	t.Helper()
	if !os.IsNotExist(err) || os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: %v", rel, err)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// Given a missing repository input, when required or optional, then it fails or skips with its path.
func TestRepositoryInputPolicy(t *testing.T) {
	if mode := os.Getenv("RICEMATH_INPUT_PROBE"); mode != "" {
		if mode == "file" {
			repoFile(t, "tests/absent-repository-input")
		} else {
			repoDir(t, "tests/absent-repository-input")
		}
		t.Fatal("missing input was accepted")
	}
	binary, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	for _, mode := range []string{"file", "dir"} {
		for _, required := range []string{"0", "1"} {
			cmd := exec.Command(binary, "-test.run=^TestRepositoryInputPolicy$", "-test.v")
			cmd.Env = append(os.Environ(), "RICEMATH_INPUT_PROBE="+mode, "RICEMATH_REPO_TESTS="+required)
			out, err := cmd.CombinedOutput()
			want := "--- SKIP: TestRepositoryInputPolicy"
			if required == "1" {
				want = "--- FAIL: TestRepositoryInputPolicy"
			}
			if (err != nil) != (required == "1") || !strings.Contains(string(out), want) || !strings.Contains(string(out), "tests/absent-repository-input") {
				t.Fatalf("%s required=%s: %v\n%s", mode, required, err, out)
			}
			if required == "0" && !strings.Contains(string(out), "tests/absent-repository-input: not in a clone of the repository") {
				t.Fatalf("missing skip reason: %s", out)
			}
		}
	}
}
