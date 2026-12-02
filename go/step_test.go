package ode

import (
	"math"
	"testing"
)

func testTableau[T Float](name string) Tableau[T] {
	if name == "bs23" {
		return NewTableau[T](name, [][]float64{{0, 0, 0, 0}, {0.5, 0, 0, 0}, {0, 0.75, 0, 0}, {2. / 9, 1. / 3, 4. / 9, 0}}, []float64{2. / 9, 1. / 3, 4. / 9, 0}, []float64{-5. / 72, 1. / 12, 1. / 9, -1. / 8}, []float64{0, 0.5, 0.75, 1}, 3, 2, true)
	}
	tab := map[string]tableau{"dopri5": dopri5, "rkf45": rkf45, "cash_karp": cashKarp}[name]
	a := make([][]float64, tab.stages)
	for i := range a {
		a[i] = tab.a[i][:tab.stages]
	}
	return NewTableau[T](name, a, tab.b[:tab.stages], tab.e[:tab.stages], tab.c[:tab.stages], 5, 4, tab.fsal)
}

// Given invalid arguments, when Step runs, then errors.As identifies the first input.
func TestStepInputs(t *testing.T) {
	tab := testTableau[float64]("bs23")
	for i, name := range []string{"t", "h", "y", "k", "y_new", "err"} {
		v := make([]float64, 9)
		v[0], v[1] = math.NaN(), math.NaN()
		clear(v[:i])
		y, k, out, estimate := v[2:2], v[3:3], v[7:7], v[8:8]
		if i > 2 {
			y = v[2:3]
		}
		if i > 3 {
			k = v[3:7]
		}
		if i > 4 {
			out = v[7:8]
		}
		e := Step(&tab, func(_ float64, _, _ []float64) { t.Fatal("unexpected RHS") }, v[0], v[1], y, k, out, estimate)
		part3Check(t, replayError("InvalidInput:"+name, e), name, e)
	}
}
