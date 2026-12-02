package ode

import "testing"

// fixedTableau supplies coefficients already published in src/fixed.rs; their Go API belongs to another row.
func fixedTableau[T Float](name string) Tableau[T] {
	switch name {
	case "euler":
		return NewTableau[T](name, [][]float64{{0}}, []float64{1}, []float64{0}, []float64{0}, 1, 0, false)
	case "heun":
		return NewTableau[T](name, [][]float64{{0, 0}, {1, 0}}, []float64{0.5, 0.5}, []float64{0, 0}, []float64{0, 1}, 2, 0, false)
	case "rk38":
		return NewTableau[T](name, [][]float64{{0, 0, 0, 0}, {1. / 3, 0, 0, 0}, {-1. / 3, 1, 0, 0}, {1, -1, 1, 0}}, []float64{1. / 8, 3. / 8, 3. / 8, 1. / 8}, []float64{0, 0, 0, 0}, []float64{0, 1. / 3, 2. / 3, 1}, 4, 0, false)
	case "rk4":
		return NewTableau[T](name, [][]float64{{0, 0, 0, 0}, {0.5, 0, 0, 0}, {0, 0.5, 0, 0}, {0, 0, 1, 0}}, []float64{1. / 6, 1. / 3, 1. / 3, 1. / 6}, []float64{0, 0, 0, 0}, []float64{0, 0.5, 0.5, 1}, 4, 0, false)
	default:
		return testTableau[T](name)
	}
}

func fixedCase[T Float](t *testing.T, c replayCase) (replayOutcome[T], error) {
	tab, y := fixedTableau[T](c["method"]), optionProblem[T](c["problem"])
	calls := uint32(0)
	f := func(time T, y, dy []T) { calls++; optionRHS(c["problem"], time, y, dy) }
	if c["function"] == "solve_fixed" {
		size := WorkLen(tab.Stages(), len(y))
		if c["variant"] == "short_work" {
			size--
		}
		s, e := SolveFixed(&tab, f, T(c.num("t0")), T(c.num("t1")), uint32(c.num("extra")), y, make([]T, size))
		if e == nil {
			part3Check(t, s.Evaluations == calls && s.Accepted == s.Steps && s.Rejected == 0, c, s, calls)
		}
		return replayOutcome[T]{Values: y, Steps: &s.Steps}, e
	}
	if c["problem"] == "logistic" {
		y[0] = 0.25
	}
	estimate, w := make([]T, len(y)), make([]T, RichardsonWorkLen(tab.Stages(), len(y)))
	steps := uint32(c.num("steps"))
	if c["kind"] == "error" {
		map[string]func(){"steps": func() { steps = ^uint32(0) }, "tableau": func() { tab.Order = 0 }, "err": func() { estimate = nil }, "work": func() { w = w[:len(w)-1] }}[c["o"]]()
	}
	s, e := SolveFixedRichardson(&tab, f, 0, 1, steps, y, estimate, w)
	if c["kind"] == "error" {
		part3Check(t, calls == 0, c, calls)
	} else {
		part3Check(t, s == (Stats{Steps: 3 * steps, Accepted: 3 * steps, Evaluations: calls}) && int(calls) == 3*int(steps)*tab.Stages(), c, s, e)
	}
	if c["kind"] == "err" {
		y = estimate
	}
	return replayOutcome[T]{Values: y}, e
}

func TestRichardsonWorkLen(t *testing.T) {
	largest := int(^uint(0) >> 1)
	for _, c := range []struct{ stages, n, want int }{{4, 1, 8}, {4, 0, 0}, {4, largest, largest}, {largest, 2, largest}, {-1, 2, 0}, {4, -1, 0}} {
		part3Check(t, RichardsonWorkLen(c.stages, c.n) == c.want, c)
	}
}
