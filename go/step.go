package ode

func combine[T Float](weights []float64, k []T, n int, out []T) {
	clear(out)
	for j, w := range weights[:min(len(weights), len(k)/n)] {
		for m := range out {
			out[m] += T(T(w) * k[j*n+m])
		}
	}
}

// Step computes yNew=y+h*sum(B*k) and estimate=h*sum(E*k) in state units.
// The caller supplies f(t,y) in the first len(y) entries of k; h has time units.
// InvalidInputError checks finite t, finite h, nonempty y, then k, y_new and err lengths.
// Stage sums run in tableau order; only the required leading slice entries are written.
func Step[T Float](tab *Tableau[T], f func(T, []T, []T), t, h T, y, k, yNew, estimate []T) error {
	if e := checkFinite("t", t); e != nil {
		return e
	}
	if e := checkFinite("h", h); e != nil {
		return e
	}
	n := len(y)
	if n == 0 {
		return &InvalidInputError{Name: "y", Reason: "must hold at least one value"}
	}
	if e := checkLen("k", k, saturatedProduct(tab.Stages(), n)); e != nil {
		return e
	}
	if e := checkLen("y_new", yNew, n); e != nil {
		return e
	}
	if e := checkLen("err", estimate, n); e != nil {
		return e
	}
	k, yNew, estimate = k[:tab.Stages()*n], yNew[:n], estimate[:n]
	for i := 1; i < tab.Stages(); i++ {
		combine(tab.A[i], k[:i*n], n, yNew)
		for m := range yNew {
			yNew[m] = y[m] + T(h*yNew[m])
		}
		f(t+T(T(tab.C[i])*h), yNew, k[i*n:(i+1)*n])
	}
	combine(tab.B, k, n, yNew)
	for m := range yNew {
		yNew[m] = y[m] + T(h*yNew[m])
	}
	combine(tab.E, k, n, estimate)
	for m := range estimate {
		estimate[m] = h * estimate[m]
	}
	return nil
}
