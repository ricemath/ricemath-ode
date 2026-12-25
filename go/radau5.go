package ode

// Radau5WorkLen returns 6*n*n+16*n dimensionless scalar entries, saturating at maxInt. Negative dimensions return zero; there are no errors. Pivots need 3*n values.
func Radau5WorkLen(n int) int {
	if n < 0 {
		return 0
	}
	a := saturatedProduct(saturatedProduct(n, n), 6)
	return a + min(saturatedProduct(n, 16), maxInt-a)
}

// Radau5FdWorkLen returns Radau5WorkLen(n)+3*n dimensionless scalar entries, saturating at maxInt. Negative dimensions return zero; there are no errors.
func Radau5FdWorkLen(n int) int {
	if n < 0 {
		return 0
	}
	base := Radau5WorkLen(n)
	return base + min(saturatedProduct(n, 3), maxInt-base)
}

// Radau5Tableau returns the nodes c and the matrix A of Radau IIA with 3 stages, computed from the definition; values are unit-free. There are no errors.
func Radau5Tableau[T Float]() ([3]T, [3][3]T) {
	k := newRadauCoef[T]()
	return k.c, [3][3]T(k.a)
}

// Radau5Interp writes the collocation polynomial y0+sum_j L_j(theta)*z_j at theta=(t-t0)/h (unit-free) into out. z holds 3*n stage increments in state units, stage after stage. InvalidInputError checks theta, y0, z, out in order.
func Radau5Interp[T Float](theta T, y0, z, out []T) error {
	if e := firstError(checkFinite("theta", theta), checkState(y0)); e != nil {
		return e
	}
	n := len(y0)
	if e := firstError(checkLen("z", z, saturatedProduct(n, 3)), checkLen("out", out, n)); e != nil {
		return e
	}
	k := newRadauCoef[T]()
	w := k.basis(theta)
	for p := range n {
		out[p] = y0[p] + radauDot(w, [3]T{z[p], z[n+p], z[2*n+p]})
	}
	return nil
}

// radauWs splits the work memory into the named parts.
type radauWs[T Float] struct {
	z, r, fs, tmp, f0, e, y1, ys, jm, er, ec []T
	pr, pc                                   []int
}

func newRadauWs[T Float](n int, work []T, piv []int) *radauWs[T] {
	take := func(m int) []T {
		s := work[:m:m]
		work = work[m:]
		return s
	}
	w := &radauWs[T]{}
	w.z, w.r, w.fs, w.tmp = take(3*n), take(3*n), take(3*n), take(3*n)
	w.f0, w.e, w.y1, w.ys = take(n), take(n), take(n), take(n)
	w.jm, w.er, w.ec = take(n*n), take(n*n), take(4*n*n)
	w.pr, w.pc = piv[:n:n], piv[n:3*n:3*n]
	return w
}

type radauCx[T Float] struct {
	coef       radauCoef[T]
	mass       []T
	n          int
	atol, rtol T
}

func (c *radauCx[T]) massAt(i, j int) T {
	if c.mass == nil {
		if i == j {
			return 1
		}
		return 0
	}
	return c.mass[i*c.n+j]
}

func (c *radauCx[T]) applyM(x, out []T) {
	if c.mass == nil {
		copy(out, x)
		return
	}
	n := c.n
	for i := range n {
		var s T
		for j := range n {
			s += T(c.mass[i*n+j] * x[j])
		}
		out[i] = s
	}
}

func radauGet3[T Float](s []T, n, p int) [3]T { return [3]T{s[p], s[n+p], s[2*n+p]} }
func radauPut3[T Float](s []T, n, p int, v [3]T) {
	s[p], s[n+p], s[2*n+p] = v[0], v[1], v[2]
}

func (w *radauWs[T]) factor(cx *radauCx[T], h T) error {
	n := cx.n
	g := cx.coef.gamma / h
	for i := range n {
		for j := range n {
			w.er[i*n+j] = T(g*cx.massAt(i, j)) - w.jm[i*n+j]
		}
	}
	if e := LuFactor(w.er, n, w.pr); e != nil {
		return e
	}
	cb := cx.coef.cb
	for i := range 2 * n {
		bi, ii := i/n, i%n
		for j := range 2 * n {
			bj, jj := j/n, j%n
			var jac T
			if bi == bj {
				jac = w.jm[ii*n+jj]
			}
			w.ec[i*2*n+j] = T(T(cb[bi][bj]/h)*cx.massAt(ii, jj)) - jac
		}
	}
	return LuFactor(w.ec, 2*n, w.pc)
}

func (w *radauWs[T]) stageF(f func(T, []T, []T), cx *radauCx[T], t, h T, y []T) {
	n := cx.n
	for s := range 3 {
		zi := w.z[s*n : (s+1)*n]
		for i := range n {
			w.ys[i] = y[i] + zi[i]
		}
		f(t+T(cx.coef.c[s]*h), w.ys, w.fs[s*n:(s+1)*n])
	}
}

func (w *radauWs[T]) residual(cx *radauCx[T], h T) {
	n := cx.n
	for s := range 3 {
		cx.applyM(w.z[s*n:(s+1)*n], w.tmp[s*n:(s+1)*n])
	}
	for p := range n {
		bz := radauApply(&cx.coef.b, radauGet3(w.tmp, n, p))
		fv := radauGet3(w.fs, n, p)
		var r [3]T
		for k := range 3 {
			r[k] = fv[k] - bz[k]/h
		}
		radauPut3(w.r, n, p, radauApply(&cx.coef.ti, r))
	}
}

func (w *radauWs[T]) solveUpdate(cx *radauCx[T]) error {
	n := cx.n
	if e := LuSolve(w.er, n, w.pr, w.r[:n]); e != nil {
		return e
	}
	if e := LuSolve(w.ec, 2*n, w.pc, w.r[n:]); e != nil {
		return e
	}
	for p := range n {
		radauPut3(w.r, n, p, radauApply(&cx.coef.t, radauGet3(w.r, n, p)))
	}
	for i := range w.z {
		w.z[i] += w.r[i]
	}
	return nil
}

func radauScaledRMS[T Float](dz, y []T, atol, rtol T) T {
	var sum T
	count := uint32(0)
	for off := 0; off+len(y) <= len(dz); off += len(y) {
		for i, yi := range y {
			s := dz[off+i] / (atol + T(rtol*abs(yi)))
			sum += T(s * s)
			count++
		}
	}
	return sqrt(sum / fromU32[T](max(count, 1)))
}

func allFinite[T Float](v []T) bool {
	for _, x := range v {
		if !isFinite(x) {
			return false
		}
	}
	return true
}

// newton returns the iteration count, or zero when it failed.
func (w *radauWs[T]) newton(f func(T, []T, []T), cx *radauCx[T], t, h T, y []T) uint32 {
	var prev T
	for k := uint32(0); k < 8; k++ {
		w.stageF(f, cx, t, h, y)
		if !allFinite(w.fs) {
			return 0
		}
		w.residual(cx, h)
		if w.solveUpdate(cx) != nil {
			return 0
		}
		d := radauScaledRMS(w.r, y, cx.atol, cx.rtol)
		floor := radauScaledRMS(w.r, y, cx.atol, 1)
		if !isFinite(d) {
			return 0
		}
		theta := d / prev
		slow := k > 0 && theta >= T(0.9)
		done := floor <= T(T(16)*epsilon[T]()) || d <= T(1e-4) ||
			(k > 0 && theta < 1 && T(d*theta)/(1-theta) <= T(1e-2))
		if done {
			return k + 1
		}
		if slow {
			return 0
		}
		prev = d
	}
	return 0
}

func (w *radauWs[T]) estimate(f func(T, []T, []T), cx *radauCx[T], t, h T, y []T) error {
	n := cx.n
	w.stageF(f, cx, t, h, y)
	l := cx.coef.l0
	for p := range n {
		fv := radauGet3(w.fs, n, p)
		w.e[p] = w.f0[p] - (T(T(l[0]*fv[0])+T(l[1]*fv[1])) + T(l[2]*fv[2]))
	}
	return LuSolve(w.er, n, w.pr, w.e)
}

func (w *radauWs[T]) guess(cx *radauCx[T], ratio T, have bool) {
	n := cx.n
	if !have {
		clear(w.z)
		return
	}
	for p := range n {
		old := radauGet3(w.z, n, p)
		var nv [3]T
		for k, ci := range cx.coef.c {
			b := cx.coef.basis(1 + T(ci*ratio))
			nv[k] = radauDot(b, old) - old[2]
		}
		radauPut3(w.tmp, n, p, nv)
	}
	copy(w.z, w.tmp)
}

func radauNextFactor[T Float](en T, rejectedLast bool) T {
	fac := T(8)
	if en != 0 {
		fac = fmin(T(8), fmax(T(0.2), T(T(0.9)*powf(en, -T(0.25)))))
	}
	if rejectedLast {
		return fmin(fac, 1)
	}
	return fac
}

type radauJac[T Float] func(f func(T, []T, []T), t T, y, f0, j []T) error

func radauValidate[T Float](mass []T, t0, t1 T, y []T, o *Options[T], workLen, pivLen int) error {
	n := len(y)
	if e := firstError(checkFinite("t0", t0), checkFinite("t1", t1), checkState(y), o.Validate()); e != nil {
		return e
	}
	if mass != nil {
		if e := checkLen("mass", mass, saturatedProduct(n, n)); e != nil {
			return e
		}
		if !allFinite(mass) {
			return &InvalidInputError{Name: "mass", Reason: "must be finite"}
		}
	}
	return firstError(radauLen("work", workLen, Radau5WorkLen(n)), radauLen("pivots", pivLen, saturatedProduct(n, 3)))
}

func radauLen(name string, have, need int) error {
	if have < need {
		return &InvalidInputError{Name: name, Reason: "is shorter than the length that the function needs"}
	}
	return nil
}

func radauFirstStep[T Float](f func(T, []T, []T), t0, t1 T, y []T, o *Options[T], ws *radauWs[T], stats *Stats) (T, error) {
	h := o.FirstStep
	if !above(h, 0) {
		stats.Evaluations++
		var e error
		h, e = InitialStep(f, t0, t1, y, ws.f0, 3, o, ws.tmp)
		if e != nil {
			return 0, e
		}
	}
	return fmin(h, o.MaxStep), nil
}

func radauDrive[T Float](f func(T, []T, []T), jac radauJac[T], obs func(T, T, []T, []T), mass []T, t0, t1 T, y []T, o *Options[T], work []T, pivots []int, jacCalls uint32) (Stats, error) {
	n := len(y)
	if e := radauValidate(mass, t0, t1, y, o, len(work), len(pivots)); e != nil {
		return Stats{}, e
	}
	var stats Stats
	if t1 == t0 {
		return stats, nil
	}
	ws := newRadauWs(n, work, pivots)
	cx := &radauCx[T]{coef: newRadauCoef[T](), mass: mass, n: n, atol: o.Atol, rtol: o.Rtol}
	f(t0, y, ws.f0)
	stats.Evaluations = 1
	if !allFinite(ws.f0) {
		return stats, &NonFiniteValueError[T]{T: t0}
	}
	h, e := radauFirstStep(f, t0, t1, y, o, ws, &stats)
	if e != nil {
		return stats, e
	}
	r := &radauRun[T]{f: f, jac: jac, obs: obs, cx: cx, ws: ws, o: o, stats: &stats, jacCalls: jacCalls, t: t0, h: h, t1: t1}
	for {
		done, e := r.step(y)
		if e != nil || done {
			return stats, e
		}
	}
}

type radauRun[T Float] struct {
	f                                func(T, []T, []T)
	jac                              radauJac[T]
	obs                              func(T, T, []T, []T)
	cx                               *radauCx[T]
	ws                               *radauWs[T]
	o                                *Options[T]
	stats                            *Stats
	jacCalls                         uint32
	t, h, prevH, t1                  T
	jacValid, rejectedLast, havePrev bool
}

// step runs one attempted step; done is true when t1 is reached.
func (r *radauRun[T]) step(y []T) (bool, error) {
	ws, stats := r.ws, r.stats
	if stats.Steps >= r.o.MaxSteps {
		return false, &TooManyStepsError[T]{T: r.t}
	}
	if r.h <= T(T(16)*epsilon[T]())*abs(r.t) {
		return false, &StepSizeTooSmallError[T]{T: r.t, H: r.h}
	}
	last := r.h >= abs(r.t1-r.t)
	tn := r.t - r.h
	if r.t1 > r.t {
		tn = r.t + r.h
	}
	if last {
		tn = r.t1
	}
	hs := tn - r.t
	stats.Steps++
	fresh := !r.jacValid
	if fresh {
		if e := r.jac(r.f, r.t, y, ws.f0, ws.jm); e != nil {
			return false, e
		}
		stats.Jacobians++
		stats.Evaluations = addCalls(stats.Evaluations, r.jacCalls)
		r.jacValid = true
	}
	ws.guess(r.cx, hs/r.prevH, r.havePrev)
	var iters uint32
	if ws.factor(r.cx, hs) == nil {
		iters = ws.newton(r.f, r.cx, r.t, hs, y)
	}
	if iters == 0 {
		stats.Rejected++
		stats.Evaluations = addCalls(stats.Evaluations, 3)
		r.jacValid, r.rejectedLast, r.havePrev = fresh, true, false
		r.h = abs(hs) * T(0.5)
		return false, nil
	}
	stats.Evaluations = addCalls(stats.Evaluations, 3*(iters+1))
	return r.finish(y, tn, hs, iters, last)
}

func (r *radauRun[T]) finish(y []T, tn, hs T, iters uint32, last bool) (bool, error) {
	ws, n := r.ws, len(y)
	if e := ws.estimate(r.f, r.cx, r.t, hs, y); e != nil {
		return false, e
	}
	n3 := ws.z[2*n : 3*n]
	for i := range n {
		ws.y1[i] = y[i] + n3[i]
	}
	en := ErrorNorm(ws.e, y, ws.y1, r.o.Atol, r.o.Rtol)
	if !atMost(en, 1) || !allFinite(ws.y1) {
		r.stats.Rejected++
		r.h = abs(hs) * radauNextFactor(en, true)
		r.jacValid, r.rejectedLast, r.havePrev = true, true, false
		return false, nil
	}
	r.stats.Accepted++
	if r.obs != nil {
		r.obs(r.t, tn, y, ws.z)
	}
	copy(y, ws.y1)
	copy(ws.f0, ws.fs[2*n:3*n])
	r.t = tn
	if last {
		return true, nil
	}
	r.h = fmin(T(abs(hs)*radauNextFactor(en, r.rejectedLast)), r.o.MaxStep)
	r.jacValid, r.rejectedLast, r.havePrev, r.prevH = iters <= 3, false, true, hs
	return false, nil
}

func radauExact[T Float](jac func(T, []T, []T)) radauJac[T] {
	return func(_ func(T, []T, []T), t T, y, _, j []T) error { jac(t, y, j); return nil }
}

// Radau5 integrates M y'=f with RMS error <=1 and step factor clamp(0.9*error^(-1/4),0.2,8). t0,t1 and step limits have time units; y has state units; jac writes row-major df/dy. InvalidInputError checks t0,t1,y,options,work,pivots in order; work needs Radau5WorkLen(n) and pivots 3*n. Runtime errors are NonFiniteValueError, SingularMatrixError, TooManyStepsError and StepSizeTooSmallError. Accepted states remain in y on failure.
func Radau5[T Float](f func(T, []T, []T), jac func(T, []T, []T), t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return radauDrive(f, radauExact(jac), nil, nil, t0, t1, y, options, work, pivots, 0)
}

// Radau5Observe is Radau5 and calls obs(t0, t1, y0, z) for each accepted step, before y changes; z holds the 3*n stage increments and is valid only during the call. Use Radau5Interp for dense output.
func Radau5Observe[T Float](f func(T, []T, []T), jac func(T, []T, []T), obs func(T, T, []T, []T), t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return radauDrive(f, radauExact(jac), obs, nil, t0, t1, y, options, work, pivots, 0)
}

// Radau5Mass solves M y'=f with the row-major n*n matrix mass; a singular mass gives equations of index 1. Other rules are those of Radau5. InvalidInputError also checks mass length and finiteness after options.
func Radau5Mass[T Float](f func(T, []T, []T), jac func(T, []T, []T), mass []T, t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return radauDrive(f, radauExact(jac), nil, mass, t0, t1, y, options, work, pivots, 0)
}

func radauFd[T Float](f func(T, []T, []T), mass []T, t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	n := len(y)
	if e := radauLen("work", len(work), Radau5FdWorkLen(n)); e != nil {
		return Stats{}, e
	}
	jt, fdw, base := work[:n], work[n:3*n], work[3*n:]
	jac := func(f func(T, []T, []T), t T, y, f0, j []T) error { return FdJacobian(f, t, y, f0, j, jt, fdw) }
	calls := uint32(min(uint64(n), uint64(^uint32(0)-1))) + 1
	return radauDrive(f, jac, nil, mass, t0, t1, y, options, base, pivots, calls)
}

// Radau5Fd integrates with Radau5 and forward-difference Jacobians h=sqrt(eps)*max(abs(x),1); work needs Radau5FdWorkLen(n). Errors are those of Radau5.
func Radau5Fd[T Float](f func(T, []T, []T), t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return radauFd(f, nil, t0, t1, y, options, work, pivots)
}

// Radau5MassFd integrates M y'=f with a forward-difference Jacobian; see Radau5Mass and Radau5Fd.
func Radau5MassFd[T Float](f func(T, []T, []T), mass []T, t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error) {
	return radauFd(f, mass, t0, t1, y, options, work, pivots)
}
