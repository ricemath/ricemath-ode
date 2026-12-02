package ode

// SolveDense samples accepted cubic Hermite steps (local error O(h^4)) into yOut.
// Times have time units; yOut has state units in len(y)-entry groups; repeated times are allowed.
// InvalidInputError checks t0, y, monotone finite nonempty t_out, then y_out length.
// Nonzero intervals also have SolveWith errors. All-start times copy y without RHS calls.
func SolveDense[T Float](tab *Tableau[T], f func(T, []T, []T), t0 T, y, tOut, yOut []T, o *Options[T], work []T) (Stats, error) {
	if e := checkFinite("t0", t0); e != nil {
		return Stats{}, e
	}
	if e := checkState(y); e != nil {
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
	return SolveWith(tab, f, t0, last, y, o, work, func(s *Accepted[T]) bool {
		for pending < len(tOut) && T((tOut[pending]-s.T1)*(s.T1-s.T0)) <= 0 {
			Hermite(s, tOut[pending], yOut[pending*n:(pending+1)*n])
			pending++
		}
		return false
	})
}

// SolveIntegral sums h*(y0+y1)/2+h*h*(f0-f1)/12 over accepted Hermite steps.
// The result has state*time units. Leading len(y) integral entries are reset; extras stay unchanged.
// InvalidInputError checks t0, t1, y and integral length, then SolveWith checks nonzero intervals.
// Integration errors retain accepted contributions; equal times return zero without RHS calls.
func SolveIntegral[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, y, integral []T, o *Options[T], work []T) (Stats, error) {
	if e := checkFinite("t0", t0); e != nil {
		return Stats{}, e
	}
	if e := checkFinite("t1", t1); e != nil {
		return Stats{}, e
	}
	if e := checkState(y); e != nil {
		return Stats{}, e
	}
	if e := checkLen("integral", integral, len(y)); e != nil {
		return Stats{}, e
	}
	integral = integral[:len(y)]
	clear(integral)
	if t0 == t1 {
		return Stats{}, nil
	}
	return SolveWith(tab, f, t0, t1, y, o, work, func(s *Accepted[T]) bool {
		h := s.T1 - s.T0
		for i := range integral {
			integral[i] += T(T(T(0.5)*h)*(s.Y0[i]+s.Y1[i])) + T(T(T(h*h)/T(12))*(s.F0[i]-s.F1[i]))
		}
		return false
	})
}
