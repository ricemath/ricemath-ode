package ode_test

import (
	"fmt"
	"math"

	ode "ricemath.com/ode"
)

func ExampleDae() {
	// y1' = -y1 and 0 = y2 - 2*y1, so y1(1) = exp(-1) and y2(1) = 2*exp(-1).
	y, yp := []float64{1, 2}, []float64{-1, -2}
	o := ode.Options[float64]{Rtol: 1e-9, Atol: 1e-12, MaxStep: math.Inf(1), MaxSteps: 100000}
	res := func(_ float64, y, yp, f []float64) { f[0], f[1] = yp[0]+y[0], y[1]-2*y[0] }
	jac := func(_ float64, _, _ []float64, c float64, j []float64) { copy(j, []float64{1 + c, 0, -2, 1}) }
	_, err := ode.Dae(res, jac, 0, 1, y, yp, &o, make([]float64, ode.DaeWorkLen(2)), make([]int, 2))
	fmt.Printf("y(1) = %.6f %.6f, error: %v\n", y[0], y[1], err)
	// Output: y(1) = 0.367879 0.735759, error: <nil>
}
