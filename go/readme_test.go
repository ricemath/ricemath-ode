package ode

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

var readmePair = regexp.MustCompile("(?s)```go\n(.*?)\n```\n\n```text\n(.*?)\n```")

func runGoProgram(t *testing.T, source string) string {
	t.Helper()
	if _, err := exec.LookPath("go"); err != nil {
		t.Skip("no go command")
	}
	root, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := "module pagecheck\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-ode-rust/go v0.0.0\n\n" +
		"replace github.com/ricemath/ricemath-ode-rust/go => " + root + "\n"
	for name, text := range map[string]string{"go.mod": mod, "main.go": source} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOTOOLCHAIN=local", "GOPROXY=off", "GOWORK=off", "GOFLAGS=-mod=mod")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("program failed: %v\n%s", err, out)
	}
	return string(out)
}

// Given the examples of go/README.md, when each program or snippet runs, then its output equals
// the text block after it.
func TestReadmeExamplesRun(t *testing.T) {
	data, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	page, _, _ := strings.Cut(string(data), "## Technical notes")
	_, page, ok := strings.Cut(page, "## Quick start")
	if !ok {
		t.Fatal("no Quick start section")
	}
	pairs := readmePair.FindAllStringSubmatch(page, -1)
	var programs, snippets [][]string
	for _, p := range pairs {
		if strings.HasPrefix(p[1], "package main") {
			programs = append(programs, p)
		} else {
			snippets = append(snippets, p)
		}
	}
	if len(programs) != 2 || len(snippets) != 30 {
		t.Fatalf("want 2 programs and 30 snippets, got %d and %d", len(programs), len(snippets))
	}
	// Given the error program, when it runs, then it prints the shown lines.
	if got := runGoProgram(t, programs[1][1]); strings.TrimRight(got, "\n") != programs[1][2] {
		t.Errorf("error program: got %q, want %q", got, programs[1][2])
	}
	// Given the first program and each snippet, when they run together, then each output matches.
	source := strings.Replace(programs[0][1], "func main() {", "func quickStart() {", 1)
	for i, s := range snippets {
		source += fmt.Sprintf("\nfunc example%d() {\n%s\n}\n", i, s[1])
	}
	source += "\nfunc main() {\n\tfmt.Println(\"=== quick\")\n\tquickStart()\n"
	for i := range snippets {
		source += fmt.Sprintf("\tfmt.Println(\"=== %d\")\n\texample%d()\n", i, i)
	}
	source += "}\n"
	want := make([]string, 0, 1+len(snippets))
	want = append(want, programs[0][2])
	for _, s := range snippets {
		want = append(want, s[2])
	}
	parts := strings.Split(runGoProgram(t, source), "=== ")[1:]
	if len(parts) != len(want) {
		t.Fatalf("got %d outputs, want %d", len(parts), len(want))
	}
	for i, part := range parts {
		_, body, _ := strings.Cut(part, "\n")
		if strings.TrimRight(body, "\n") != want[i] {
			t.Errorf("example %d: got %q, want %q", i, body, want[i])
		}
	}
}

// Given go/README.md, when read, then each Go function has a section with every part.
func TestReadmeFunctionSections(t *testing.T) {
	data, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	page, _, _ := strings.Cut(string(data), "## Technical notes")
	sections := regexp.MustCompile("(?m)^### `([A-Z]\\w*)`$").FindAllStringSubmatchIndex(page, -1)
	if len(sections) != 30 {
		t.Fatalf("want 30 function sections, got %d", len(sections))
	}
	for i, loc := range sections {
		end := len(page)
		if i+1 < len(sections) {
			end = sections[i+1][0]
		}
		name, body := page[loc[2]:loc[3]], page[loc[0]:end]
		for _, part := range []string{
			"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**",
			"**Errors:**", "**Example:**", "**Method:**",
		} {
			if !strings.Contains(body, part) {
				t.Errorf("%s: missing %s", name, part)
			}
		}
	}
}
