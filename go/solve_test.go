package ode

import "testing"

// Given generated cases, when Step and the adaptive drivers run, then all O/X/P bounds and errors pass.
func TestStepSolveDenseReplay(t *testing.T) { driversReplay[float64](t); driversReplay[float32](t) }

func driversReplay[T Float](t *testing.T) {
	for _, method := range []string{"bs23", "dopri5", "rkf45", "cash_karp"} {
		for _, function := range []string{"step", "solve", "solve_with", "solve_dense"} {
			if function == "solve_with" && method != "bs23" || function == "solve_dense" && method != "bs23" && method != "dopri5" {
				continue
			}
			tab := testTableau[T](method)
			r := replay(t, function, method, func(c replayCase) (replayOutcome[T], error) { return driverCase[T](t, &tab, c) })
			t.Logf("%s %s f32=%v: %+v", function, method, is32[T](), r)
		}
	}
}

func driverCase[T Float](t *testing.T, tab *Tableau[T], c replayCase) (replayOutcome[T], error) {
	y := optionProblem[T](c["problem"])
	if c["variant"] == "empty_y" {
		y = nil
	}
	n, size := len(y), WorkLen(tab.Stages(), len(y))
	if c["variant"] == "short_work" {
		size--
	}
	work, out, estimate := make([]T, size), make([]T, n), make([]T, n)
	o := replayOptionsFor[T](c)
	start, end := T(c.num("t0")), T(c.num("t1"))
	f := func(time T, y, dy []T) { optionRHS(c["problem"], time, y, dy) }
	var s Stats
	var e error
	switch c["function"] {
	case "step":
		f(start, y, work[:n])
		e = Step(tab, f, start, end-start, y, work, out, estimate)
		if c["variant"] == "err" {
			out = estimate
		}
		return replayOutcome[T]{Values: out}, e
	case "solve_dense":
		times := replayList[T](c)
		if c["error"] == "-" {
			times = []T{T(c.num("extra")), end}
		}
		size = n * len(times)
		if c["variant"] == "short_y_out" {
			size--
		}
		out = make([]T, size)
		s, e = SolveDense(tab, f, start, y, times, out, &o, work)
		if e != nil {
			return replayOutcome[T]{}, e
		}
		y = out[:n]
	default:
		if c["extra"] != "-" {
			o.MaxSteps = uint32(c.num("extra"))
		}
		if c["function"] == "solve" {
			s, e = Solve(tab, f, start, end, y, &o, work)
		} else {
			var seen uint32
			s, e = SolveWith(tab, f, start, end, y, &o, work, func(_ *Accepted[T]) bool { seen++; return false })
			part3Check(t, e != nil || seen == s.Accepted, seen, s)
		}
	}
	part3Check(t, s.Steps == s.Accepted+s.Rejected, s)
	return replayOutcome[T]{Values: y, Steps: &s.Steps}, e
}
