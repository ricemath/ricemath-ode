package ode

// ErrorNorm returns dimensionless RMS sqrt(sum((err/(atol+rtol*max(abs(y0),abs(y1))))^2)/n); empty err gives zero.
// Invalid scales yield NaN/infinity without errors; extra states are ignored.
func ErrorNorm[T Float](err, y0, y1 []T, atol, rtol T) T {
	if len(err) == 0 {
		return 0
	}
	var total T
	for i := range min(len(err), len(y0), len(y1)) {
		r := err[i] / (atol + T(rtol*fmax(abs(y0[i]), abs(y1[i]))))
		total += T(r * r)
	}
	return sqrt(total / fromLen[T](len(err)))
}

// InitialStep returns min(100*h0,h1,abs(t1-t0)) in time units using one f probe; f0=f(t0,y0).
// InvalidInputError checks t0, t1 (finite, distinct), y0 (named y), f0 length, options, then work (2*len(y0)); FirstStep/MaxStep do not cap h.
func InitialStep[T Float](f func(T, []T, []T), t0, t1 T, y0, f0 []T, q uint32, options *Options[T], work []T) (T, error) {
	if e := checkFinite("t0", t0); e != nil {
		return 0, e
	}
	if e := checkFinite("t1", t1); e != nil {
		return 0, e
	}
	if t0 == t1 {
		return 0, &InvalidInputError{Name: "t1", Reason: "must differ from t0"}
	}
	if e := checkState(y0); e != nil {
		return 0, e
	}
	n := len(y0)
	if e := checkLen("f0", f0, n); e != nil {
		return 0, e
	}
	for _, v := range f0[:n] {
		if e := checkFinite("f0", v); e != nil {
			return 0, e
		}
	}
	if e := options.Validate(); e != nil {
		return 0, e
	}
	if len(work)/2 < n {
		return 0, &InvalidInputError{Name: "work", Reason: "is shorter than the length that the function needs"}
	}
	y1, f1 := work[:n], work[n:2*n]
	d0, d1 := ErrorNorm(y0, y0, y0, options.Atol, options.Rtol), ErrorNorm(f0, y0, y0, options.Atol, options.Rtol)
	h0 := T(T(0.01)*d0) / d1
	if d0 < T(1e-5) || d1 < T(1e-5) {
		h0 = T(1e-6)
	}
	span := abs(t1 - t0)
	h0 = fmin(h0, span)
	hs := h0
	if t1 < t0 {
		hs = -h0
	}
	for i := range y1 {
		y1[i] = y0[i] + T(hs*f0[i])
	}
	f(t0+hs, y1, f1)
	for i := range f1 {
		f1[i] -= f0[i]
	}
	big := fmax(d1, ErrorNorm(f1, y0, y0, options.Atol, options.Rtol)/h0)
	h1 := fmax(T(1e-6), T(h0*T(1e-3)))
	if !(big <= T(1e-15)) {
		h1 = powf(T(0.01)/big, T(1)/fromU32[T](q+min(^uint32(0)-q, 1)))
	}
	return fmin(fmin(T(100)*h0, h1), span), nil
}
