package ode

const (
	bdfMaxOrder  = 5
	bdfRows      = bdfMaxOrder + 3
	bdfNewtonTol = 0.01
	bdfNewtonMax = 6
)

// BdfWorkLen returns 2*n*n+23*n dimensionless scalar entries, saturating at maxInt. Negative dimensions return zero; there are no errors. Pivots need n values.
func BdfWorkLen(n int) int {
	if n < 0 {
		return 0
	}
	a := saturatedProduct(saturatedProduct(n, n), 2)
	return a + min(saturatedProduct(n, 23), maxInt-a)
}

// BdfFdWorkLen returns BdfWorkLen(n)+3*n dimensionless scalar entries, saturating at maxInt. Negative dimensions return zero; there are no errors.
func BdfFdWorkLen(n int) int {
	if n < 0 {
		return 0
	}
	a := BdfWorkLen(n)
	return a + min(saturatedProduct(n, 3), maxInt-a)
}

// BdfBandWorkLen returns 2*BandLen(n,kl,ku)+23*n dimensionless scalar entries, saturating at maxInt. Negative dimensions return zero; there are no errors.
func BdfBandWorkLen(n, kl, ku int) int {
	if n < 0 {
		return 0
	}
	a := saturatedProduct(BandLen(n, kl, ku), 2)
	return a + min(saturatedProduct(n, 23), maxInt-a)
}

// bdfShape is a dense matrix (band false) or the band layout of BandLuFactor.
type bdfShape struct {
	band   bool
	kl, ku int
}

func (s bdfShape) length(n int) int {
	if s.band {
		return BandLen(n, s.kl, s.ku)
	}
	return saturatedProduct(n, n)
}

func (s bdfShape) diag(n, j int) int {
	if s.band {
		return s.kl + s.ku + j*(2*s.kl+s.ku+1)
	}
	return j*n + j
}

func bdfGamma[T Float](q int) T {
	var s T
	for j := 1; j <= q; j++ {
		s += T(1) / T(j)
	}
	return s
}

func bdfBinom[T Float](x T, j int) T {
	p := T(1)
	for l := range j {
		p = T(p*(x-T(l))) / T(l+1)
	}
	return p
}

// BdfInterp writes the dense output sum_j C(s+j-1,j)*d_j into out. s=(t-t1)/(t1-t0) is unit-free; order is 1 to 5; d holds order+1 rows of len(out) backward differences in state units, as the observer gives them. InvalidInputError checks s, order, out, d in order.
func BdfInterp[T Float](s T, order int, d, out []T) error {
	if e := checkFinite("s", s); e != nil {
		return e
	}
	if order < 1 || order > bdfMaxOrder {
		return &InvalidInputError{Name: "order", Reason: "must be 1 to 5"}
	}
	n := len(out)
	if n == 0 {
		return &InvalidInputError{Name: "out", Reason: "must hold at least one value"}
	}
	if e := checkLen("d", d, saturatedProduct(n, order+1)); e != nil {
		return e
	}
	clear(out)
	w := T(1)
	for j := 0; j <= order; j++ {
		if j > 0 {
			w = T(w*(s+T(j-1))) / T(j)
		}
		for i := range n {
			out[i] += T(w * d[j*n+i])
		}
	}
	return nil
}

type bdfWs[T Float] struct {
	d, tmp, yp, dc, psi, fv, dl, er, yn, jm, lu []T
	pr                                          []int
}

func newBdfWs[T Float](n, jl int, work []T, piv []int) *bdfWs[T] {
	take := func(m int) []T {
		s := work[:m:m]
		work = work[m:]
		return s
	}
	w := &bdfWs[T]{}
	w.d, w.tmp = take(bdfRows*n), take(bdfRows*n)
	w.yp, w.dc, w.psi, w.fv, w.dl, w.er, w.yn = take(n), take(n), take(n), take(n), take(n), take(n), take(n)
	w.jm, w.lu = take(jl), take(jl)
	w.pr = piv[:n:n]
	return w
}

type bdfCx[T Float] struct {
	shape      bdfShape
	n          int
	atol, rtol T
}

func (w *bdfWs[T]) factor(cx *bdfCx[T], c T) error {
	for i := range w.lu {
		w.lu[i] = -c * w.jm[i]
	}
	for j := range cx.n {
		w.lu[cx.shape.diag(cx.n, j)]++
	}
	if cx.shape.band {
		return BandLuFactor(w.lu, cx.n, cx.shape.kl, cx.shape.ku, w.pr)
	}
	return LuFactor(w.lu, cx.n, w.pr)
}

func (w *bdfWs[T]) solveDl(cx *bdfCx[T]) error {
	if cx.shape.band {
		return BandLuSolve(w.lu, cx.n, cx.shape.kl, cx.shape.ku, w.pr, w.dl)
	}
	return LuSolve(w.lu, cx.n, w.pr, w.dl)
}

// rescale re-evaluates the difference polynomial at nodes spaced rho times as far apart.
func (w *bdfWs[T]) rescale(n, order int, rho T) {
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

func (w *bdfWs[T]) predict(n, order int) {
	for p := range n {
		var y, s T
		for j := 0; j <= order; j++ {
			v := w.d[j*n+p]
			y += v
			s += T(bdfGamma[T](j) * v)
		}
		w.yp[p], w.psi[p] = y, s
	}
}

func (w *bdfWs[T]) newton(f func(T, []T, []T), cx *bdfCx[T], tn, hs T, order int, stats *Stats) uint32 {
	gk := bdfGamma[T](order)
	clear(w.dc)
	var prev T
	have := false
	tol := T(bdfNewtonTol)
	for it := uint32(1); it <= bdfNewtonMax; it++ {
		for i := range w.er {
			w.er[i] = w.yp[i] + w.dc[i]
		}
		f(tn, w.er, w.fv)
		stats.Evaluations = addCalls(stats.Evaluations, 1)
		if !allFinite(w.fv) {
			return 0
		}
		for i := range w.dl {
			w.dl[i] = -(w.dc[i] + T(w.psi[i]-T(hs*w.fv[i]))/gk)
		}
		if w.solveDl(cx) != nil {
			return 0
		}
		for i := range w.dc {
			w.dc[i] += w.dl[i]
		}
		norm := ErrorNorm(w.dl, w.yp, w.yp, cx.atol, cx.rtol)
		if !isFinite(norm) {
			return 0
		}
		var done bool
		if !have {
			done = norm == 0 || norm <= T(tol*T(1e-3))
		} else {
			rate := norm / prev
			if rate >= T(0.95) {
				return 0
			}
			done = T(rate/(1-rate))*norm <= tol
		}
		if done {
			return it
		}
		prev, have = norm, true
	}
	return 0
}

func bdfValidate[T Float](t0, t1 T, y []T, o *Options[T], shape bdfShape, workLen, pivLen, need int) error {
	if e := firstError(checkFinite("t0", t0), checkFinite("t1", t1), checkState(y), o.Validate()); e != nil {
		return e
	}
	n := len(y)
	if shape.band {
		if shape.kl >= n {
			return &InvalidInputError{Name: "kl", Reason: "must be less than n"}
		}
		if shape.ku >= n {
			return &InvalidInputError{Name: "ku", Reason: "must be less than n"}
		}
	}
	if workLen < need {
		return &InvalidInputError{Name: "work", Reason: "is shorter than the length that the function needs"}
	}
	if pivLen < n {
		return &InvalidInputError{Name: "pivots", Reason: "is shorter than the length that the function needs"}
	}
	return nil
}

type bdfCtl[T Float] struct {
	t, h    T
	order   int
	equal   int
	fresh   bool
	luC     T
	hasLuC  bool
	jacCall uint32
}

type bdfJac[T Float] func(f func(T, []T, []T), t T, y, f0, j []T) error

type bdfEnv[T Float] struct {
	f   func(T, []T, []T)
	jac bdfJac[T]
	obs func(T, T, int, []T)
	cx  bdfCx[T]
	o   *Options[T]
}

func (v *bdfEnv[T]) renew(w *bdfWs[T], st *bdfCtl[T], stats *Stats) error {
	n := v.cx.n
	v.f(st.t, w.d[:n], w.fv)
	if e := v.jac(v.f, st.t, w.d[:n], w.fv, w.jm); e != nil {
		return e
	}
	stats.Jacobians++
	stats.Evaluations = addCalls(stats.Evaluations, st.jacCall+1)
	st.fresh, st.hasLuC = true, false
	return nil
}

func (v *bdfEnv[T]) newtonFailed(w *bdfWs[T], st *bdfCtl[T], stats *Stats) error {
	stats.Rejected++
	if st.fresh {
		st.h *= T(0.5)
		w.rescale(v.cx.n, st.order, T(0.5))
		st.equal, st.hasLuC = 0, false
		return nil
	}
	return v.renew(w, st, stats)
}

func (v *bdfEnv[T]) rejected(w *bdfWs[T], st *bdfCtl[T], stats *Stats, en T) error {
	stats.Rejected++
	fac := T(0.2)
	if isFinite(en) {
		fac = fmax(T(0.2), T(T(0.9)*powf(en, -T(1)/T(st.order+1))))
	}
	fac = fmin(fac, T(0.9))
	st.h *= fac
	w.rescale(v.cx.n, st.order, fac)
	st.equal = 0
	if st.fresh {
		return nil
	}
	return v.renew(w, st, stats)
}

func (v *bdfEnv[T]) correct(w *bdfWs[T], st *bdfCtl[T], stats *Stats, tn T) bool {
	w.predict(v.cx.n, st.order)
	c := st.h / bdfGamma[T](st.order)
	moved := !st.hasLuC || abs(c/st.luC-1) > T(0.25)
	if moved {
		st.luC, st.hasLuC = c, true
		if w.factor(&v.cx, c) != nil {
			return false
		}
	}
	return w.newton(v.f, &v.cx, tn, st.h, st.order, stats) != 0
}

// attempt returns true when the run is done.
func (v *bdfEnv[T]) attempt(w *bdfWs[T], st *bdfCtl[T], stats *Stats, t1 T) (bool, error) {
	n := v.cx.n
	if stats.Steps >= v.o.MaxSteps {
		return false, &TooManyStepsError[T]{T: st.t}
	}
	if abs(st.h) <= T(T(16)*epsilon[T]())*abs(st.t) {
		return false, &StepSizeTooSmallError[T]{T: st.t, H: st.h}
	}
	last := abs(st.h) >= abs(t1-st.t)
	if last && st.h != t1-st.t {
		w.rescale(n, st.order, (t1-st.t)/st.h)
		st.h = t1 - st.t
		st.equal = 0
	}
	stats.Steps++
	tn := st.t + st.h
	if last {
		tn = t1
	}
	if !v.correct(w, st, stats, tn) {
		return false, v.newtonFailed(w, st, stats)
	}
	k := st.order
	inv := T(1) / T(T(k+1)*bdfGamma[T](k))
	for i := range n {
		w.er[i] = T(w.dc[i] * inv)
		w.yn[i] = w.yp[i] + w.dc[i]
	}
	en := ErrorNorm(w.er, w.d[:n], w.yn, v.cx.atol, v.cx.rtol)
	if !atMost(en, 1) || !allFinite(w.yn) {
		return false, v.rejected(w, st, stats, en)
	}
	stats.Accepted++
	w.updateDiffs(n, k)
	if v.obs != nil {
		v.obs(st.t, tn, k, w.d[:(k+1)*n])
	}
	st.t = tn
	st.equal++
	st.fresh = false
	if last {
		return true, nil
	}
	v.nextStep(w, st, en)
	return false, nil
}

func (v *bdfEnv[T]) nextStep(w *bdfWs[T], st *bdfCtl[T], en T) {
	n := v.cx.n
	fac := T(1)
	if st.equal > st.order {
		order, best := w.selectOrder(&v.cx, st.order, en)
		st.order = order
		fac = fmin(T(T(0.9)*best), T(10))
		if fac < T(1.2) && fac >= 1 {
			fac = 1
		}
	}
	hn := fmin(T(abs(st.h)*fac), v.o.MaxStep)
	rho := hn / abs(st.h)
	if rho != 1 {
		w.rescale(n, st.order, rho)
		if st.h > 0 {
			st.h = hn
		} else {
			st.h = -hn
		}
		st.equal = 0
	}
}

func (w *bdfWs[T]) updateDiffs(n, order int) {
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

func (w *bdfWs[T]) rowError(cx *bdfCx[T], row, q int) T {
	sc := T(1) / T(T(q+1)*bdfGamma[T](q))
	for i := range cx.n {
		w.er[i] = T(w.d[row*cx.n+i] * sc)
	}
	return ErrorNorm(w.er, w.yn, w.yn, cx.atol, cx.rtol)
}

func bdfRate[T Float](e T, q int) T {
	if e == 0 {
		return 10
	}
	return powf(e, -T(1)/T(q+1))
}

func (w *bdfWs[T]) selectOrder(cx *bdfCx[T], k int, en T) (int, T) {
	best, rate := k, bdfRate(en, k)
	if k > 1 {
		if v := bdfRate(w.rowError(cx, k, k-1), k-1); v > rate {
			best, rate = k-1, v
		}
	}
	if k < bdfMaxOrder {
		if v := bdfRate(w.rowError(cx, k+2, k+1), k+1); v > rate {
			best, rate = k+1, v
		}
	}
	return best, rate
}

func bdfFirstStep[T Float](f func(T, []T, []T), t0, t1 T, y []T, o *Options[T], w *bdfWs[T], stats *Stats) (T, error) {
	h0 := o.FirstStep
	if !above(h0, 0) {
		stats.Evaluations++
		var e error
		h0, e = InitialStep(f, t0, t1, y, w.fv, 1, o, w.tmp)
		if e != nil {
			return 0, e
		}
	}
	return fmin(h0, o.MaxStep), nil
}

func bdfDrive[T Float](f func(T, []T, []T), jac bdfJac[T], obs func(T, T, int, []T), shape bdfShape, t0, t1 T, y []T, o *Options[T], work []T, pivots []int, jacCalls uint32) (Stats, error) {
	n := len(y)
	jl := shape.length(n)
	need := addInt(saturatedProduct(jl, 2), saturatedProduct(n, 23))
	if e := bdfValidate(t0, t1, y, o, shape, len(work), len(pivots), need); e != nil {
		return Stats{}, e
	}
	var stats Stats
	if t1 == t0 {
		return stats, nil
	}
	w := newBdfWs(n, jl, work, pivots)
	f(t0, y, w.fv)
	stats.Evaluations = 1
	if !allFinite(w.fv) {
		return stats, &NonFiniteValueError[T]{T: t0}
	}
	h0, e := bdfFirstStep(f, t0, t1, y, o, w, &stats)
	if e != nil {
		return stats, e
	}
	h := h0
	if !above(t1, t0) {
		h = -h0
	}
	clear(w.d)
	copy(w.d[:n], y)
	for i := range n {
		w.d[n+i] = T(h * w.fv[i])
	}
	if e := jac(f, t0, y, w.fv, w.jm); e != nil {
		return stats, e
	}
	stats.Jacobians++
	stats.Evaluations = addCalls(stats.Evaluations, jacCalls)
	st := &bdfCtl[T]{t: t0, h: h, order: 1, fresh: true, jacCall: jacCalls}
	env := &bdfEnv[T]{f: f, jac: jac, obs: obs, cx: bdfCx[T]{shape: shape, n: n, atol: o.Atol, rtol: o.Rtol}, o: o}
	for {
		done, e := env.attempt(w, st, &stats, t1)
		if e != nil {
			return stats, e
		}
		if done {
			break
		}
	}
	copy(y, w.d[:n])
	return stats, nil
}

// atMost reports a <= b and is false when either value is NaN.
func atMost[T Float](a, b T) bool { return a <= b }

// above reports a > b and is false when either value is NaN.
func above[T Float](a, b T) bool { return a > b }

func addInt(a, b int) int { return a + min(b, maxInt-a) }

func bdfExact[T Float](jac func(T, []T, []T)) bdfJac[T] {
	return func(_ func(T, []T, []T), t T, y, _, j []T) error { jac(t, y, j); return nil }
}

// Bdf integrates y'=f(t,y) with BDF of variable order 1 to 5, simplified Newton and RMS error <=1. t0,t1 and step limits have time units; y has state units; jac writes row-major df/dy. InvalidInputError checks t0,t1,y,options,work,pivots in order; work needs BdfWorkLen(n) and pivots n. Runtime errors are NonFiniteValueError, TooManyStepsError and StepSizeTooSmallError. Accepted states do not remain in y on failure.
func Bdf[T Float](f func(T, []T, []T), jac func(T, []T, []T), t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return bdfDrive(f, bdfExact(jac), nil, bdfShape{}, t0, t1, y, options, work, pivots, 0)
}

// BdfObserve is Bdf and calls obs(t0, t1, order, d) for each accepted step; d holds order+1 rows of n backward differences at t1 and is valid only during the call. Use BdfInterp for dense output.
func BdfObserve[T Float](f func(T, []T, []T), jac func(T, []T, []T), obs func(T, T, int, []T), t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return bdfDrive(f, bdfExact(jac), obs, bdfShape{}, t0, t1, y, options, work, pivots, 0)
}

// BdfFd integrates with Bdf and forward-difference Jacobians h=sqrt(eps)*max(abs(x),1); work needs BdfFdWorkLen(n). Errors are those of Bdf.
func BdfFd[T Float](f func(T, []T, []T), t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	n := len(y)
	if len(work) < BdfFdWorkLen(n) {
		if e := bdfValidate(t0, t1, y, options, bdfShape{}, len(work), len(pivots), BdfFdWorkLen(n)); e != nil {
			return Stats{}, e
		}
	}
	keep := BdfWorkLen(n)
	base, fd := work[:keep], work[keep:]
	jt, fdw := fd[:n], fd[n:3*n]
	jac := func(f func(T, []T, []T), t T, y, f0, j []T) error { return FdJacobian(f, t, y, f0, j, jt, fdw) }
	calls := uint32(min(uint64(n), uint64(^uint32(0)-1))) + 1
	return bdfDrive(f, jac, nil, bdfShape{}, t0, t1, y, options, base, pivots, calls)
}

// BdfBand integrates with Bdf and a banded Jacobian with kl sub-diagonals and ku super-diagonals; jac writes df_i/dy_j at ab[(kl+ku+i-j)+j*(2*kl+ku+1)]. work needs BdfBandWorkLen(n,kl,ku). InvalidInputError also checks kl<n and ku<n after options.
func BdfBand[T Float](f func(T, []T, []T), jac func(T, []T, []T), kl, ku int, t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return bdfDrive(f, bdfExact(jac), nil, bdfShape{band: true, kl: kl, ku: ku}, t0, t1, y, options, work, pivots, 0)
}

// BdfFixed takes steps fixed steps of size h (time units) with fixed order from order+1 states in hist (oldest first, n values each, state units) starting at t0 and writes the final state to y. It is meant for measuring the order. InvalidInputError checks t0, h, order, y, hist, work, pivots in order; a Newton failure returns TooManyStepsError.
func BdfFixed[T Float](order int, steps uint32, f func(T, []T, []T), jac func(T, []T, []T), t0, h T, hist, y, work []T, pivots []int) error {
	if e := firstError(checkFinite("t0", t0), checkFinite("h", h)); e != nil {
		return e
	}
	if h == 0 {
		return &InvalidInputError{Name: "h", Reason: "must not be 0"}
	}
	if order < 1 || order > bdfMaxOrder {
		return &InvalidInputError{Name: "order", Reason: "must be 1 to 5"}
	}
	if e := checkState(y); e != nil {
		return e
	}
	n := len(y)
	if e := firstError(checkLen("hist", hist, saturatedProduct(n, order+1)), checkLen("work", work, BdfWorkLen(n)), checkLen("pivots", pivots, n)); e != nil {
		return e
	}
	w := newBdfWs(n, n*n, work, pivots)
	cx := &bdfCx[T]{n: n, atol: 1}
	clear(w.d)
	copy(w.tmp[:(order+1)*n], hist[:(order+1)*n])
	for j := 0; j <= order; j++ {
		copy(w.d[j*n:(j+1)*n], w.tmp[(order-j)*n:(order-j+1)*n])
		for k := 0; k < order*n; k++ {
			w.tmp[k] = w.tmp[k+n] - w.tmp[k]
		}
	}
	tol := T(T(16) * epsilon[T]())
	t := t0 + T(h*T(order))
	for range steps {
		tn := t + h
		w.predict(n, order)
		if !w.newtonFixed(f, jac, cx, tn, h, order, tol) {
			return &TooManyStepsError[T]{T: t}
		}
		for p := range n {
			w.d[(order+1)*n+p] = w.dc[p]
			for j := order; j >= 0; j-- {
				w.d[j*n+p] += w.d[(j+1)*n+p]
			}
		}
		t = tn
	}
	copy(y, w.d[:n])
	return nil
}

func (w *bdfWs[T]) newtonFixed(f func(T, []T, []T), jac func(T, []T, []T), cx *bdfCx[T], tn, h T, order int, tol T) bool {
	gk := bdfGamma[T](order)
	clear(w.dc)
	for range 20 {
		for i := range w.er {
			w.er[i] = w.yp[i] + w.dc[i]
		}
		f(tn, w.er, w.fv)
		jac(tn, w.er, w.jm)
		if w.factor(cx, h/gk) != nil {
			return false
		}
		for i := range w.dl {
			w.dl[i] = -(w.dc[i] + T(w.psi[i]-T(h*w.fv[i]))/gk)
		}
		if w.solveDl(cx) != nil {
			return false
		}
		var size T
		for i := range w.dc {
			w.dc[i] += w.dl[i]
			size = fmax(size, abs(w.dl[i])/fmax(abs(w.yp[i]), 1))
		}
		if size <= tol {
			return true
		}
	}
	return false
}
