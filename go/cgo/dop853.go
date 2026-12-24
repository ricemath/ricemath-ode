//go:build cgo && ricemath_capi

package odecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#include "ricemath_ode.h"
extern void goRHS64(double, double*, double*, size_t, uintptr_t);
extern double goEvent64(double, double*, size_t, uintptr_t);
static void dopRhs(double t, const double *y, double *d, size_t n, void *h) { goRHS64(t, (double*)y, d, n, (uintptr_t)h); }
static double dopEvent(double t, const double *y, size_t n, void *h) { return goEvent64(t, (double*)y, n, (uintptr_t)h); }
static int32_t dopStep(uintptr_t h, double t, double s, const double *y, size_t n, double *k, size_t kl, double *yn, double *e5, double *e3, rm_ode_error_detail *d) { return rm_ode_dop853_step(dopRhs, (void*)h, t, s, y, n, k, kl, yn, e5, e3, d); }
static int32_t dopPrepare(uintptr_t h, double t, double s, const double *y, size_t n, const double *yn, double *k, size_t kl, double *rc, size_t rl, rm_ode_error_detail *d) { return rm_ode_dop853_dense_prepare(dopRhs, (void*)h, t, s, y, n, yn, k, kl, rc, rl, d); }
static int32_t dopSolve(uintptr_t h, double t0, double t1, double *y, size_t n, const rm_ode_options *o, double *w, size_t nw, rm_ode_stats *st, rm_ode_error_detail *d) { return rm_ode_dop853_solve(dopRhs, (void*)h, t0, t1, y, n, o, w, nw, st, d); }
static int32_t dopDense(uintptr_t h, double t0, double *y, size_t n, const double *to, size_t nt, double *yo, size_t ny, const rm_ode_options *o, double *w, size_t nw, rm_ode_stats *st, rm_ode_error_detail *d) { return rm_ode_dop853_solve_dense(dopRhs, (void*)h, t0, y, n, to, nt, yo, ny, o, w, nw, st, d); }
static int32_t dopEventSolve(uintptr_t h, double t0, double t1, double *y, size_t n, const rm_ode_options *o, double *w, size_t nw, rm_ode_event *ev, rm_ode_error_detail *d) { return rm_ode_dop853_solve_event(dopRhs, dopEvent, (void*)h, t0, t1, y, n, o, w, nw, ev, d); }
*/
import "C"

import (
	"runtime/cgo"

	ode "ricemath.com/ode"
)

func dop853Options(o *ode.Options[float64]) C.rm_ode_options {
	if o == nil {
		d := DefaultOptions[float64]()
		o = &d
	}
	return C.rm_ode_options{rtol: C.double(o.Rtol), atol: C.double(o.Atol), first_step: C.double(o.FirstStep), max_step: C.double(o.MaxStep), max_steps: C.uint32_t(o.MaxSteps)}
}

func dop853Stats(s C.rm_ode_stats) ode.Stats {
	return ode.Stats{Steps: uint32(s.steps), Accepted: uint32(s.accepted), Rejected: uint32(s.rejected), Evaluations: uint32(s.evaluations), Jacobians: uint32(s.jacobians)}
}

// detailed runs a C call that fills an error detail and converts its status.
func detailed(f func(d *C.rm_ode_error_detail) C.int32_t) error {
	var d C.rm_ode_error_detail
	return statusError[float64](f(&d), &d)
}

// Dop853WorkLen returns the work length of the DOP853 drivers for n equations, in elements.
func Dop853WorkLen(n int) int {
	var out C.size_t
	if n < 0 {
		return 0
	}
	_ = detailed(func(d *C.rm_ode_error_detail) C.int32_t { return C.rm_ode_dop853_work_len(C.size_t(n), &out, d) })
	return int(min(uint64(out), uint64(^uint(0)>>1)))
}

// Dop853Step takes one step of size h; k holds the 13 stages (k[0:n] is f(t, y) on entry).
func Dop853Step(f func(float64, []float64, []float64), t, h float64, y, k, yNew, err5, err3 []float64) error {
	cb := &callbacks[float64]{rhs: f}
	var d C.rm_ode_error_detail
	h2 := cgo.NewHandle(cb)
	code := C.dopStep(C.uintptr_t(h2), C.double(t), C.double(h), (*C.double)(pointer(y)), C.size_t(len(y)), (*C.double)(pointer(k)), C.size_t(len(k)), (*C.double)(pointer(yNew)), (*C.double)(pointer(err5)), (*C.double)(pointer(err3)), &d)
	h2.Delete()
	if cb.panicValue != nil {
		panic(cb.panicValue)
	}
	return statusError[float64](code, &d)
}

// Dop853ErrorNorm returns the scaled error norm of a step; a value of at most 1 is accepted.
func Dop853ErrorNorm(err5, err3, y0, y1 []float64, atol, rtol float64) (float64, error) {
	var out C.double
	e := detailed(func(d *C.rm_ode_error_detail) C.int32_t {
		return C.rm_ode_dop853_error_norm((*C.double)(pointer(err5)), (*C.double)(pointer(err3)), (*C.double)(pointer(y0)), (*C.double)(pointer(y1)), C.size_t(len(y0)), C.double(atol), C.double(rtol), &out, d)
	})
	return float64(out), e
}

// Dop853DensePrepare fills the dense output coefficients rc of one step; k holds 16 stages.
func Dop853DensePrepare(f func(float64, []float64, []float64), t, h float64, y, yNew, k, rc []float64) error {
	cb := &callbacks[float64]{rhs: f}
	var d C.rm_ode_error_detail
	h2 := cgo.NewHandle(cb)
	code := C.dopPrepare(C.uintptr_t(h2), C.double(t), C.double(h), (*C.double)(pointer(y)), C.size_t(len(y)), (*C.double)(pointer(yNew)), (*C.double)(pointer(k)), C.size_t(len(k)), (*C.double)(pointer(rc)), C.size_t(len(rc)), &d)
	h2.Delete()
	if cb.panicValue != nil {
		panic(cb.panicValue)
	}
	return statusError[float64](code, &d)
}

// Dop853DenseEval evaluates the dense output of a step that began at t0 with size h, at time t.
func Dop853DenseEval(t0, h float64, y0, rc []float64, t float64, out []float64) error {
	return detailed(func(d *C.rm_ode_error_detail) C.int32_t {
		return C.rm_ode_dop853_dense_eval(C.double(t0), C.double(h), (*C.double)(pointer(y0)), C.size_t(len(y0)), (*C.double)(pointer(rc)), C.size_t(len(rc)), C.double(t), (*C.double)(pointer(out)), C.size_t(len(out)), d)
	})
}

// Dop853Solve integrates y from t0 to t1 in place with the DOP853 method.
func Dop853Solve(f func(float64, []float64, []float64), t0, t1 float64, y []float64, o *ode.Options[float64], work []float64) (ode.Stats, error) {
	var st C.rm_ode_stats
	opt := dop853Options(o)
	var d C.rm_ode_error_detail
	cb := &callbacks[float64]{rhs: f}
	h := cgo.NewHandle(cb)
	code := C.dopSolve(C.uintptr_t(h), C.double(t0), C.double(t1), (*C.double)(pointer(y)), C.size_t(len(y)), &opt, (*C.double)(pointer(work)), C.size_t(len(work)), &st, &d)
	h.Delete()
	if cb.panicValue != nil {
		panic(cb.panicValue)
	}
	return dop853Stats(st), statusError[float64](code, &d)
}

// Dop853SolveDense integrates y from t0 and writes the state at each time of tOut into yOut.
func Dop853SolveDense(f func(float64, []float64, []float64), t0 float64, y, tOut, yOut []float64, o *ode.Options[float64], work []float64) (ode.Stats, error) {
	var st C.rm_ode_stats
	opt := dop853Options(o)
	var d C.rm_ode_error_detail
	cb := &callbacks[float64]{rhs: f}
	h := cgo.NewHandle(cb)
	code := C.dopDense(C.uintptr_t(h), C.double(t0), (*C.double)(pointer(y)), C.size_t(len(y)), (*C.double)(pointer(tOut)), C.size_t(len(tOut)), (*C.double)(pointer(yOut)), C.size_t(len(yOut)), &opt, (*C.double)(pointer(work)), C.size_t(len(work)), &st, &d)
	h.Delete()
	if cb.panicValue != nil {
		panic(cb.panicValue)
	}
	return dop853Stats(st), statusError[float64](code, &d)
}

// Dop853SolveEvent integrates y until g(t, y) crosses zero or t1 is reached.
func Dop853SolveEvent(f func(float64, []float64, []float64), g func(float64, []float64) float64, t0, t1 float64, y []float64, o *ode.Options[float64], work []float64) (ode.Event[float64], error) {
	var ev C.rm_ode_event
	opt := dop853Options(o)
	var d C.rm_ode_error_detail
	cb := &callbacks[float64]{rhs: f, event: g}
	h := cgo.NewHandle(cb)
	code := C.dopEventSolve(C.uintptr_t(h), C.double(t0), C.double(t1), (*C.double)(pointer(y)), C.size_t(len(y)), &opt, (*C.double)(pointer(work)), C.size_t(len(work)), &ev, &d)
	h.Delete()
	if cb.panicValue != nil {
		panic(cb.panicValue)
	}
	return ode.Event[float64]{Found: ev.found != 0, T: float64(ev.t), Stats: dop853Stats(ev.stats)}, statusError[float64](code, &d)
}
