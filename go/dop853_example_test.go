package ode_test

import (
	"fmt"
	"math"

	"ricemath.com/ode"
)

func ExampleDop853Solve() {
	// docs:start
	y := []float64{1}
	o := ode.Options[float64]{Rtol: 1e-12, Atol: 1e-14, MaxStep: math.Inf(1), MaxSteps: 100000}
	work := make([]float64, ode.Dop853WorkLen(len(y)))
	f := func(_ float64, y, dy []float64) { dy[0] = -y[0] }
	_, err := ode.Dop853Solve(f, 0, 1, y, &o, work)
	fmt.Printf("y(1) = %.10f, error: %v\n", y[0], err)
	// docs:end
	// Output:
	// y(1) = 0.3678794412, error: <nil>
}
