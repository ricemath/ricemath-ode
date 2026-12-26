package ode

const (
	daeNewtonTol = 0.01
	daeNewtonMax = 6
	daeStartMax  = 50
)

// DaeWorkLen returns n*n+24*n dimensionless scalar entries, saturating at maxInt. Negative dimensions return zero; there are no errors. Pivots need n values.
func DaeWorkLen(n int) int {
	if n < 0 {
		return 0
	}
	a := saturatedProduct(n, n)
	return a + min(saturatedProduct(n, 24), maxInt-a)
}

// DaeFdWorkLen returns DaeWorkLen(n)+4*n dimensionless scalar entries, saturating at maxInt. Negative dimensions return zero; there are no errors.
func DaeFdWorkLen(n int) int {
	if n < 0 {
		return 0
	}
	a := DaeWorkLen(n)
	return a + min(saturatedProduct(n, 4), maxInt-a)
}

// DaeBandWorkLen returns BandLen(n,kl,ku)+24*n dimensionless scalar entries, saturating at maxInt. Negative dimensions return zero; there are no errors.
func DaeBandWorkLen(n, kl, ku int) int {
	if n < 0 {
		return 0
	}
	a := BandLen(n, kl, ku)
	return a + min(saturatedProduct(n, 24), maxInt-a)
}

// DaeConsistentStartWorkLen returns 2*n*n+6*n dimensionless scalar entries, saturating at maxInt. Negative dimensions return zero; there are no errors.
func DaeConsistentStartWorkLen(n int) int {
	if n < 0 {
		return 0
	}
	a := saturatedProduct(saturatedProduct(n, n), 2)
	return a + min(saturatedProduct(n, 6), maxInt-a)
}

// DaeConsistentStartFdWorkLen returns DaeConsistentStartWorkLen(n)+4*n dimensionless scalar entries, saturating at maxInt. Negative dimensions return zero; there are no errors.
func DaeConsistentStartFdWorkLen(n int) int {
	if n < 0 {
		return 0
	}
	a := DaeConsistentStartWorkLen(n)
	return a + min(saturatedProduct(n, 4), maxInt-a)
}

type daeWs[T Float] struct {
	d, tmp, ypd, psi, dc, fv, dl, er, yn, ypr, lu []T
	pr                                            []int
}

func newDaeWs[T Float](n, jl int, work []T, piv []int) *daeWs[T] {
	take := func(m int) []T {
		s := work[:m:m]
		work = work[m:]
		return s
	}
	w := &daeWs[T]{}
	w.d, w.tmp = take(bdfRows*n), take(bdfRows*n)
	w.ypd, w.psi, w.dc, w.fv = take(n), take(n), take(n), take(n)
	w.dl, w.er, w.yn, w.ypr = take(n), take(n), take(n), take(n)
	w.lu = take(jl)
	w.pr = piv[:n:n]
	return w
}

// daeResidual writes F(t, y, yp) into out; daeJacobian writes dF/dy + c dF/dy' row-major (band layout for bands).
type (
	// DaeResidual writes the n residuals F(t,y,yp) into out. t has time units; y, yp and out have state units and state units per time.
	DaeResidual[T Float] func(t T, y, yp, out []T)
	// DaeJacobian writes dF/dy + c*dF/dy' into out, row-major for dense and in the BandLuFactor layout for bands.
	DaeJacobian[T Float] func(t T, y, yp []T, c T, out []T)
	// DaeObserver is called for each accepted step with the order and order+1 rows of backward differences, valid only during the call.
	DaeObserver[T Float] func(t0, t1 T, order int, d []T)
)

type daeRun[T Float] struct {
	res      DaeResidual[T]
	jac      func(t T, y, yp []T, c T, out []T) error
	obs      DaeObserver[T]
	shape    bdfShape
	n        int
	atol     T
	rtol     T
	mask     []bool
	o        *Options[T]
	jacCalls uint32
}

type daeCtl[T Float] struct {
	t, h   T
	order  int
	equal  int
	luC    T
	hasLuC bool
}

func (w *daeWs[T]) rescale(n, order int, rho T) {
	top := order + 1
	for i := 0; i <= top; i++ {
		for p := range n {
			var acc T
			for j := 0; j <= top; j++ {
				var r T
				for m := 0; m <= i; m++ {
					sign := T(1)
					if (m+j)%2 != 0 {
						sign = -1
					}
					r += T(T(sign*bdfBinom(T(i), m)) * bdfBinom(T(rho*T(m)), j))
				}
				acc += T(r * w.d[j*n+p])
			}
			w.tmp[i*n+p] = acc
		}
	}
	copy(w.d[:(top+1)*n], w.tmp[:(top+1)*n])
}

func (w *daeWs[T]) predict(n, order int) {
	for p := range n {
		var y, s T
		for j := 0; j <= order; j++ {
			v := w.d[j*n+p]
			y += v
			s += T(bdfGamma[T](j) * v)
		}
		w.ypd[p], w.psi[p] = y, s
	}
}

func (r *daeRun[T]) maskErr(er []T) {
	if r.mask == nil {
		return
	}
	for i := range er {
		if i < len(r.mask) && !r.mask[i] {
			er[i] = 0
		}
	}
}

func (r *daeRun[T]) rowError(w *daeWs[T], row, q int) T {
	sc := T(1) / T(T(q+1)*bdfGamma[T](q))
	for i := range r.n {
		w.er[i] = T(w.d[row*r.n+i] * sc)
	}
	r.maskErr(w.er)
	return ErrorNorm(w.er, w.yn, w.yn, r.atol, r.rtol)
}

func (r *daeRun[T]) selectOrder(w *daeWs[T], k int, en T) (best int, rate T) {
	best, rate = k, bdfRate(en, k)
	if k > 1 {
		if v := bdfRate(r.rowError(w, k, k-1), k-1); v > rate {
			best, rate = k-1, v
		}
	}
	if k < bdfMaxOrder {
		if v := bdfRate(r.rowError(w, k+2, k+1), k+1); v > rate {
			best, rate = k+1, v
		}
	}
	return best, rate
}

func (w *daeWs[T]) updateDiffs(n, order int) {
	for p := range n {
		dk := w.dc[p]
		old := w.d[(order+1)*n+p]
		w.d[(order+2)*n+p] = dk - old
		w.d[(order+1)*n+p] = dk
		for j := order; j >= 0; j-- {
			w.d[j*n+p] += w.d[(j+1)*n+p]
		}
	}
}

func (r *daeRun[T]) refactor(w *daeWs[T], tn, c, h T, stats *Stats) error {
	copy(w.yn, w.ypd)
	for i := range w.ypr {
		w.ypr[i] = w.psi[i] / h
	}
	if e := r.jac(tn, w.yn, w.ypr, c, w.lu); e != nil {
		return e
	}
	stats.Jacobians++
	stats.Evaluations = addCalls(stats.Evaluations, r.jacCalls)
	if !allFinite(w.lu) {
		return &NonFiniteValueError[T]{T: tn}
	}
	if r.shape.band {
		return BandLuFactor(w.lu, r.n, r.shape.kl, r.shape.ku, w.pr)
	}
	return LuFactor(w.lu, r.n, w.pr)
}

func (r *daeRun[T]) newton(w *daeWs[T], tn, h, scale T, order int, stats *Stats) bool {
	gk := bdfGamma[T](order)
	clear(w.dc)
	var prev T
	have := false
	tol := T(daeNewtonTol)
	for range daeNewtonMax {
		for i := range w.yn {
			w.yn[i] = w.ypd[i] + w.dc[i]
			w.ypr[i] = T(w.psi[i]+T(gk*w.dc[i])) / h
		}
		r.res(tn, w.yn, w.ypr, w.fv)
		stats.Evaluations = addCalls(stats.Evaluations, 1)
		if !allFinite(w.fv) {
			return false
		}
		for i := range w.dl {
			w.dl[i] = -w.fv[i]
		}
		var e error
		if r.shape.band {
			e = BandLuSolve(w.lu, r.n, r.shape.kl, r.shape.ku, w.pr, w.dl)
		} else {
			e = LuSolve(w.lu, r.n, w.pr, w.dl)
		}
		if e != nil {
			return false
		}
		for i := range w.dc {
			w.dl[i] *= scale
			w.dc[i] += w.dl[i]
		}
		norm := ErrorNorm(w.dl, w.ypd, w.ypd, r.atol, r.rtol)
		if !isFinite(norm) {
			return false
		}
		var done bool
		if !have {
			done = norm == 0 || norm <= T(tol*T(1e-3))
		} else {
			rate := norm / prev
			if rate >= T(0.95) {
				return false
			}
			done = T(rate/(1-rate))*norm <= tol
		}
		if done {
			return true
		}
		prev, have = norm, true
	}
	return false
}

func (r *daeRun[T]) correct(w *daeWs[T], st *daeCtl[T], stats *Stats, tn T) (ok, fresh bool) {
	w.predict(r.n, st.order)
	c := bdfGamma[T](st.order) / st.h
	moved := !st.hasLuC || abs(c/st.luC-1) > T(0.25)
	if moved {
		st.hasLuC = false
		if r.refactor(w, tn, c, st.h, stats) != nil {
			return false, true
		}
		st.luC, st.hasLuC = c, true
	}
	scale := T(2) / (1 + c/st.luC)
	return r.newton(w, tn, st.h, scale, st.order, stats), moved
}

// guard stops the run on too many steps or a step that is too small.
func (r *daeRun[T]) guard(st *daeCtl[T], stats *Stats, t0, t1 T) error {
	if stats.Steps >= r.o.MaxSteps {
		return &TooManyStepsError[T]{T: st.t}
	}
	scale := fmax(abs(st.t), T(T(1e-3)*abs(t1-t0)))
	if abs(st.h) <= T(T(16)*epsilon[T]())*scale {
		return &StepSizeTooSmallError[T]{T: st.t, H: st.h}
	}
	return nil
}

// target shortens the last step to end at t1 and returns the new time.
func (r *daeRun[T]) target(w *daeWs[T], st *daeCtl[T], t1 T) (T, bool) {
	last := abs(st.h) >= abs(t1-st.t)
	if last && st.h != t1-st.t {
		w.rescale(r.n, st.order, (t1-st.t)/st.h)
		st.h = t1 - st.t
		st.equal = 0
	}
	if last {
		return t1, true
	}
	return st.t + st.h, false
}

// attempt returns true when the run is done.
func (r *daeRun[T]) attempt(w *daeWs[T], st *daeCtl[T], stats *Stats, t0, t1 T) (bool, error) {
	n := r.n
	if err := r.guard(st, stats, t0, t1); err != nil {
		return false, err
	}
	tn, last := r.target(w, st, t1)
	stats.Steps++
	ok, fresh := r.correct(w, st, stats, tn)
	if !ok {
		stats.Rejected++
		if fresh {
			st.h *= T(0.5)
			w.rescale(n, st.order, T(0.5))
			st.equal = 0
		}
		st.hasLuC = false
		return false, nil
	}
	en, good := r.errorTest(w, st, stats)
	if !good {
		return false, nil
	}
	stats.Accepted++
	r.accept(w, st, tn)
	st.t = tn
	st.equal++
	if last {
		return true, nil
	}
	r.nextStep(w, st, en)
	return false, nil
}

// accept stores the derivative, updates the differences and reports the step.
func (r *daeRun[T]) accept(w *daeWs[T], st *daeCtl[T], tn T) {
	n, k := r.n, st.order
	gk := bdfGamma[T](k)
	for i := range n {
		w.ypr[i] = T(w.psi[i]+T(gk*w.dc[i])) / st.h
	}
	w.updateDiffs(n, k)
	if r.obs != nil {
		r.obs(st.t, tn, k, w.d[:(k+1)*n])
	}
}

// errorTest checks the local error of the corrected step; on failure it shrinks the step.
func (r *daeRun[T]) errorTest(w *daeWs[T], st *daeCtl[T], stats *Stats) (T, bool) {
	n, k := r.n, st.order
	inv := T(1) / T(T(k+1)*bdfGamma[T](k))
	for i := range n {
		w.er[i] = T(w.dc[i] * inv)
	}
	r.maskErr(w.er)
	for i := range n {
		w.yn[i] = w.ypd[i] + w.dc[i]
	}
	en := ErrorNorm(w.er, w.d[:n], w.yn, r.atol, r.rtol)
	if atMost(en, 1) && allFinite(w.yn) {
		return en, true
	}
	stats.Rejected++
	fac := T(0.2)
	if isFinite(en) {
		fac = fmax(T(0.2), T(T(0.9)*powf(en, -T(1)/T(k+1))))
	}
	fac = fmin(fac, T(0.9))
	st.h *= fac
	w.rescale(n, k, fac)
	st.equal = 0
	return en, false
}

func (r *daeRun[T]) nextStep(w *daeWs[T], st *daeCtl[T], en T) {
	fac := T(1)
	if st.equal > st.order {
		order, best := r.selectOrder(w, st.order, en)
		st.order = order
		fac = fmin(T(T(0.9)*best), T(10))
		if fac < T(1.2) && fac >= 1 {
			fac = 1
		}
	}
	hn := fmin(T(abs(st.h)*fac), r.o.MaxStep)
	rho := hn / abs(st.h)
	if rho != 1 {
		w.rescale(r.n, st.order, rho)
		if st.h > 0 {
			st.h = hn
		} else {
			st.h = -hn
		}
		st.equal = 0
	}
}

func daeResidualScale[T Float](atol, rtol T, y, yp []T) T {
	big := T(1)
	for _, v := range y {
		big = fmax(big, abs(v))
	}
	for _, v := range yp {
		big = fmax(big, abs(v))
	}
	return T(atol+rtol) * big
}

func maxAbs[T Float](v []T) T {
	var m T
	for _, x := range v {
		m = fmax(m, abs(x))
	}
	return m
}

func daeFirstStep[T Float](y, yp []T, t0, t1 T, o *Options[T]) T {
	if o.FirstStep > 0 {
		return fmin(o.FirstStep, o.MaxStep)
	}
	rms := func(v []T) T {
		var s T
		for _, x := range v {
			s += T(x * x)
		}
		return sqrt(s / fromLen[T](max(len(v), 1)))
	}
	d0, d1 := rms(y), rms(yp)
	h := T(1e-6)
	if !(d0 < T(1e-5) || d1 < T(1e-5)) {
		h = T(T(1e-3)*d0) / d1
	}
	return fmin(fmin(h, abs(t1-t0)), o.MaxStep)
}

func daeValidate[T Float](t0, t1 T, y, yp []T, o *Options[T], shape bdfShape, workLen, pivLen, need int) error {
	if e := firstError(checkFinite("t0", t0), checkFinite("t1", t1), checkState(y)); e != nil {
		return e
	}
	if len(yp) != len(y) {
		return &InvalidInputError{Name: "yp", Reason: "must have the length of y"}
	}
	if !allFinite(yp) {
		return &InvalidInputError{Name: "yp", Reason: "must be finite"}
	}
	if e := o.Validate(); e != nil {
		return e
	}
	return bdfValidate(t0, t1, y, o, shape, workLen, pivLen, need)
}

func daeDrive[T Float](r *daeRun[T], t0, t1 T, y, yp, work []T, pivots []int) (Stats, error) {
	n := len(y)
	jl := r.shape.length(n)
	need := addInt(jl, saturatedProduct(n, 24))
	if e := daeValidate(t0, t1, y, yp, r.o, r.shape, len(work), len(pivots), need); e != nil {
		return Stats{}, e
	}
	if r.mask != nil {
		if e := checkLen("differential", r.mask, n); e != nil {
			return Stats{}, e
		}
	}
	r.n, r.atol, r.rtol = n, r.o.Atol, r.o.Rtol
	var stats Stats
	if t1 == t0 {
		return stats, nil
	}
	w := newDaeWs(n, jl, work, pivots)
	r.res(t0, y, yp, w.fv)
	stats.Evaluations = 1
	if !allFinite(w.fv) {
		return stats, &NonFiniteValueError[T]{T: t0}
	}
	limit := T(100) * daeResidualScale(r.atol, r.rtol, y, yp)
	if maxAbs(w.fv) > limit {
		return stats, &InvalidInputError{Name: "y", Reason: "F(t0, y, yp) is not small: start values are not consistent, call DaeConsistentStart"}
	}
	h0 := daeFirstStep(y, yp, t0, t1, r.o)
	h := h0
	if t1 <= t0 {
		h = -h0
	}
	clear(w.d)
	copy(w.d[:n], y)
	for i := range n {
		w.d[n+i] = T(h * yp[i])
	}
	st := &daeCtl[T]{t: t0, h: h, order: 1}
	for {
		done, e := r.attempt(w, st, &stats, t0, t1)
		if e != nil {
			return stats, e
		}
		if done {
			break
		}
	}
	copy(y, w.d[:n])
	copy(yp, w.ypr)
	return stats, nil
}

func daeExact[T Float](jac DaeJacobian[T]) func(T, []T, []T, T, []T) error {
	return func(t T, y, yp []T, c T, out []T) error { jac(t, y, yp, c, out); return nil }
}

// Dae solves F(t,y,y')=0 of index 1 from t0 to t1 with BDF of variable order 1 to 5. residual writes F; jac writes dF/dy+c*dF/dy' row-major. At the start F(t0,y,yp) must be small against the tolerance, else call DaeConsistentStart. y and yp become the values at t1. work needs DaeWorkLen(n), pivots n. InvalidInputError checks t0,t1,y,yp,options,work,pivots in order. Runtime errors are NonFiniteValueError, InvalidInputError for y (start not consistent), TooManyStepsError and StepSizeTooSmallError.
func Dae[T Float](residual DaeResidual[T], jac DaeJacobian[T], t0, t1 T, y, yp []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return daeDrive(&daeRun[T]{res: residual, jac: daeExact(jac), o: options}, t0, t1, y, yp, work, pivots)
}

// DaeObserve is Dae and calls obs(t0, t1, order, d) for each accepted step; d holds order+1 rows of n backward differences at t1. Use BdfInterp for dense output.
func DaeObserve[T Float](residual DaeResidual[T], jac DaeJacobian[T], obs DaeObserver[T], t0, t1 T, y, yp []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return daeDrive(&daeRun[T]{res: residual, jac: daeExact(jac), obs: obs, o: options}, t0, t1, y, yp, work, pivots)
}

// DaeDifferential is Dae with the algebraic variables left out of the error test: differential[j] is true for a variable whose error counts. InvalidInputError also checks differential after the work arguments.
func DaeDifferential[T Float](residual DaeResidual[T], jac DaeJacobian[T], differential []bool, t0, t1 T, y, yp []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	if differential == nil {
		differential = []bool{}
	}
	return daeDrive(&daeRun[T]{res: residual, jac: daeExact(jac), mask: differential, o: options}, t0, t1, y, yp, work, pivots)
}

// DaeBand is Dae with a banded Jacobian with kl sub-diagonals and ku super-diagonals in the BandLuFactor layout; work needs DaeBandWorkLen(n,kl,ku). InvalidInputError also checks kl<n and ku<n after options.
func DaeBand[T Float](residual DaeResidual[T], jac DaeJacobian[T], kl, ku int, t0, t1 T, y, yp []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return daeDrive(&daeRun[T]{res: residual, jac: daeExact(jac), shape: bdfShape{band: true, kl: kl, ku: ku}, o: options}, t0, t1, y, yp, work, pivots)
}

// daeFdJacobian is the forward-difference dF/dy + c*dF/dy'; s holds 4n scratch values.
func daeFdJacobian[T Float](res DaeResidual[T], t T, y, yp []T, c T, out, s []T) {
	n := len(y)
	ya, ypa, f0, f1 := s[:n], s[n:2*n], s[2*n:3*n], s[3*n:4*n]
	copy(ya, y)
	copy(ypa, yp)
	res(t, y, yp, f0)
	root := sqrt(epsilon[T]())
	for j := range n {
		yj, pj := y[j], yp[j]
		var slope T
		if c != 0 {
			slope = abs(pj / c)
		}
		e := T(root * fmax(fmax(abs(yj), slope), T(1e-3)))
		ya[j], ypa[j] = yj+e, pj+T(c*e)
		res(t, ya, ypa, f1)
		for i := range n {
			out[i*n+j] = (f1[i] - f0[i]) / e
		}
		ya[j], ypa[j] = yj, pj
	}
}

// DaeFd is Dae with forward-difference Jacobians; work needs DaeFdWorkLen(n). Errors are those of Dae.
func DaeFd[T Float](residual DaeResidual[T], t0, t1 T, y, yp []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	n := len(y)
	if len(work) < DaeFdWorkLen(n) {
		if e := daeValidate(t0, t1, y, yp, options, bdfShape{}, len(work), len(pivots), DaeFdWorkLen(n)); e != nil {
			return Stats{}, e
		}
	}
	keep := DaeWorkLen(n)
	base, fd := work[:keep], work[keep:]
	jac := func(t T, y, yp []T, c T, out []T) error {
		daeFdJacobian(residual, t, y, yp, c, out, fd)
		return nil
	}
	calls := uint32(min(uint64(n), uint64(^uint32(0)-1))) + 1
	return daeDrive(&daeRun[T]{res: residual, jac: jac, o: options, jacCalls: calls}, t0, t1, y, yp, base, pivots)
}

func daeStartChecks[T Float](t0 T, y, yp []T, differential []bool, o *Options[T], workLen, pivLen, need int) error {
	if e := firstError(checkFinite("t0", t0), checkState(y)); e != nil {
		return e
	}
	n := len(y)
	if len(yp) != n {
		return &InvalidInputError{Name: "yp", Reason: "must have the length of y"}
	}
	if !allFinite(yp) {
		return &InvalidInputError{Name: "yp", Reason: "must be finite"}
	}
	if e := firstError(checkLen("differential", differential, n), o.Validate()); e != nil {
		return e
	}
	if workLen < need {
		return &InvalidInputError{Name: "work", Reason: "is shorter than the length that the function needs"}
	}
	if pivLen < n {
		return &InvalidInputError{Name: "pivots", Reason: "is shorter than the length that the function needs"}
	}
	return nil
}

func daeStartResid[T Float](res DaeResidual[T], t0 T, y, yp, out []T, stats *Stats) (T, error) {
	res(t0, y, yp, out)
	stats.Evaluations = addCalls(stats.Evaluations, 1)
	if !allFinite(out) {
		return 0, &NonFiniteValueError[T]{T: t0}
	}
	return maxAbs(out), nil
}

// daeStartMatrix turns the two Jacobian parts into the start matrix.
func daeStartMatrix[T Float](m, a []T, differential []bool) {
	n := len(differential)
	for idx := range m {
		if differential[idx%n] {
			m[idx] -= a[idx]
		} else {
			m[idx] = a[idx]
		}
	}
}

// daeStartSearch halves the Newton step until the residual norm does not grow.
func daeStartSearch[T Float](res DaeResidual[T], t0 T, cur, tr [2][]T, dl []T, differential []bool, ft []T, norm T, stats *Stats) (lam, trial T, err error) {
	lam = T(1)
	trial = T(1) / T(0)
	for range 12 {
		copy(tr[0], cur[0])
		copy(tr[1], cur[1])
		for j, d := range dl {
			if differential[j] {
				tr[1][j] += T(lam * d)
			} else {
				tr[0][j] += T(lam * d)
			}
		}
		var e error
		if trial, e = daeStartResid(res, t0, tr[0], tr[1], ft, stats); e != nil {
			return lam, trial, e
		}
		if trial <= norm {
			break
		}
		lam *= T(0.5)
	}
	return lam, trial, nil
}

func daeStartCore[T Float](res DaeResidual[T], jac DaeJacobian[T], t0 T, y, yp []T, differential []bool, o *Options[T], work []T, pivots []int) (Stats, error) {
	n := len(y)
	take := func(m int) []T {
		s := work[:m:m]
		work = work[m:]
		return s
	}
	a, m := take(n*n), take(n*n)
	fv, dl, yt, ypt, ft := take(n), take(n), take(n), take(n), take(n)
	var stats Stats
	conv := daeResidualScale(o.Atol, o.Rtol, y, yp)
	norm, e := daeStartResid(res, t0, y, yp, fv, &stats)
	if e != nil {
		return stats, e
	}
	for range daeStartMax {
		if norm <= conv {
			return stats, nil
		}
		jac(t0, y, yp, 0, a)
		jac(t0, y, yp, 1, m)
		daeStartMatrix(m, a, differential)
		if !allFinite(m) {
			return stats, &NonFiniteValueError[T]{T: t0}
		}
		stats.Jacobians++
		if LuFactor(m, n, pivots) != nil {
			return stats, &InvalidInputError{Name: "jacobian", Reason: "the start matrix is singular: the problem may have an index above 1"}
		}
		for i := range dl {
			dl[i] = -fv[i]
		}
		if e := LuSolve(m, n, pivots, dl); e != nil {
			return stats, e
		}
		lam, trial, e := daeStartSearch(res, t0, [2][]T{y, yp}, [2][]T{yt, ypt}, dl, differential, ft, norm, &stats)
		if e != nil {
			return stats, e
		}
		if trial > norm && norm > T(100)*conv {
			return stats, &StepSizeTooSmallError[T]{T: t0, H: lam}
		}
		copy(y, yt)
		copy(yp, ypt)
		copy(fv, ft)
		norm = trial
	}
	if norm <= conv {
		return stats, nil
	}
	return stats, &TooManyStepsError[T]{T: t0}
}

// DaeConsistentStart repairs the start values at t0: it keeps y_j of each differential variable and finds yp_j of it together with y_j of each algebraic variable by Newton, until max|F| is within the tolerance. work needs DaeConsistentStartWorkLen(n), pivots n. InvalidInputError checks t0,y,yp,differential,options,work,pivots in order and a singular start matrix; the other errors are NonFiniteValueError, StepSizeTooSmallError and TooManyStepsError.
func DaeConsistentStart[T Float](residual DaeResidual[T], jac DaeJacobian[T], t0 T, y, yp []T, differential []bool, options *Options[T], work []T, pivots []int) (Stats, error) {
	if e := daeStartChecks(t0, y, yp, differential, options, len(work), len(pivots), DaeConsistentStartWorkLen(len(y))); e != nil {
		return Stats{}, e
	}
	return daeStartCore(residual, jac, t0, y, yp, differential, options, work, pivots)
}

// DaeConsistentStartFd is DaeConsistentStart with forward-difference Jacobians; work needs DaeConsistentStartFdWorkLen(n).
func DaeConsistentStartFd[T Float](residual DaeResidual[T], t0 T, y, yp []T, differential []bool, options *Options[T], work []T, pivots []int) (Stats, error) {
	n := len(y)
	if e := daeStartChecks(t0, y, yp, differential, options, len(work), len(pivots), DaeConsistentStartFdWorkLen(n)); e != nil {
		return Stats{}, e
	}
	keep := DaeConsistentStartWorkLen(n)
	base, fd := work[:keep], work[keep:]
	jac := func(t T, y, yp []T, c T, out []T) { daeFdJacobian(residual, t, y, yp, c, out, fd) }
	return daeStartCore(residual, jac, t0, y, yp, differential, options, base, pivots)
}
