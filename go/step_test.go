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

// Given generated step rows, when Step runs, then both precisions meet route O bounds.
func TestStepReplay(t *testing.T) { stepReplay[float64](t); stepReplay[float32](t) }

func stepReplay[T Float](t *testing.T) {
	for _, method := range []string{"bs23", "dopri5", "rkf45", "cash_karp"} {
		tab := testTableau[T](method)
		r := replay(t, "step", method, func(c replayCase) (replayOutcome[T], error) {
			y := optionProblem[T](c["problem"])
			n := len(y)
			k, out, estimate := make([]T, tab.Stages()*n), make([]T, n), make([]T, n)
			f := func(time T, y, dy []T) { optionRHS(c["problem"], time, y, dy) }
			start := T(c.num("t0"))
			f(start, y, k[:n])
			e := Step(&tab, f, start, T(c.num("t1"))-start, y, k, out, estimate)
			if c["variant"] == "err" {
				out = estimate
			}
			return replayOutcome[T]{Values: out}, e
		})
		part3Check(t, r.Rows == 88, r)
		t.Logf("Step %s f32=%v: %+v", method, is32[T](), r)
	}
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

func optionDecay[T Float](_ T, y, dy []T) {
	for i := range dy {
		dy[i] = -y[i]
	}
}
