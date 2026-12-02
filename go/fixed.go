package ode

func fixedInputs[T Float](t0, t1 T, steps uint32, y []T) error {
	if e := firstError(checkFinite("t0", t0), checkFinite("t1", t1)); e != nil {
		return e
	}
	if steps == 0 {
		return &InvalidInputError{Name: "steps", Reason: "must be at least one"}
	}
	return checkState(y)
}

// SolveFixed integrates y′=f(t,y) with h=(t1-t0)/steps and t=t0+i*h,
// updating state y. Time has caller units; evaluations=steps*stages.
// Equal endpoints still perform all steps. InvalidInputError checks finite
// t0/t1, positive steps, finite nonempty y, then WorkLen entries; Step errors propagate.
func SolveFixed[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, steps uint32, y, work []T) (Stats, error) {
	if e := fixedInputs(t0, t1, steps, y); e != nil {
		return Stats{}, e
	}
	n := len(y)
	if e := checkLen("work", work, WorkLen(tab.Stages(), n)); e != nil {
		return Stats{}, e
	}
	at := tab.Stages() * n
	k, next, estimate := work[:at], work[at:at+n], work[at+n:at+2*n]
	h := (t1 - t0) / fromU32[T](steps)
	for i := uint32(0); i < steps; i++ {
		time := t0 + T(fromU32[T](i)*h)
		f(time, y, k[:n])
		if e := Step(tab, f, time, h, y, k, next, estimate); e != nil {
			return Stats{}, e
		}
		copy(y, next)
	}
	stages := uint32(0)
	for range tab.B {
		stages = addCalls(stages, 1)
	}
	return Stats{Steps: steps, Accepted: steps, Evaluations: steps * stages}, nil
}

// RichardsonWorkLen returns WorkLen(stages,n)+2*n dimensionless entries,
// saturating at max int. Negative counts return zero; no errors.
func RichardsonWorkLen(stages, n int) int {
	if stages < 0 || n < 0 {
		return 0
	}
	base := WorkLen(stages, n)
	return base + min(saturatedProduct(2, n), int(^uint(0)>>1)-base)
}

// SolveFixedRichardson runs steps and 2*steps, then computes
// estimate=(fine-coarse)/(2^order-1), y=fine+estimate, both in state units.
// Stats sum both runs; work needs RichardsonWorkLen entries. InvalidInputError
// checks t0/t1, steps, y, doubled-step overflow, tableau order, err, then work;
// SolveFixed errors propagate. Extra estimate and work entries are untouched.
func SolveFixedRichardson[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, steps uint32, y, estimate, work []T) (Stats, error) {
	if e := fixedInputs(t0, t1, steps, y); e != nil {
		return Stats{}, e
	}
	if steps > ^uint32(0)/2 {
		return Stats{}, &InvalidInputError{Name: "steps", Reason: "twice the steps does not fit u32"}
	}
	if tab.Order < 1 {
		return Stats{}, &InvalidInputError{Name: "tableau", Reason: "needs an order of at least one"}
	}
	n := len(y)
	if e := firstError(checkLen("err", estimate, n), checkLen("work", work, RichardsonWorkLen(tab.Stages(), n))); e != nil {
		return Stats{}, e
	}
	initial, coarse, inner := work[:n], work[n:2*n], work[2*n:]
	copy(initial, y)
	first, e := SolveFixed(tab, f, t0, t1, steps, y, inner)
	if e != nil {
		return Stats{}, e
	}
	copy(coarse, y)
	copy(y, initial)
	second, e := SolveFixed(tab, f, t0, t1, 2*steps, y, inner)
	if e != nil {
		return Stats{}, e
	}
	d := T(1)
	for range tab.Order {
		d += d
	}
	d--
	for i := range y {
		estimate[i] = (y[i] - coarse[i]) / d
		y[i] += estimate[i]
	}
	return Stats{Steps: first.Steps + second.Steps, Accepted: first.Accepted + second.Accepted, Evaluations: first.Evaluations + second.Evaluations}, nil
}
