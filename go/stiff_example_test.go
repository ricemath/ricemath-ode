package ode_test

import (
	"fmt"
	"math"

	"ricemath.com/ode"
)

func ExampleRadau5() {
	// docs:start
	y := []float64{1}
	o := ode.Options[float64]{Rtol: 1e-10, Atol: 1e-12, MaxStep: math.Inf(1), MaxSteps: 100000}
	work := make([]float64, ode.Radau5WorkLen(len(y)))
	pivots := make([]int, 3*len(y))
	f := func(_ float64, y, dy []float64) { dy[0] = -y[0] }
	jac := func(_ float64, _, j []float64) { j[0] = -1 }
	_, err := ode.Radau5(f, jac, 0, 1, y, &o, work, pivots)
	fmt.Printf("y(1) = %.8f, error: %v\n", y[0], err)
	// docs:end
	// Output:
	// y(1) = 0.36787944, error: <nil>
}

func ExampleBdf() {
	// docs:start
	y := []float64{1}
	o := ode.Options[float64]{Rtol: 1e-9, Atol: 1e-12, MaxStep: math.Inf(1), MaxSteps: 100000}
	work := make([]float64, ode.BdfWorkLen(len(y)))
	pivots := make([]int, len(y))
	f := func(_ float64, y, dy []float64) { dy[0] = -y[0] }
	jac := func(_ float64, _, j []float64) { j[0] = -1 }
	_, err := ode.Bdf(f, jac, 0, 1, y, &o, work, pivots)
	fmt.Printf("y(1) = %.6f, error: %v\n", y[0], err)
	// docs:end
	// Output:
	// y(1) = 0.367879, error: <nil>
}
