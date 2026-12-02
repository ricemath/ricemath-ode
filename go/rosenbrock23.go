package ode

// Rosenbrock23WorkLen returns n*n+9*n dimensionless scalar entries, saturating at maxInt.
// Negative dimensions return zero; there are no errors.
func Rosenbrock23WorkLen(n int) int { return rosenWorkLen(n, 9) }

// Rosenbrock23FdWorkLen returns n*n+12*n dimensionless scalar entries, saturating at maxInt.
// Negative dimensions return zero; there are no errors.
func Rosenbrock23FdWorkLen(n int) int { return rosenWorkLen(n, 12) }

func rosenWorkLen(n, linear int) int {
	if n < 0 {
		return 0
	}
	square := saturatedProduct(n, n)
	return square + min(saturatedProduct(n, linear), maxInt-square)
}

// FdJacobian writes row-major df/dy (inverse time) and df/dt (state/time squared).
// Each forward difference uses h=sqrt(eps)*max(abs(x),1), rounded as (x+h)-x; f0=f(t,y).
// InvalidInputError checks finite t, nonempty finite y, then lengths f0, jy, jt, work (2*n), in order.
func FdJacobian[T Float](f func(T, []T, []T), t T, y, f0, jy, jt, work []T) error {
	n := len(y)
	if e := firstError(checkFinite("t", t), checkState(y), checkLen("f0", f0, n), checkLen("jy", jy, saturatedProduct(n, n)), checkLen("jt", jt, n), checkLen("work", work, saturatedProduct(n, 2))); e != nil {
		return e
	}
	root := sqrt(epsilon[T]())
	ys, fp := work[:n], work[n:2*n]
	for j, yj := range y {
		h := root * fmax(abs(yj), T(1))
		h = (yj + h) - yj
		copy(ys, y)
		ys[j] = yj + h
		f(t, ys, fp)
		for i := range n {
			jy[i*n+j] = (fp[i] - f0[i]) / h
		}
	}
	h := root * fmax(abs(t), T(1))
	h = (t + h) - t
	f(t+h, y, fp)
	for i := range n {
		jt[i] = (fp[i] - f0[i]) / h
	}
	return nil
}

type rosenJacobian[T Float] func(func(T, []T, []T), T, []T, []T, []T, []T) error

func rosenExact[T Float](jac func(T, []T, []T, []T)) rosenJacobian[T] {
	return func(_ func(T, []T, []T), t T, y, _, w, jt []T) error { jac(t, y, w, jt); return nil }
}

// Rosenbrock23Step takes an order-2 step with W=I-h*J/(2+sqrt(2)) and order-3 error estimate.
// t and h have time units; out holds n state values followed by n errors in state units.
// InvalidInputError checks t, h, y, out, work, pivots in order; zero pivots return SingularMatrixError.
func Rosenbrock23Step[T Float](f func(T, []T, []T), jac func(T, []T, []T, []T), t, h T, y, out, work []T, pivots []int) error {
	n := len(y)
	if e := firstError(checkFinite("t", t), checkFinite("h", h), checkState(y), checkLen("out", out, saturatedProduct(n, 2)), checkLen("work", work, Rosenbrock23WorkLen(n)), checkLen("pivots", pivots, n)); e != nil {
		return e
	}
	return rosenAdvance(f, rosenExact(jac), t, h, y, nil, out, work, pivots)
}

func rosenAdvance[T Float](f func(T, []T, []T), jac rosenJacobian[T], t, h T, y, f0, out, work []T, pivots []int) error {
	n := len(y)
	nn := n * n
	w, jt := work[:nn], work[nn:nn+n]
	k1, k2 := work[nn+n:nn+2*n], work[nn+2*n:nn+3*n]
	f1, f2 := work[nn+3*n:nn+4*n], work[nn+4*n:nn+5*n]
	yn, err := out[:n], out[n:2*n]
	hd := h * (T(1) / (T(2) + sqrt(T(2))))
	e32 := T(6) + sqrt(T(2))
	if f0 == nil {
		f0 = work[nn+5*n : nn+6*n]
		f(t, y, f0)
	}
	if e := jac(f, t, y, f0, w, jt); e != nil {
		return e
	}
	if e := rosenFactor(w, n, hd, pivots); e != nil {
		return e
	}
	for i := range n {
		k1[i] = f0[i] + T(hd*jt[i])
	}
	if e := LuSolve(w, n, pivots, k1); e != nil {
		return e
	}
	hh := h * T(0.5)
	for i := range n {
		yn[i] = y[i] + T(hh*k1[i])
	}
	f(t+hh, yn, f1)
	for i := range n {
		k2[i] = f1[i] - k1[i]
	}
	if e := LuSolve(w, n, pivots, k2); e != nil {
		return e
	}
	for i := range n {
		k2[i] += k1[i]
		yn[i] = y[i] + T(h*k2[i])
	}
	f(t+h, yn, f2)
	for i := range n {
		err[i] = f2[i] - T(e32*(k2[i]-f1[i])) - T(T(2)*(k1[i]-f0[i])) + T(hd*jt[i])
	}
	if e := LuSolve(w, n, pivots, err); e != nil {
		return e
	}
	for i := range n {
		err[i] = (h / T(6)) * ((k1[i] - T(T(2)*k2[i])) + err[i])
	}
	return nil
}

// Rosenbrock23 integrates y with RMS error <=1 and step factor clamp(0.9*error^(-1/3),0.2,10).
// t0,t1 and step limits have time units; y has state units; jac supplies df/dy and df/dt.
// InvalidInputError checks t0,t1,y,options,work,pivots in order. Runtime errors are NonFiniteValueError,
// SingularMatrixError, TooManyStepsError and StepSizeTooSmallError. Accepted states remain in y on failure.
func Rosenbrock23[T Float](f func(T, []T, []T), jac func(T, []T, []T, []T), t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return rosenDrive(f, rosenExact(jac), t0, t1, y, options, work, pivots, 0)
}

// Rosenbrock23Fd integrates with Rosenbrock23 and forward differences h=sqrt(eps)*max(abs(x),1).
// Times have time units and y has state units; each attempt counts n+1 extra f evaluations.
// InvalidInputError checks t0,t1,y,options,work,pivots in order; runtime errors are those of Rosenbrock23.
func Rosenbrock23Fd[T Float](f func(T, []T, []T), t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	n := len(y)
	if e := rosenInputs(t0, t1, y, options, work, pivots, Rosenbrock23FdWorkLen(n)); e != nil {
		return Stats{}, e
	}
	scratch, base := work[:3*n], work[3*n:]
	jac := func(f func(T, []T, []T), t T, y, f0, w, jt []T) error { return FdJacobian(f, t, y, f0, w, jt, scratch) }
	return rosenDrive(f, jac, t0, t1, y, options, base, pivots, addCalls(uint32(min(uint64(n), uint64(^uint32(0)))), 1))
}

func rosenInputs[T Float](t0, t1 T, y []T, o *Options[T], w []T, p []int, needed int) error {
	return firstError(checkFinite("t0", t0), checkFinite("t1", t1), checkState(y), o.Validate(), checkLen("work", w, needed), checkLen("pivots", p, len(y)))
}

func rosenDrive[T Float](f func(T, []T, []T), jac rosenJacobian[T], t0, t1 T, y []T, o *Options[T], w []T, p []int, jacCalls uint32) (Stats, error) {
	if e := rosenInputs(t0, t1, y, o, w, p, Rosenbrock23WorkLen(len(y))); e != nil {
		return Stats{}, e
	}
	if t0 == t1 {
		return Stats{}, nil
	}
	n := len(y)
	f0, rest := w[:n], w[n:]
	f(t0, y, f0)
	stats := Stats{Evaluations: 1}
	if checkState(f0) != nil {
		return stats, &NonFiniteValueError[T]{T: t0}
	}
	h := o.FirstStep
	if h == 0 {
		var e error
		stats.Evaluations++
		h, e = InitialStep(f, t0, t1, y, f0, 2, o, rest)
		if e != nil {
			return stats, e
		}
	}
	return rosenLoop(f, jac, t0, t1, y, o, f0, rest[:2*n], rest[2*n:], p, fmin(h, o.MaxStep), jacCalls, stats)
}

func rosenLoop[T Float](f func(T, []T, []T), jac rosenJacobian[T], t, end T, y []T, o *Options[T], f0, out, w []T, p []int, h T, jacCalls uint32, s Stats) (Stats, error) {
	rejected := false
	n := len(y)
	for {
		if s.Steps >= o.MaxSteps {
			return s, &TooManyStepsError[T]{T: t}
		}
		if h <= T(T(16)*epsilon[T]())*abs(t) {
			return s, &StepSizeTooSmallError[T]{T: t, H: h}
		}
		last := h >= abs(end-t)
		tn := t + h
		if end < t {
			tn = t - h
		}
		if last {
			tn = end
		}
		hs := tn - t
		if e := rosenAdvance(f, jac, t, hs, y, f0, out, w, p); e != nil {
			return s, e
		}
		s.Steps++
		s.Jacobians++
		s.Evaluations = addCalls(s.Evaluations, addCalls(jacCalls, 2))
		yn, err := out[:n], out[n:2*n]
		en := ErrorNorm(err, y, yn, o.Atol, o.Rtol)
		accepted := en <= 1 && checkState(yn) == nil
		fac := shrink(en, -T(1)/T(3))
		if accepted {
			fac = fmin(T(10), fac)
			if en == 0 {
				fac = 10
			}
			if rejected {
				fac = fmin(fac, T(1))
			}
			s.Accepted++
			copy(y, yn)
			copy(f0, w[n*n+4*n:n*n+5*n])
			t = tn
			if last {
				return s, nil
			}
			h = fmin(T(abs(hs)*fac), o.MaxStep)
		} else {
			s.Rejected++
			h = abs(hs) * fac
		}
		rejected = !accepted
	}
}

func rosenFactor[T Float](w []T, n int, hd T, pivots []int) error {
	for i := range n {
		for j := range n {
			var identity T
			if i == j {
				identity = 1
			}
			w[i*n+j] = identity - T(hd*w[i*n+j])
		}
	}
	return LuFactor(w, n, pivots)
}
