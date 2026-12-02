package ode

func firstError(errors ...error) error {
	for _, e := range errors {
		if e != nil {
			return e
		}
	}
	return nil
}

func saturatedProduct(a, b int) int {
	largest := int(^uint(0) >> 1)
	if a > 0 && b > largest/a {
		return largest
	}
	return a * b
}

// WorkLen returns (stages+2)*n dimensionless scalar entries, saturating at max int; negative counts give zero, without errors.
func WorkLen(stages, n int) int {
	if stages < 0 || n < 0 {
		return 0
	}
	largest := int(^uint(0) >> 1)
	return saturatedProduct(stages+min(2, largest-stages), n)
}

func shrink[T Float](en, expo T) T {
	if !isFinite(en) {
		return T(0.2)
	}
	return fmax(T(0.2), T(T(0.9)*powf(en, expo)))
}
func addCalls(a, b uint32) uint32 { return a + min(b, ^uint32(0)-a) }

// Solve integrates y'=f(t,y) over time t0..t1, updating state y with RMS control; errors are those of SolveWith.
func Solve[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, y []T, o *Options[T], work []T) (Stats, error) {
	return SolveWith(tab, f, t0, t1, y, o, work, func(_ *Accepted[T]) bool { return false })
}

// SolveWith integrates y'=f(t,y) in state/time units; observer true stops at the accepted endpoint.
// Accepts RMS<=1; h scales by clamp(0.9*RMS^(-1/(q+1)),0.2,10), capped at 1 after rejection.
// InvalidInputError checks tableau, t0/t1, y, options, work; NonFiniteValueError checks the initial RHS.
// TooManyStepsError and StepSizeTooSmallError stop retries. Observed slices last only during the callback.
func SolveWith[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, y []T, o *Options[T], work []T, observe func(*Accepted[T]) bool) (Stats, error) {
	if tab.ErrorOrder == 0 {
		return Stats{}, &InvalidInputError{Name: "tableau", Reason: "has no error estimate"}
	}
	if e := firstError(checkFinite("t0", t0), checkFinite("t1", t1), checkState(y), o.Validate(), checkLen("work", work, WorkLen(tab.Stages(), len(y)))); e != nil {
		return Stats{}, e
	}
	n := len(y)
	if t0 == t1 {
		return Stats{}, nil
	}
	k, tail := work[:tab.Stages()*n], work[tab.Stages()*n:]
	f(t0, y, k[:n])
	if checkState(k[:n]) != nil {
		return Stats{}, &NonFiniteValueError[T]{T: t0}
	}
	h := o.FirstStep
	stats := Stats{Evaluations: 1}
	if h == 0 {
		var e error
		h, e = InitialStep(f, t0, t1, y, k[:n], tab.StepOrder(), o, tail)
		if e != nil {
			return Stats{}, e
		}
		stats.Evaluations++
	}
	q := tab.StepOrder()
	return runAdaptive(tab, f, observe, o, y, k, tail[:n], tail[n:2*n], t0, t1, fmin(h, o.MaxStep), -(T(1) / fromU32[T](q+min(1, ^uint32(0)-q))), stats)
}

func runAdaptive[T Float](tab *Tableau[T], f func(T, []T, []T), observe func(*Accepted[T]) bool, o *Options[T], y, k, next, scratch []T, t, end, h, expo T, stats Stats) (Stats, error) {
	rejected := false
	n := len(y)
	var calls uint32
	for range tab.B[1:] {
		calls = addCalls(calls, 1)
	}
	for {
		if stats.Steps >= o.MaxSteps {
			return stats, &TooManyStepsError[T]{T: t}
		}
		if h <= T(T(16*epsilon[T]())*abs(t)) {
			return stats, &StepSizeTooSmallError[T]{T: t, H: h}
		}
		last := h >= abs(end-t)
		nextTime := t + h
		if end < t {
			nextTime = t - h
		}
		if last {
			nextTime = end
		}
		hs := nextTime - t
		if e := Step(tab, f, t, hs, y, k, next, scratch); e != nil {
			return stats, e
		}
		stats.Evaluations = addCalls(stats.Evaluations, calls)
		stats.Steps++
		en := ErrorNorm(scratch, y, next, o.Atol, o.Rtol)
		if en <= 1 && checkState(next) == nil {
			stats.Accepted++
			if tab.Fsal {
				copy(scratch, k[len(k)-n:])
			} else {
				f(nextTime, next, scratch)
				stats.Evaluations = addCalls(stats.Evaluations, 1)
			}
			stop := observe(&Accepted[T]{T0: t, T1: nextTime, Y0: y, Y1: next, F0: k[:n], F1: scratch})
			copy(y, next)
			copy(k[:n], scratch)
			t = nextTime
			if stop || last {
				return stats, nil
			}
			fac := fmin(T(10), shrink(en, expo))
			if rejected {
				fac = fmin(fac, T(1))
			}
			h = fmin(T(abs(hs)*fac), o.MaxStep)
			rejected = false
		} else {
			stats.Rejected++
			h = abs(hs) * shrink(en, expo)
			rejected = true
		}
	}
}
