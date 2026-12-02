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
	for _, c := range []struct {
		time, h             float64
		y, k, out, estimate []float64
		name                string
	}{
		{math.NaN(), math.NaN(), nil, nil, nil, nil, "t"},
		{0, math.NaN(), nil, nil, nil, nil, "h"},
		{0, 0.5, nil, nil, nil, nil, "y"},
		{0, 0.5, []float64{1}, make([]float64, 3), nil, nil, "k"},
		{0, 0.5, []float64{1}, make([]float64, 4), nil, nil, "y_new"},
		{0, 0.5, []float64{1}, make([]float64, 4), []float64{0}, nil, "err"},
	} {
		e := Step(&tab, optionDecay[float64], c.time, c.h, c.y, c.k, c.out, c.estimate)
		part3Check(t, replayError("InvalidInput:"+c.name, e), c.name, e)
	}
}
