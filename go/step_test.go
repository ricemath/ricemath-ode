package ode

import (
	"errors"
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
	return NewTableau[T](name, a, tab.b[:tab.stages], tab.e[:tab.stages], tab.c[:tab.stages], uint32(tab.order), uint32(tab.errorOrder), tab.fsal)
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
		var input *InvalidInputError
		part3Check(t, errors.As(e, &input) && input.Name == c.name, c.name, e)
	}
}
func optionDecay[T Float](_ T, y, dy []T) {
	for i := range dy {
		dy[i] = -y[i]
	}
}

// Given halved steps, when BS23 integrates decay, then local and estimated orders are four and three.
func TestStepLocalErrorOrder(t *testing.T) {
	tab := testTableau[float64]("bs23")
	run := func(h float64) (float64, float64) {
		out, e, k := []float64{0, 17}, []float64{0, 19}, []float64{-1, 0, 0, 0, 23}
		err := Step(&tab, optionDecay[float64], 0, h, []float64{1}, k, out, e)
		part3Check(t, err == nil && out[1] == 17 && e[1] == 19 && k[4] == 23, err)
		return math.Abs(out[0] - math.Exp(-h)), math.Abs(e[0])
	}
	a, ea := run(0.02)
	b, eb := run(0.01)
	part3Check(t, math.Abs(math.Log2(a/b)-4) < 0.2 && math.Abs(math.Log2(ea/eb)-3) < 0.2, a, b, ea, eb)
}
