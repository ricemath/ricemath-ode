package ode

// Hermite evaluates the cubic matching step's endpoint states and derivatives.
// For h=T1-T0 and th=(t-T0)/h, inner=(1-2*th)*(Y1-Y0)+(th-1)*h*F0+th*h*F1,
// out=(1-th)*Y0+th*Y1+th*(th-1)*inner, in state units; t and h use time units.
// It returns no errors; equal times give NaN/infinity. It extrapolates outside the step
// and writes only the shortest slice length. Endpoints are exact for finite arithmetic.
func Hermite[T Float](step *Accepted[T], t T, out []T) {
	h := step.T1 - step.T0
	th := (t - step.T0) / h
	for i := range min(len(out), len(step.Y0), len(step.Y1), len(step.F0), len(step.F1)) {
		a, b, fa, fb := step.Y0[i], step.Y1[i], step.F0[i], step.F1[i]
		inner := T((1-T(2*th))*(b-a)) + T(T((th-1)*h)*fa) + T(T(th*h)*fb)
		out[i] = T((1-th)*a) + T(th*b) + T(T(th*(th-1))*inner)
	}
}
