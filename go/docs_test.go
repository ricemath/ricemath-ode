package ode

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func readGoDoc(t *testing.T, read func() ([]byte, error)) string {
	t.Helper()
	data, err := read()
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func docBlocks(t *testing.T, text, language string) []string {
	t.Helper()
	parts := strings.Split(text, "```"+language+"\n")[1:]
	blocks := make([]string, 0, len(parts))
	for _, part := range parts {
		block, _, ok := strings.Cut(part, "\n```")
		if !ok {
			t.Fatalf("unclosed %s block", language)
		}
		blocks = append(blocks, block)
	}
	return blocks
}

// Given the marked examples, their code and output must match the document exactly.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readGoDoc(t, func() ([]byte, error) { return os.ReadFile("example_test.go") })
	blocks := docBlocks(t, doc, "go")
	var output []string
	parts := strings.Split(source, "// docs:start\n")[1:]
	if len(parts) != 2 {
		t.Fatalf("want two marked examples, got %d", len(parts))
	}
	for _, part := range parts {
		code, rest, ok := strings.Cut(part, "// docs:end")
		if !ok {
			t.Fatal("missing docs:end")
		}
		code = strings.ReplaceAll(strings.TrimSpace(code), "\n\t", "\n")
		if !slices.Contains(blocks, code) {
			t.Errorf("document missing Go block:\n%s", code)
		}
		_, rest, ok = strings.Cut(rest, "// Output:\n")
		if !ok {
			t.Fatal("missing Output block")
		}
		for _, line := range strings.Split(rest, "\n") {
			line = strings.TrimPrefix(line, "\t")
			if !strings.HasPrefix(line, "// ") {
				break
			}
			output = append(output, strings.TrimPrefix(line, "// "))
		}
	}
	_, expected, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n")
	if !ok {
		t.Fatal("missing expected output marker")
	}
	texts := docBlocks(t, expected, "text")
	if len(texts) != 1 {
		t.Fatalf("want one expected output block, got %d", len(texts))
	}
	got := strings.Split(texts[0], "\n")
	if len(got) != len(output) {
		t.Fatalf("output line count: got %d, want %d", len(got), len(output))
	}
	for i, line := range output {
		if got[i] != line {
			t.Errorf("document output line %d: got %q, want %q", i+1, got[i], line)
		}
	}
}

// Given the existing port map, every mapped Go function must appear in the document.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	file, err := parser.ParseFile(token.NewFileSet(), "rosenbrock23_test.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	ast.Inspect(file, func(node ast.Node) bool {
		assignment, ok := node.(*ast.AssignStmt)
		if !ok || len(assignment.Lhs) != 1 || len(assignment.Rhs) != 1 {
			return true
		}
		name, ok := assignment.Lhs[0].(*ast.Ident)
		if !ok || name.Name != "ports" {
			return true
		}
		ports, ok := assignment.Rhs[0].(*ast.CompositeLit)
		if !ok {
			t.Fatal("ports is no longer a literal map")
		}
		for _, element := range ports.Elts {
			pair, ok := element.(*ast.KeyValueExpr)
			if !ok {
				t.Fatal("port has no key/value pair")
			}
			value := pair.Value
			if generic, isGeneric := value.(*ast.IndexExpr); isGeneric {
				value = generic.X
			}
			function, ok := value.(*ast.Ident)
			if !ok {
				t.Fatal("port has no function name")
			}
			count++
			if !strings.Contains(doc, "`"+function.Name+"`") {
				t.Errorf("document missing function %s", function.Name)
			}
		}
		return false
	})
	if count != 30 {
		t.Fatalf("want 30 ported functions, got %d", count)
	}
}

// Given go/README.md, when read, then it has the sections of the page in order.
func TestReadmeHasSectionsInOrder(t *testing.T) {
	page := readGoDoc(t, func() ([]byte, error) { return os.ReadFile("README.md") })
	if !strings.HasPrefix(page, "# ") {
		t.Fatal("README.md does not start with a title")
	}
	position := 0
	for _, heading := range []string{
		"\n## Install\n", "\n## Quick start\n", "\n## Functions\n", "\n## Errors\n",
		"\n## Accuracy\n", "\n## Release notes\n", "\n## Help\n",
	} {
		index := strings.Index(page[position:], heading)
		if index < 0 {
			t.Fatalf("missing section %q after offset %d", strings.TrimSpace(heading), position)
		}
		position += index + len(heading)
	}
	for _, want := range []string{
		"go get ricemath.com/ode@latest", "https://pkg.go.dev/ricemath.com/ode",
		"go/vX.Y.Z", "CHANGELOG.md", "LICENSE-MIT", "LICENSE-APACHE",
	} {
		if !strings.Contains(page, want) {
			t.Errorf("README.md lacks %q", want)
		}
	}
}

// Given the first marked example of example_test.go, when go/README.md is read, then its Go block
// holds the code and the next text block equals the output lines. A difference names the line.
func TestReadmeHoldsFirstExample(t *testing.T) {
	page := readGoDoc(t, func() ([]byte, error) { return os.ReadFile("README.md") })
	source := readGoDoc(t, func() ([]byte, error) { return os.ReadFile("example_test.go") })
	part := strings.Split(source, "// docs:start\n")[1]
	code, rest, ok := strings.Cut(part, "// docs:end")
	if !ok {
		t.Fatal("missing docs:end")
	}
	code = strings.ReplaceAll(strings.TrimSpace(code), "\n\t", "\n")
	opening := "```go\n" + code + "\n```\n\n```text\n"
	index := strings.Index(page, opening)
	if index < 0 {
		t.Fatalf("README.md missing Go block:\n%s", code)
	}
	_, rest, ok = strings.Cut(rest, "// Output:\n")
	if !ok {
		t.Fatal("missing Output block")
	}
	var want []string
	for _, line := range strings.Split(rest, "\n") {
		line = strings.TrimPrefix(line, "\t")
		if !strings.HasPrefix(line, "// ") {
			break
		}
		want = append(want, strings.TrimPrefix(line, "// "))
	}
	block, _, ok := strings.Cut(page[index+len(opening):], "\n```")
	if !ok {
		t.Fatal("unclosed text block")
	}
	got := strings.Split(block, "\n")
	if len(got) != len(want) {
		t.Fatalf("output line count: got %d, want %d", len(got), len(want))
	}
	for i, line := range want {
		if got[i] != line {
			t.Errorf("README.md output line %d: got %q, want %q", i+1, got[i], line)
		}
	}
}

var docLink = regexp.MustCompile(`\]\(([^)\s]+)\)`)

// Given the documents of go/, when a link is read, then it is a relative file of go/ or starts with https://.
func TestGoDocLinks(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := readGoDoc(t, func() ([]byte, error) { return fs.ReadFile(os.DirFS("."), name) })
		for _, match := range docLink.FindAllStringSubmatch(text, -1) {
			link := match[1]
			if strings.HasPrefix(link, "https://") {
				continue
			}
			path, _, _ := strings.Cut(link, "#")
			if path == "" {
				continue
			}
			if strings.Contains(path, ":") || strings.HasPrefix(path, "/") || strings.HasPrefix(path, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, link)
				continue
			}
			if _, err := os.Stat(path); err != nil {
				t.Errorf("%s: link %q: %v", name, link, err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when read, then its top version equals Version and it names the tag form.
func TestChangelogTopVersion(t *testing.T) {
	text := readGoDoc(t, func() ([]byte, error) { return os.ReadFile("CHANGELOG.md") })
	match := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if match == nil {
		t.Fatal("no version entry")
	}
	if match[1] != Version {
		t.Errorf("top version %q, want %q", match[1], Version)
	}
	if !strings.Contains(text, "go/v<version>") {
		t.Error("CHANGELOG.md does not name the tag form go/v<version>")
	}
}

// Given the documents of go/, when read, then none names a replace line for the module.
func TestNoReplaceInGoDocs(t *testing.T) {
	names := []string{"README.md", "INSTALL.md", "CONTRIBUTING.md", "CHANGELOG.md", "doc.go", "go.mod"}
	for _, name := range names {
		text := readGoDoc(t, func() ([]byte, error) { return fs.ReadFile(os.DirFS("."), name) })
		if strings.Contains(text, "replace ricemath.com/ode") ||
			strings.Contains(text, "github.com/ricemath/ricemath-ode-rust/go") {
			t.Errorf("%s names a replace line or the old module path", name)
		}
	}
}
