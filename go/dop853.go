package ode

// The explicit Runge-Kutta method DOP853 (order 8, error estimate from an order 5 and an order 3
// method, dense output of order 7). This is a native Go port of src/dop853.rs and
// src/dop853_solve.rs. Coefficients are in dop853_coeffs.go.

const (
	dop853Kept         = 13 // stages that a step keeps (12 stages and the first-same-as-last stage)
	dop853All          = 16 // stages of the dense output (3 more)
	dop853Dense        = 7  // dense vectors
	dop853ExpoOrder    = 7
	dop853Bisections   = 200
	dop853FacMin       = 0.2
	dop853FacMax       = 10.0
	dop853Safety       = 0.9
	dop853WorkPerState = dop853All + 3 + dop853Dense
)

// Dop853WorkLen returns 26*n values of work memory for a state of n values (saturating at max
// int; a negative n gives zero). Use it to size the work slice of every Dop853 driver.
func Dop853WorkLen(n int) int {
	if n < 0 {
		return 0
	}
	return saturatedProduct(dop853WorkPerState, n)
}

func dop853Advance[T Float](y []T, h T, target []T) {
	for m := range target {
		target[m] = y[m] + T(h*target[m])
	}
}

// Dop853Step makes one step of size h with DOP853. On entry k[:n] holds f(t,y). It writes the
// stages 1 to 12 into k (stage j at k[j*n:(j+1)*n]), the order 8 state yNew, and h-scaled error
// vectors err5 and err3. It calls f 12 times; the last stage is the first stage of the next step.
// h has time units, y and the errors have state units. InvalidInputError checks t, h, y (empty),
// then k (13*n values), y_new, err5 and err3 (n values each), in that order.
func Dop853Step[T Float](f func(T, []T, []T), t, h T, y, k, yNew, err5, err3 []T) error {
	if e := firstError(checkFinite("t", t), checkFinite("h", h)); e != nil {
		return e
	}
	n := len(y)
	if n == 0 {
		return &InvalidInputError{Name: "y", Reason: "must hold at least one value"}
	}
	if e := firstError(checkLen("k", k, saturatedProduct(dop853Kept, n)), checkLen("y_new", yNew, n), checkLen("err5", err5, n), checkLen("err3", err3, n)); e != nil {
		return e
	}
	k, yNew, err5, err3 = k[:dop853Kept*n], yNew[:n], err5[:n], err3[:n]
	for i := 1; i < dop853Kept-1; i++ {
		combine(dop853A[i][:], k[:i*n], n, yNew)
		dop853Advance(y, h, yNew)
		f(t+T(T(dop853C[i])*h), yNew, k[i*n:(i+1)*n])
	}
	last := dop853Kept - 1
	combine(dop853A[last][:], k[:last*n], n, yNew)
	dop853Advance(y, h, yNew)
	f(t+h, yNew, k[last*n:])
	combine(dop853E5[:], k, n, err5)
	combine(dop853E3[:], k, n, err3)
	for m := range err5 {
		err5[m] = h * err5[m]
		err3[m] = h * err3[m]
	}
	return nil
}

// Dop853ErrorNorm returns e5/sqrt((e5+0.01*e3)*n) with e5 and e3 the sums of squares of
// err5_i/sc_i and err3_i/sc_i, and sc_i = atol+rtol*max(|y0_i|,|y1_i|); zero when the
// denominator is zero or err5 is empty. A step is accepted when the result is at most 1.
// atol has state units and rtol has none. It returns no error.
func Dop853ErrorNorm[T Float](err5, err3, y0, y1 []T, atol, rtol T) T {
	if len(err5) == 0 {
		return 0
	}
	var e5, e3 T
	for i := range err5 {
		sc := atol + T(rtol*fmax(abs(y0[i]), abs(y1[i])))
		ra, rb := err5[i]/sc, err3[i]/sc
		e5 += T(ra * ra)
		e3 += T(rb * rb)
	}
	denom := e5 + T(T(0.01)*e3)
	if denom <= 0 {
		return 0
	}
	return e5 / sqrt(T(denom*fromLen[T](len(err5))))
}

// Dop853DensePrepare computes the dense output of order 7 for the step that Dop853Step made. It
// calls f 3 times (stages 13 to 15) and writes the 7 dense vectors into rc. k holds 16*n values
// (the first 13 stages from Dop853Step), rc holds 7*n values; h has time units. InvalidInputError
// checks t, h, y (empty), then y_new (n), k (16*n) and rc (7*n).
func Dop853DensePrepare[T Float](f func(T, []T, []T), t, h T, y, yNew, k, rc []T) error {
	if e := firstError(checkFinite("t", t), checkFinite("h", h)); e != nil {
		return e
	}
	n := len(y)
	if n == 0 {
		return &InvalidInputError{Name: "y", Reason: "must hold at least one value"}
	}
	if e := firstError(checkLen("y_new", yNew, n), checkLen("k", k, saturatedProduct(dop853All, n)), checkLen("rc", rc, saturatedProduct(dop853Dense, n))); e != nil {
		return e
	}
	k, rc = k[:dop853All*n], rc[:dop853Dense*n]
	tmp := rc[:n]
	for i := dop853Kept; i < dop853All; i++ {
		combine(dop853A[i][:], k[:i*n], n, tmp)
		dop853Advance(y, h, tmp)
		f(t+T(T(dop853C[i])*h), tmp, k[i*n:(i+1)*n])
	}
	for r := range dop853D {
		out := rc[(3+r)*n : (4+r)*n]
		combine(dop853D[r][:], k, n, out)
		for m := range out {
			out[m] = h * out[m]
		}
	}
	f0, f1 := k[:n], k[(dop853Kept-1)*n:dop853Kept*n]
	ydiff, bspl, third := rc[:n], rc[n:2*n], rc[2*n:3*n]
	for m := range ydiff {
		ydiff[m] = yNew[m] - y[m]
		bspl[m] = T(h*f0[m]) - ydiff[m]
		third[m] = ydiff[m] - T(h*f1[m]) - bspl[m]
	}
	return nil
}

// Dop853DenseEval writes the order 7 dense value at time t inside the step [t0,t0+h] into out
// (len(y0) values): with theta=(t-t0)/h, y0+theta*(r0+(1-theta)*(r1+theta*(r2+...))) where r0 to
// r6 are the vectors of Dop853DensePrepare. It calls no function and returns no error. Outside
// the step the polynomial extrapolates.
func Dop853DenseEval[T Float](t0, h T, y0, rc []T, t T, out []T) {
	n := len(y0)
	theta := (t - t0) / h
	s := 1 - theta
	for m := range min(len(out), n) {
		var acc T
		for i := dop853Dense - 1; i >= 0; i-- {
			w := theta
			if i%2 == 0 {
				w = s
			}
			acc = rc[i*n+m] + T(w*acc)
		}
		out[m] = y0[m] + T(theta*acc)
	}
}

type dop853View[T Float] struct {
	t0, t1 T
	y0, y1 []T
	k, rc  []T
}

func dop853Grow[T Float](en, expo T, rejectedLast bool) T {
	fac := T(dop853FacMax)
	if en != 0 {
		fac = fmin(T(dop853FacMax), fmax(T(dop853FacMin), T(T(dop853Safety)*powf(en, expo))))
	}
	if rejectedLast {
		return fmin(fac, 1)
	}
	return fac
}

func dop853Shrink[T Float](en, expo T) T {
	if !isFinite(en) {
		return T(dop853FacMin)
	}
	return fmax(T(dop853FacMin), T(T(dop853Safety)*powf(en, expo)))
}

// dop853Start calls f at the start and picks the first step (the option, or the start rule).
func dop853Start[T Float](f func(T, []T, []T), t0, t1 T, y, k0 []T, o *Options[T], scratch []T, stats *Stats) (T, error) {
	f(t0, y, k0)
	if checkState(k0) != nil {
		return 0, &NonFiniteValueError[T]{T: t0}
	}
	if h := o.FirstStep; h > 0 {
		return h, nil
	}
	stats.Evaluations++
	return InitialStep(f, t0, t1, y, k0, dop853ExpoOrder, o, scratch)
}

// dop853Target returns the end time of the next step and whether it is the end of the run.
func dop853Target[T Float](t, h, t1 T, forward bool) (T, bool) {
	switch {
	case h >= abs(t1-t):
		return t1, true
	case forward:
		return t + h, false
	}
	return t - h, false
}

func dop853Drive[T Float](f func(T, []T, []T), t0, t1 T, y []T, o *Options[T], work []T, observe func(*dop853View[T], *Stats) (bool, error)) (Stats, error) {
	n := len(y)
	if e := firstError(checkFinite("t0", t0), checkFinite("t1", t1), checkState(y), o.Validate(), checkLen("work", work, Dop853WorkLen(n))); e != nil {
		return Stats{}, e
	}
	if t0 == t1 {
		return Stats{}, nil
	}
	k, tail := work[:dop853All*n], work[dop853All*n:]
	yNew, err5, err3, rc := tail[:n], tail[n:2*n], tail[2*n:3*n], tail[3*n:]
	stats := Stats{Evaluations: 1}
	h, e := dop853Start(f, t0, t1, y, k[:n], o, rc[:2*n], &stats)
	if e != nil {
		return Stats{}, e
	}
	h = fmin(h, o.MaxStep)
	expo := -(T(1) / fromU32[T](dop853ExpoOrder+1))
	forward, t, rejectedLast := t1 > t0, t0, false
	for {
		if stats.Steps >= o.MaxSteps {
			return stats, &TooManyStepsError[T]{T: t}
		}
		if h <= T(T(16*epsilon[T]())*abs(t)) {
			return stats, &StepSizeTooSmallError[T]{T: t, H: h}
		}
		tNew, last := dop853Target(t, h, t1, forward)
		hs := tNew - t
		if e := Dop853Step(f, t, hs, y, k, yNew, err5, err3); e != nil {
			return stats, e
		}
		stats.Evaluations = addCalls(stats.Evaluations, 12)
		stats.Steps++
		en := Dop853ErrorNorm(err5, err3, y, yNew, o.Atol, o.Rtol)
		if en <= 1 && checkState(yNew) == nil {
			stats.Accepted++
			stop, e := observe(&dop853View[T]{t0: t, t1: tNew, y0: y, y1: yNew, k: k, rc: rc}, &stats)
			if e != nil {
				return stats, e
			}
			copy(y, yNew)
			copy(k[:n], k[(dop853Kept-1)*n:dop853Kept*n])
			t = tNew
			if stop || last {
				return stats, nil
			}
			h = fmin(T(abs(hs)*dop853Grow(en, expo, rejectedLast)), o.MaxStep)
			rejectedLast = false
		} else {
			stats.Rejected++
			h = abs(hs) * dop853Shrink(en, expo)
			rejectedLast = true
		}
	}
}

// Dop853Solve integrates y'=f(t,y) from t0 to t1, replacing y by the state at t1 (time units
// for t, state units for y). work needs Dop853WorkLen(len(y)) values. InvalidInputError checks
// t0, t1, y, options and work in that order; equal times return zero Stats without a call of f.
// NonFiniteValueError reports a non-finite f at the start; TooManyStepsError and
// StepSizeTooSmallError stop a run that cannot finish. The step is accepted at error norm <= 1.
func Dop853Solve[T Float](f func(T, []T, []T), t0, t1 T, y []T, o *Options[T], work []T) (Stats, error) {
	return dop853Drive(f, t0, t1, y, o, work, func(*dop853View[T], *Stats) (bool, error) { return false, nil })
}

// Dop853SolveDense integrates from t0 to the last entry of tOut and writes the state at each
// time of tOut (monotone from t0, finite, not empty) into yOut (len(y) values per time) with the
// order 7 dense output. The three extra calls of f are made only for a step that holds an output
// time. Errors are those of Dop853Solve plus InvalidInputError for t_out and y_out.
func Dop853SolveDense[T Float](f func(T, []T, []T), t0 T, y, tOut, yOut []T, o *Options[T], work []T) (Stats, error) {
	if e := firstError(checkFinite("t0", t0), checkState(y)); e != nil {
		return Stats{}, e
	}
	if len(tOut) == 0 {
		return Stats{}, &InvalidInputError{Name: "t_out", Reason: "must not be empty"}
	}
	last, previous := tOut[len(tOut)-1], t0
	for _, time := range tOut {
		if !isFinite(time) || (last >= t0 && time < previous) || (last <= t0 && time > previous) {
			return Stats{}, &InvalidInputError{Name: "t_out", Reason: "must be finite and monotone from t0"}
		}
		previous = time
	}
	n := len(y)
	if e := checkLen("y_out", yOut, saturatedProduct(n, len(tOut))); e != nil {
		return Stats{}, e
	}
	pending := 0
	for pending < len(tOut) && tOut[pending] == t0 {
		copy(yOut[pending*n:(pending+1)*n], y)
		pending++
	}
	if last == t0 {
		return Stats{}, nil
	}
	return dop853Drive(f, t0, last, y, o, work, func(v *dop853View[T], stats *Stats) (bool, error) {
		ready := false
		for pending < len(tOut) && T((tOut[pending]-v.t1)*(v.t1-v.t0)) <= 0 {
			if !ready {
				if e := Dop853DensePrepare(f, v.t0, v.t1-v.t0, v.y0, v.y1, v.k, v.rc); e != nil {
					return false, e
				}
				stats.Evaluations = addCalls(stats.Evaluations, 3)
				ready = true
			}
			Dop853DenseEval(v.t0, v.t1-v.t0, v.y0, v.rc, tOut[pending], yOut[pending*n:(pending+1)*n])
			pending++
		}
		return false, nil
	})
}

// Dop853SolveEvent integrates to the first sign change of g(t,y) on (t0,t1] and puts the state
// at the event into y. The event time comes from bisection on the dense output. When none
// occurs, Found is false and T is t1. work needs Dop853WorkLen(len(y)+1) values. A zero of g at
// t0 is ignored. Errors are those of Dop853Solve.
func Dop853SolveEvent[T Float](f func(T, []T, []T), g func(T, []T) T, t0, t1 T, y []T, o *Options[T], work []T) (Event[T], error) {
	if e := firstError(checkFinite("t0", t0), checkFinite("t1", t1), checkState(y)); e != nil {
		return Event[T]{}, e
	}
	n := len(y)
	if e := checkLen("work", work, Dop853WorkLen(n+1)); e != nil {
		return Event[T]{}, e
	}
	previous := g(t0, y)
	found, at := false, t1
	bufferAt := len(work) - n
	buffer := work[bufferAt:]
	stats, e := dop853Drive(f, t0, t1, y, o, work[:bufferAt], func(v *dop853View[T], stats *Stats) (bool, error) {
		atEnd, atStart := g(v.t1, v.y1), previous
		previous = atEnd
		if T(atStart*atEnd) > 0 || atStart == 0 {
			return false, nil
		}
		if atEnd == 0 {
			copy(buffer, v.y1)
			found, at = true, v.t1
			return true, nil
		}
		h := v.t1 - v.t0
		if e := Dop853DensePrepare(f, v.t0, h, v.y0, v.y1, v.k, v.rc); e != nil {
			return false, e
		}
		stats.Evaluations = addCalls(stats.Evaluations, 3)
		left, right, leftValue := v.t0, v.t1, atStart
		for range dop853Bisections {
			mid := left + (right-left)/2
			if mid == left || mid == right {
				break
			}
			Dop853DenseEval(v.t0, h, v.y0, v.rc, mid, buffer)
			midValue := g(mid, buffer)
			if (midValue < 0) == (leftValue < 0) {
				left, leftValue = mid, midValue
			} else {
				right = mid
			}
		}
		Dop853DenseEval(v.t0, h, v.y0, v.rc, left, buffer)
		found, at = true, left
		return true, nil
	})
	if e != nil {
		return Event[T]{}, e
	}
	if found {
		copy(y, buffer)
		return NewEvent(true, at, stats), nil
	}
	return NewEvent(false, t1, stats), nil
}
