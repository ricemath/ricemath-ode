package ode

import (
	"fmt"
	"math"
	"os"
	"slices"
	"strings"
	"testing"
)

// Given the stiff examples of docs/go.md, when their code is run, then the printed text equals the shown output and the code block is in the document.
func TestDocsGoHoldsStiffExamples(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	src, e := os.ReadFile("stiff_example_test.go")
	if e != nil {
		t.Fatal(e)
	}
	o := func(rtol, atol float64) *Options[float64] {
		return &Options[float64]{Rtol: rtol, Atol: atol, MaxStep: math.Inf(1), MaxSteps: 100000}
	}
	f := func(_ float64, y, dy []float64) { dy[0] = -y[0] }
	jac := func(_ float64, _, j []float64) { j[0] = -1 }
	ra, bd := []float64{1}, []float64{1}
	_, e1 := Radau5(f, jac, 0, 1, ra, o(1e-10, 1e-12), make([]float64, Radau5WorkLen(1)), make([]int, 3))
	_, e2 := Bdf(f, jac, 0, 1, bd, o(1e-9, 1e-12), make([]float64, BdfWorkLen(1)), make([]int, 1))
	outputs := map[string]string{
		"ExampleRadau5": fmt.Sprintf("y(1) = %.8f, error: %v", ra[0], e1),
		"ExampleBdf":    fmt.Sprintf("y(1) = %.6f, error: %v", bd[0], e2),
	}
	parts := strings.Split(string(src), "// docs:start\n")[1:]
	if len(parts) != 2 {
		t.Fatalf("want two marked examples, got %d", len(parts))
	}
	for i, name := range []string{"ExampleRadau5", "ExampleBdf"} {
		code, rest, _ := strings.Cut(parts[i], "// docs:end")
		code = strings.ReplaceAll(strings.TrimSpace(code), "\n\t", "\n")
		if !slices.Contains(docBlocks(t, doc, "go"), code) {
			t.Errorf("document missing Go block:\n%s", code)
		}
		_, want, _ := strings.Cut(rest, "// Output:\n\t// ")
		want, _, _ = strings.Cut(want, "\n")
		if want != outputs[name] {
			t.Errorf("%s: example says %q, code prints %q", name, want, outputs[name])
		}
		_, shown, ok := strings.Cut(doc, "<!-- expected output of "+name+" -->\n")
		if !ok || !strings.Contains(shown, "```output\n"+want+"\n```") {
			t.Errorf("document missing output %q", want)
		}
	}
}
