package ode_test

import (
	"errors"
	"fmt"
	"math"

	ode "github.com/ricemath/ricemath-ode-rust/go"
)

func exampleBS23() ode.Tableau[float64] {
	return ode.NewTableau[float64]("bs23",
		[][]float64{{0, 0, 0, 0}, {0.5, 0, 0, 0}, {0, 0.75, 0, 0}, {2. / 9, 1. / 3, 4. / 9, 0}},
		[]float64{2. / 9, 1. / 3, 4. / 9, 0},
		[]float64{-5. / 72, 1. / 12, 1. / 9, -1. / 8},
		[]float64{0, 0.5, 0.75, 1}, 3, 2, true)
}

func exampleDecay(_ float64, y, dy []float64) { dy[0] = -y[0] }

func ExampleErrorNorm() {
	// docs:start
	norm := ode.ErrorNorm(
		[]float64{1e-7, -3e-8}, []float64{1, 2}, []float64{1.1, 1.9}, 1e-6, 1e-3)
	fmt.Printf("error norm: %.10g\n", norm)
	// docs:end

	// Output:
	// error norm: 6.509313385e-05
}

func ExampleStep() {
	tab := exampleBS23()
	y, next, estimate := []float64{1}, make([]float64, 1), make([]float64, 1)
	k := make([]float64, tab.Stages())
	exampleDecay(0, y, k[:1])
	if err := ode.Step(&tab, exampleDecay, 0, 0.001, y, k, next, estimate); err != nil {
		fmt.Printf("step: %v\n", err)
		return
	}
	fmt.Printf("step: y=%.10g error=%.10g\n", next[0], estimate[0])
	// Output:
	// step: y=0.9990004998 error=2.081250002e-11
}

func ExampleSolveEvent() {
	tab := exampleBS23()
	y := []float64{1, 0}
	o := ode.Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
	f := func(_ float64, y, dy []float64) { dy[0], dy[1] = y[1], -y[0] }
	g := func(_ float64, y []float64) float64 { return y[0] }
	event, err := ode.SolveEvent(&tab, f, g, 0, 5, y, &o,
		make([]float64, ode.WorkLen(tab.Stages(), len(y))+len(y)))
	if err != nil {
		fmt.Printf("event: %v\n", err)
		return
	}
	fmt.Printf("event: found=%t t=%.10g\n", event.Found, event.T)
	// Output:
	// event: found=true t=1.570498632
}

// ExampleLuFactor uses the first lu_solve row: cases.tsv has no standalone lu_factor row.
func ExampleLuFactor() {
	a := []float64{4}
	pivots := make([]int, 1)
	if err := ode.LuFactor(a, 1, pivots); err != nil {
		fmt.Printf("factor: %v\n", err)
		return
	}
	fmt.Printf("factor: %.10g pivots=%v\n", a[0], pivots)
	// Output:
	// factor: 4 pivots=[0]
}

func Example_errors() {
	// docs:start
	tab := exampleBS23()
	o := ode.Options[float64]{Rtol: -1, Atol: 1e-9, MaxStep: math.Inf(1), MaxSteps: 100000}
	_, err := ode.Solve(&tab, exampleDecay, 0, 1, []float64{1}, &o,
		make([]float64, ode.WorkLen(tab.Stages(), 1)))
	fmt.Printf("invalid input: %t\n", errors.Is(err, ode.ErrInvalidInput))
	var input *ode.InvalidInputError
	if errors.As(err, &input) {
		fmt.Printf("field: %s; reason: %s\n", input.Name, input.Reason)
	}
	// docs:end

	// Output:
	// invalid input: true
	// field: rtol; reason: must be finite and at least 0
}
