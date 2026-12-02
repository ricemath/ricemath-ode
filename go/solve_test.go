package ode

import (
	"testing"
)

// Given generated solve rows, when the adaptive drivers run, then routes O, X and P pass.
func TestSolveReplay(t *testing.T) { solveReplay[float64](t); solveReplay[float32](t) }

func solveReplay[T Float](t *testing.T) {
	for _, method := range []string{"bs23", "dopri5", "rkf45", "cash_karp"} {
		functions := []string{"solve"}
		if method == "bs23" {
			functions = append(functions, "solve_with")
		}
		for _, function := range functions {
			tab := testTableau[T](method)
			r := replay(t, function, method, func(c replayCase) (replayOutcome[T], error) {
				y := optionProblem[T](c["problem"])
				if c["variant"] == "empty_y" {
					y = nil
				}
				size := WorkLen(tab.Stages(), len(y))
				if c["variant"] == "short_work" {
					size--
				}
				o := replayOptionsFor[T](c)
				if c["extra"] != "-" {
					o.MaxSteps = uint32(c.num("extra"))
				}
				f := func(time T, y, dy []T) { optionRHS(c["problem"], time, y, dy) }
				var s Stats
				var e error
				var seen uint32
				if function == "solve_with" {
					s, e = SolveWith(&tab, f, T(c.num("t0")), T(c.num("t1")), y, &o, make([]T, size), func(_ *Accepted[T]) bool { seen++; return false })
					if e == nil {
						part3Check(t, seen == s.Accepted, seen, s)
					}
				} else {
					s, e = Solve(&tab, f, T(c.num("t0")), T(c.num("t1")), y, &o, make([]T, size))
				}
				part3Check(t, s.Steps == s.Accepted+s.Rejected, s)
				return replayOutcome[T]{Values: y, Steps: &s.Steps}, e
			})

			t.Logf("%s %s f32=%v: %+v", function, method, is32[T](), r)
		}
	}
}
