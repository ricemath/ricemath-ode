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

// WorkLen returns (stages+2)*n scalar work entries, saturating at the largest int.
// Counts are nonnegative and dimensionless; negative counts return zero, with no errors.
func WorkLen(stages, n int) int {
	if stages < 0 || n < 0 {
		return 0
	}
	largest := int(^uint(0) >> 1)
	return saturatedProduct(stages+min(2, largest-stages), n)
}

func grow[T Float](en, expo T, rejected bool) T {
	fac := T(10)
	if en != 0 {
		fac = fmin(T(10), fmax(T(0.2), T(T(0.9)*powf(en, expo))))
	}
	if rejected {
		return fmin(fac, T(1))
	}
	return fac
}

func shrink[T Float](en, expo T) T {
	if !isFinite(en) {
		return T(0.2)
	}
	return fmax(T(0.2), T(T(0.9)*powf(en, expo)))
}

func finiteState[T Float](y []T) bool {
	for _, v := range y {
		if !isFinite(v) {
			return false
		}
	}
	return true
}
func addCalls(a, b uint32) uint32 { return a + min(b, ^uint32(0)-a) }

// Solve integrates y'=f(t,y) from t0 to t1, updating y in state units.
// Times and steps use time units; RMS control uses Atol+Rtol*max(abs(y),abs(yNew)).
// Errors and argument checks are those of SolveWith; the observer never stops.
func Solve[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, y []T, o *Options[T], work []T) (Stats, error) {
	return SolveWith(tab, f, t0, t1, y, o, work, func(_ *Accepted[T]) bool { return false })
}

type adaptive[T Float] struct {
	tab                 *Tableau[T]
	f                   func(T, []T, []T)
	observe             func(*Accepted[T]) bool
	o                   *Options[T]
	y, k, next, scratch []T
	t, end, h, expo     T
	stats               Stats
	rejected            bool
}

// SolveWith integrates y'=f(t,y), observing each accepted step; true stops at its end.
// Accepts RMS<=1; next h uses clamp(0.9*RMS^(-1/(q+1)),0.2,10), with q=StepOrder.
// Times have time units; y has state units. Observed slices are valid only during the call.
// InvalidInputError checks tableau error estimate, finite t0/t1, y, options, then work.
// NonFiniteValueError rejects the initial RHS; TooManyStepsError and StepSizeTooSmallError stop retries.
func SolveWith[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, y []T, o *Options[T], work []T, observe func(*Accepted[T]) bool) (Stats, error) {
	if tab.ErrorOrder == 0 {
		return Stats{}, &InvalidInputError{Name: "tableau", Reason: "has no error estimate"}
	}
	if e := firstError(checkFinite("t0", t0), checkFinite("t1", t1), checkState(y), o.Validate()); e != nil {
		return Stats{}, e
	}
	n := len(y)
	if e := checkLen("work", work, WorkLen(tab.Stages(), n)); e != nil {
		return Stats{}, e
	}
	if t0 == t1 {
		return Stats{}, nil
	}
	k, tail := work[:tab.Stages()*n], work[tab.Stages()*n:]
	f(t0, y, k[:n])
	if !finiteState(k[:n]) {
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
	driver := adaptive[T]{tab: tab, f: f, observe: observe, o: o, y: y, k: k, next: tail[:n], scratch: tail[n : 2*n], t: t0, end: t1, h: fmin(h, o.MaxStep), expo: -(T(1) / fromU32[T](q+min(1, ^uint32(0)-q))), stats: stats}
	return driver.run()
}

func (d *adaptive[T]) run() (Stats, error) {
	n := len(d.y)
	var calls uint32
	for range d.tab.B {
		calls = addCalls(calls, 1)
	}
	calls -= min(calls, 1)
	for {
		if d.stats.Steps >= d.o.MaxSteps {
			return d.stats, &TooManyStepsError[T]{T: d.t}
		}
		if d.h <= T(T(16*epsilon[T]())*abs(d.t)) {
			return d.stats, &StepSizeTooSmallError[T]{T: d.t, H: d.h}
		}
		last := d.h >= abs(d.end-d.t)
		nextTime := d.t + d.h
		if d.end < d.t {
			nextTime = d.t - d.h
		}
		if last {
			nextTime = d.end
		}
		hs := nextTime - d.t
		if e := Step(d.tab, d.f, d.t, hs, d.y, d.k, d.next, d.scratch); e != nil {
			return d.stats, e
		}
		d.stats.Evaluations = addCalls(d.stats.Evaluations, calls)
		d.stats.Steps++
		en := ErrorNorm(d.scratch, d.y, d.next, d.o.Atol, d.o.Rtol)
		if en <= 1 && finiteState(d.next) {
			d.stats.Accepted++
			if d.tab.Fsal {
				copy(d.scratch, d.k[len(d.k)-n:])
			} else {
				d.f(nextTime, d.next, d.scratch)
				d.stats.Evaluations = addCalls(d.stats.Evaluations, 1)
			}
			stop := d.observe(&Accepted[T]{T0: d.t, T1: nextTime, Y0: d.y, Y1: d.next, F0: d.k[:n], F1: d.scratch})
			copy(d.y, d.next)
			copy(d.k[:n], d.scratch)
			d.t = nextTime
			if stop || last {
				return d.stats, nil
			}
			d.h = fmin(T(abs(hs)*grow(en, d.expo, d.rejected)), d.o.MaxStep)
			d.rejected = false
		} else {
			d.stats.Rejected++
			d.h = abs(hs) * shrink(en, d.expo)
			d.rejected = true
		}
	}
}
