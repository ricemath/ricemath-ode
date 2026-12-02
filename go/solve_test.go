package ode

import (
	"errors"
	"math"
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
			want := 41
			if is32[T]() {
				want = 30
			}
			errorRows := 7
			if function == "solve_with" {
				want = 9
				if is32[T]() {
					want = 6
				}
				errorRows = 0
			}
			part3Check(t, r.Rows == want && r.ErrorRows == errorRows, r)
			t.Logf("%s %s f32=%v: %+v", function, method, is32[T](), r)
		}
	}
}

// Given bounded oscillator steps, when observed, then every accepted step is adjacent and counted.
func TestSolveWithObserverSeesEveryStep(t *testing.T) {
	tab := testTableau[float64]("bs23")
	o := Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: 0.25, MaxSteps: 100000}
	y := []float64{1, 0}
	last := 0.
	var seen uint32
	s, e := SolveWith(&tab, func(time float64, y, dy []float64) { optionRHS("oscillator", time, y, dy) }, 0, 3, y, &o, make([]float64, WorkLen(4, 2)), func(a *Accepted[float64]) bool {
		part3Check(t, a.T0 == last && a.T1-a.T0 <= 0.25*(1+4*epsilon[float64]()) && len(a.Y0) == 2 && len(a.F1) == 2, a)
		last = a.T1
		seen++
		return false
	})
	part3Check(t, e == nil && last == 3 && s.Accepted == seen && seen >= 12 && math.Abs(y[0]-math.Cos(3)) < 1e-2, s, e)
}

func TestSolveFactorsAndWorkLen(t *testing.T) {
	part3Check(t, grow(0., -0.5, false) == 10 && grow(0., -0.5, true) == 1 && grow(1e-12, -0.5, false) == 10, "grow")
	part3Check(t, shrink(math.NaN(), -0.5) == 0.2 && shrink(1e6, -0.5) == 0.2 && shrink(float32(2), -0.5) < 0.9, "shrink")
	big := int(^uint(0) >> 1)
	part3Check(t, WorkLen(4, 2) == 12 && WorkLen(big, 2) == big && WorkLen(4, big) == big && WorkLen(4, 0) == 0, "work length")
}

func TestSolveInputErrorsAndStops(t *testing.T) {
	tab := testTableau[float64]("bs23")
	o := Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
	for _, kind := range []string{"tableau", "work", "nonfinite", "tiny", "limit", "zero", "stop"} {
		pair, opts := tab, o
		y, w := []float64{1}, make([]float64, 6)
		f := optionDecay[float64]
		start, end := 0., 10.
		switch kind {
		case "tableau":
			pair.ErrorOrder = 0
		case "work":
			w = w[:5]
		case "nonfinite":
			f = func(_ float64, _, dy []float64) { dy[0] = math.NaN() }
		case "tiny":
			start = 1
			opts.FirstStep = 1e-300
			opts.MaxStep = 1e-300
		case "limit":
			opts.MaxSteps = 1
		case "zero":
			end = 0
		}
		var count uint32
		s, e := SolveWith(&pair, f, start, end, y, &opts, w, func(a *Accepted[float64]) bool { count++; return kind == "stop" && a.T1 >= 1 })
		checkSolveStop(t, kind, start, y[0], count, s, e)
	}
}

func checkSolveStop(t *testing.T, kind string, start, value float64, count uint32, s Stats, e error) {
	switch kind {
	case "tableau", "work":
		var input *InvalidInputError
		part3Check(t, errors.As(e, &input) && input.Name == kind, e)
	case "nonfinite":
		var fault *NonFiniteValueError[float64]
		part3Check(t, errors.As(e, &fault) && fault.T == start, e)
	case "tiny":
		var fault *StepSizeTooSmallError[float64]
		part3Check(t, errors.As(e, &fault) && fault.T == start, e)
	case "limit":
		part3Check(t, errors.Is(e, ErrTooManySteps), e)
	case "zero":
		part3Check(t, e == nil && s == (Stats{}) && value == 1, s, e)
	case "stop":
		part3Check(t, e == nil && s.Accepted == count && value < math.Exp(-1), s, e)
	}
}
