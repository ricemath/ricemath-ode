package ode

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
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
	doc := readGoDoc(t, func() ([]byte, error) { return os.ReadFile("../docs/go.md") })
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
		var lines []string
		for _, line := range strings.Split(strings.TrimSuffix(code, "\t"), "\n") {
			lines = append(lines, strings.TrimPrefix(line, "\t"))
		}
		code = strings.TrimSpace(strings.Join(lines, "\n"))
		found := false
		for _, block := range blocks {
			found = found || block == code
		}
		if !found {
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
	doc := readGoDoc(t, func() ([]byte, error) { return os.ReadFile("../docs/go.md") })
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
			if generic, ok := value.(*ast.IndexExpr); ok {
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
