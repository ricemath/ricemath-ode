//go:build cgo && ricemath_capi

package odecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_ode_capi.a -ldl -lpthread -lm
#include "ricemath_ode.h"
extern void goRHS64(double, double*, double*, size_t, uintptr_t); extern void goJac64(double, double*, double*, double*, size_t, uintptr_t); extern double goEvent64(double, double*, size_t, uintptr_t); extern int32_t goObserve64(rm_ode_accepted*, uintptr_t); static void rhs64(double t, const double *y, double *d, size_t n, void *h) { goRHS64(t,(double*)y,d,n,(uintptr_t)h); } static void jac64(double t, const double *y, double *a, double *b, size_t n, void *h) { goJac64(t,(double*)y,a,b,n,(uintptr_t)h); } static double event64(double t, const double *y, size_t n, void *h) { return goEvent64(t,(double*)y,n,(uintptr_t)h); } static int32_t observe64(const rm_ode_accepted *s, void *h) { return goObserve64((rm_ode_accepted*)s,(uintptr_t)h); }
extern void goRHS32(float, float*, float*, size_t, uintptr_t); extern void goJac32(float, float*, float*, float*, size_t, uintptr_t); extern float goEvent32(float, float*, size_t, uintptr_t); extern int32_t goObserve32(rm_ode_accepted_f32*, uintptr_t); static void rhs32(float t, const float *y, float *d, size_t n, void *h) { goRHS32(t,(float*)y,d,n,(uintptr_t)h); } static void jac32(float t, const float *y, float *a, float *b, size_t n, void *h) { goJac32(t,(float*)y,a,b,n,(uintptr_t)h); } static float event32(float t, const float *y, size_t n, void *h) { return goEvent32(t,(float*)y,n,(uintptr_t)h); } static int32_t observe32(const rm_ode_accepted_f32 *s, void *h) { return goObserve32((rm_ode_accepted_f32*)s,(uintptr_t)h); }
typedef struct { double value; rm_ode_stats stats; int32_t found; } result;
static void dopRhs(double t, const double *y, double *d, size_t n, void *h) { goRHS64(t, (double*)y, d, n, (uintptr_t)h); }
static double dopEvent(double t, const double *y, size_t n, void *h) { return goEvent64(t, (double*)y, n, (uintptr_t)h); }
static int32_t dopStep(uintptr_t h, double t, double s, const double *y, size_t n, double *k, size_t kl, double *yn, double *e5, double *e3, rm_ode_error_detail *d) { return rm_ode_dop853_step(dopRhs, (void*)h, t, s, y, n, k, kl, yn, e5, e3, d); }
static int32_t dopPrepare(uintptr_t h, double t, double s, const double *y, size_t n, const double *yn, double *k, size_t kl, double *rc, size_t rl, rm_ode_error_detail *d) { return rm_ode_dop853_dense_prepare(dopRhs, (void*)h, t, s, y, n, yn, k, kl, rc, rl, d); }
static int32_t dopSolve(uintptr_t h, double t0, double t1, double *y, size_t n, const rm_ode_options *o, double *w, size_t nw, rm_ode_stats *st, rm_ode_error_detail *d) { return rm_ode_dop853_solve(dopRhs, (void*)h, t0, t1, y, n, o, w, nw, st, d); }
static int32_t dopDense(uintptr_t h, double t0, double *y, size_t n, const double *to, size_t nt, double *yo, size_t ny, const rm_ode_options *o, double *w, size_t nw, rm_ode_stats *st, rm_ode_error_detail *d) { return rm_ode_dop853_solve_dense(dopRhs, (void*)h, t0, y, n, to, nt, yo, ny, o, w, nw, st, d); }
static int32_t dopEventSolve(uintptr_t h, double t0, double t1, double *y, size_t n, const rm_ode_options *o, double *w, size_t nw, rm_ode_event *ev, rm_ode_error_detail *d) { return rm_ode_dop853_solve_event(dopRhs, dopEvent, (void*)h, t0, t1, y, n, o, w, nw, ev, d); }
#define JOIN(a,b) a##b
#define NAME(a,b) JOIN(a,b)
#define RUN(REAL,SUFFIX,BITS) NAME(rm_ode_options,SUFFIX) o={(REAL)opt.rtol,(REAL)opt.atol,(REAL)opt.first_step,(REAL)opt.max_step,opt.max_steps};  REAL value=0; NAME(rm_ode_event,SUFFIX) ev={0}; NAME(rm_ode_accepted,SUFFIX) accepted={(REAL)t,(REAL)end,y,a,b,w,n};  int32_t status; switch(op) {  case 0: status=NAME(rm_ode_error_norm,SUFFIX)(y,a,b,n,(REAL)t,(REAL)end,&value,detail); break; case 1: status=NAME(rm_ode_hermite,SUFFIX)(&accepted,(REAL)opt.first_step,v,nv,detail); break;  case 2: status=NAME(rm_ode_lu_factor,SUFFIX)(y,na,n,p,np,detail); break; case 3: status=NAME(rm_ode_lu_solve,SUFFIX)(y,na,n,p,np,b,nb,detail); break;  case 4: status=NAME(rm_ode_step,SUFFIX)(method,NAME(rhs,BITS),ctx,t,end,y,n,a,na,b,v,detail); break; case 5: status=NAME(rm_ode_initial_step,SUFFIX)(NAME(rhs,BITS),ctx,t,end,y,a,n,count,&o,w,nw,&value,detail); break;  case 6: status=NAME(rm_ode_solve,SUFFIX)(method,NAME(rhs,BITS),ctx,t,end,y,n,&o,w,nw,&out->stats,detail); break; case 7: status=NAME(rm_ode_solve_with,SUFFIX)(method,NAME(rhs,BITS),NAME(observe,BITS),ctx,t,end,y,n,&o,w,nw,&out->stats,detail); break;  case 8: status=NAME(rm_ode_solve_fixed,SUFFIX)(method,NAME(rhs,BITS),ctx,t,end,count,y,n,w,nw,&out->stats,detail); break; case 9: status=NAME(rm_ode_solve_dense,SUFFIX)(method,NAME(rhs,BITS),ctx,t,y,n,a,na,b,nb,&o,w,nw,&out->stats,detail); break;  case 10: status=NAME(rm_ode_solve_event,SUFFIX)(method,NAME(rhs,BITS),NAME(event,BITS),ctx,t,end,y,n,&o,w,nw,&ev,detail); break; case 11: status=NAME(rm_ode_rosenbrock23_step,SUFFIX)(NAME(rhs,BITS),NAME(jac,BITS),ctx,t,end,y,n,b,nb,w,nw,p,np,detail); break;  case 12: status=NAME(rm_ode_rosenbrock23,SUFFIX)(NAME(rhs,BITS),NAME(jac,BITS),ctx,t,end,y,n,&o,w,nw,p,np,&out->stats,detail); break; case 13: status=NAME(rm_ode_validate_options,SUFFIX)(&o,detail); break;  case 14: status=NAME(rm_ode_solve_integral,SUFFIX)(method,NAME(rhs,BITS),ctx,t,end,y,n,a,na,&o,w,nw,&out->stats,detail); break; case 15: status=NAME(rm_ode_solve_event_dir,SUFFIX)(method,NAME(rhs,BITS),NAME(event,BITS),ctx,t,end,y,n,&o,direction,w,nw,&ev,detail); break; case 16: status=NAME(rm_ode_solve_fixed_richardson,SUFFIX)(method,NAME(rhs,BITS),ctx,t,end,count,y,n,a,na,w,nw,&out->stats,detail); break; case 17: status=NAME(rm_ode_band_lu_factor,SUFFIX)(y,na,n,kl,ku,p,np,detail); break; case 18: status=NAME(rm_ode_band_lu_solve,SUFFIX)(y,na,n,kl,ku,p,np,b,nb,detail); break; case 19: status=NAME(rm_ode_lu_det,SUFFIX)(y,na,n,p,np,&value,detail); break; case 20: status=NAME(rm_ode_lu_solve_transpose,SUFFIX)(y,na,n,p,np,b,nb,detail); break; case 21: status=NAME(rm_ode_band_lu_det,SUFFIX)(y,na,n,kl,ku,p,np,&value,detail); break; case 22: status=NAME(rm_ode_matrix_norm1,SUFFIX)(y,na,n,&value,detail); break; case 23: status=NAME(rm_ode_lu_rcond1,SUFFIX)(y,na,n,p,np,(REAL)t,w,nw,&value,detail); break; case 24: status=NAME(rm_ode_fd_jacobian,SUFFIX)(NAME(rhs,BITS),ctx,t,y,n,a,na,b,nb,v,nv,w,nw,detail); break; case 25: status=NAME(rm_ode_rosenbrock23_fd,SUFFIX)(NAME(rhs,BITS),ctx,t,end,y,n,&o,w,nw,p,np,&out->stats,detail); break; default: return RM_ODE_UNKNOWN_ERROR;  }  if (op==10 || op==15) { out->value=ev.t; out->found=ev.found; out->stats=ev.stats; } else out->value=value;  return status;
static int32_t invoke(int op,int single,int method,uintptr_t handle,double t,double end,void *y,size_t n,void *a,size_t na,void *b,size_t nb,void *w,size_t nw,void *v,size_t nv,size_t *p,size_t np,uint32_t count,rm_ode_options opt,size_t kl,size_t ku,int32_t direction,result *out,rm_ode_error_detail *detail) {
 void *ctx=(void*)handle;
 if (single) { RUN(float,_f32,32) } else { RUN(double,,64) }
}
*/
import "C"

import (
	"fmt"
	"math"
	"runtime/cgo"

	ode "ricemath.com/ode"
)

type f32 = float32

func statusError[T ode.Float](code C.int32_t, d *C.rm_ode_error_detail) error {
	switch C.rm_ode_error_kind(code) {
	case C.RM_ODE_OK:
		return nil
	case C.RM_ODE_INVALID_INPUT:
		return &ode.InvalidInputError{Name: C.GoString(&d.field[0]), Reason: C.GoString(&d.reason[0])}
	case C.RM_ODE_STEP_SIZE_TOO_SMALL:
		return &ode.StepSizeTooSmallError[T]{T: T(d.found_value)}
	case C.RM_ODE_TOO_MANY_STEPS:
		return &ode.TooManyStepsError[T]{T: T(d.found_value)}
	case C.RM_ODE_NON_FINITE_VALUE:
		return &ode.NonFiniteValueError[T]{T: T(d.found_value)}
	case C.RM_ODE_SINGULAR_MATRIX:
		return &ode.SingularMatrixError{Column: int(d.index)}
	default:
		return fmt.Errorf("odecgo: %s (status %d)", C.GoString(C.rm_ode_error_kind_name(code)), int(code))
	}
}

func method[T ode.Float](tab *ode.Tableau[T]) C.int {
	if tab == nil {
		return -1
	}
	return C.int(map[string]int{"bs23": 1, "dopri5": 2, "rkf45": 3, "cash_karp": 4, "rk4": 5}[tab.Name] - 1)
}

type outcome[T ode.Float] struct {
	value T
	stats ode.Stats
	found bool
	err   error
}

func (r outcome[T]) state() (ode.Stats, error) { return r.stats, r.err }
func (r outcome[T]) scalar() (T, error)        { return r.value, r.err }
func call[T ode.Float](op int, tab *ode.Tableau[T], cb *callbacks[T], t, end T, y, a, b, w, v []T, pivots []int, count uint32, options *ode.Options[T], dimension int, extra ...int) outcome[T] {
	var d C.rm_ode_error_detail
	var r C.result
	var o C.rm_ode_options
	if options != nil {
		o = C.rm_ode_options{rtol: C.double(options.Rtol), atol: C.double(options.Atol), first_step: C.double(options.FirstStep), max_step: C.double(options.MaxStep), max_steps: C.uint32_t(options.MaxSteps)}
	}
	var h cgo.Handle
	if cb != nil {
		h = cgo.NewHandle(cb)
		defer func() {
			h.Delete()
			if cb.panicValue != nil {
				panic(cb.panicValue)
			}
		}()
	}
	p := make([]C.size_t, len(pivots))
	for i, x := range pivots {
		p[i] = C.size_t(x)
	}
	single := C.int(0)
	if isSingle[T]() {
		single = 1
	}
	var shape [3]int
	copy(shape[:], extra)
	code := C.invoke(C.int(op), single, method(tab), C.uintptr_t(h), C.double(t), C.double(end), pointer(y), C.size_t(dimension), pointer(a), C.size_t(len(a)), pointer(b), C.size_t(len(b)), pointer(w), C.size_t(len(w)), pointer(v), C.size_t(len(v)), first(p), C.size_t(len(p)), C.uint32_t(count), o, C.size_t(shape[0]), C.size_t(shape[1]), C.int32_t(shape[2]), &r, &d)
	for i, x := range p {
		pivots[i] = int(x)
	}
	s := r.stats
	return outcome[T]{T(r.value), ode.Stats{Steps: uint32(s.steps), Accepted: uint32(s.accepted), Rejected: uint32(s.rejected), Evaluations: uint32(s.evaluations), Jacobians: uint32(s.jacobians)}, r.found != 0, statusError[T](code, &d)}
}

// WorkLen returns the saturated work length, in elements.
func WorkLen(stages, n int) int { return workLen(stages, n, false) }

// Rosenbrock23WorkLen returns the saturated Rosenbrock work length, in elements.
func Rosenbrock23WorkLen(n int) int { return workLen(0, n, true) }

func workLen(stages, n int, rosen bool) int {
	if stages < 0 || n < 0 {
		return 0
	}
	var out C.size_t
	var d C.rm_ode_error_detail
	if rosen {
		C.rm_ode_rosenbrock23_work_len(C.size_t(n), &out, &d)
	} else {
		C.rm_ode_work_len(C.size_t(stages), C.size_t(n), &out, &d)
	}
	return int(min(uint64(out), uint64(^uint(0)>>1)))
}

// MethodStages returns the stage count for a C method code (0 through 4).
func MethodStages(method int) (int, error) {
	var out C.size_t
	var d C.rm_ode_error_detail
	code := C.rm_ode_method_stages(C.int32_t(method), &out, &d)
	return int(out), statusError[float64](code, &d)
}

// Version returns the linked Rust library version.
func Version() string { return C.GoString(C.rm_ode_version()) }

// DefaultOptions returns the Rust default solver options.
func DefaultOptions[T ode.Float]() ode.Options[T] {
	var o C.rm_ode_options
	var d C.rm_ode_error_detail
	code := C.rm_ode_default_options(&o, &d)
	e := statusError[T](code, &d)
	if e != nil {
		panic(e)
	}
	return ode.Options[T]{Rtol: T(o.rtol), Atol: T(o.atol), FirstStep: T(o.first_step), MaxStep: T(o.max_step), MaxSteps: uint32(o.max_steps)}
}

// DefaultOptionsF32 returns default f32 options.
func DefaultOptionsF32() ode.Options[f32] {
	var o C.rm_ode_options_f32
	var d C.rm_ode_error_detail
	code := C.rm_ode_default_options_f32(&o, &d)
	e := statusError[f32](code, &d)
	if e != nil {
		panic(e)
	}
	return ode.Options[f32]{Rtol: f32(o.rtol), Atol: f32(o.atol), FirstStep: f32(o.first_step), MaxStep: f32(o.max_step), MaxSteps: uint32(o.max_steps)}
}

// ErrorKind extracts a C status kind.
func ErrorKind(code int32) int32 { return int32(C.rm_ode_error_kind(C.int32_t(code))) }

// ErrorKindName returns the C name of a status kind.
func ErrorKindName(code int32) string { return C.GoString(C.rm_ode_error_kind_name(C.int32_t(code))) }

// ValidateOptionsF32 validates f32 options.
func ValidateOptionsF32(o *ode.Options[f32]) error { return ValidateOptions(o) }

// ValidateOptions validates options through Rust.
func ValidateOptions[T ode.Float](o *ode.Options[T]) error {
	return call(13, nil, nil, T(0), T(0), nil, nil, nil, nil, nil, nil, 0, o, 0).err
}

// ErrorNorm calls the corresponding Rust function; units and buffers follow ode.ErrorNorm.
func ErrorNorm[T ode.Float](err, y0, y1 []T, atol, rtol T) T {
	if len(y0) < len(err) || len(y1) < len(err) {
		return T(math.NaN())
	}
	r := call(0, nil, nil, atol, rtol, err, y0, y1, nil, nil, nil, 0, nil, len(err))
	if r.err != nil {
		panic(r.err)
	}
	return r.value
}

// ErrorNormF32 is the f32 entry point of ErrorNorm.
func ErrorNormF32(err, y0, y1 []f32, atol, rtol f32) float32 {
	return ErrorNorm[f32](err, y0, y1, atol, rtol)
}

// Hermite calls the corresponding Rust function; units and buffers follow ode.Hermite.
func Hermite[T ode.Float](s *ode.Accepted[T], t T, out []T) {
	n := min(len(out), len(s.Y0), len(s.Y1), len(s.F0), len(s.F1))
	o := ode.Options[T]{FirstStep: t}
	r := call(1, nil, nil, s.T0, s.T1, s.Y0[:n], s.Y1[:n], s.F0[:n], s.F1[:n], out[:n], nil, 0, &o, n)
	if r.err != nil {
		panic(r.err)
	}
}

// HermiteF32 is the f32 entry point of Hermite.
func HermiteF32(s *ode.Accepted[f32], t f32, out []f32) { Hermite[f32](s, t, out) }

// LuFactor calls the corresponding Rust function; units and buffers follow ode.LuFactor.
func LuFactor[T ode.Float](a []T, n int, pivots []int) error {
	if n < 0 {
		return &ode.InvalidInputError{Name: "n", Reason: "must be greater than 0"}
	}
	return call(2, nil, nil, T(0), T(0), a, a, nil, nil, nil, pivots, 0, nil, n).err
}

// LuFactorF32 is the f32 entry point of LuFactor.
func LuFactorF32(a []f32, n int, pivots []int) error { return LuFactor[f32](a, n, pivots) }

// LuSolve calls the corresponding Rust function; units and buffers follow ode.LuSolve.
func LuSolve[T ode.Float](a []T, n int, pivots []int, b []T) error {
	if n < 0 {
		return &ode.InvalidInputError{Name: "n", Reason: "must be greater than 0"}
	}
	return call(3, nil, nil, T(0), T(0), a, a, b, nil, nil, pivots, 0, nil, n).err
}

// LuSolveF32 is the f32 entry point of LuSolve.
func LuSolveF32(a []f32, n int, pivots []int, b []f32) error {
	return LuSolve[f32](a, n, pivots, b)
}

// Step calls the corresponding Rust function; units and buffers follow ode.Step.
func Step[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t, h T, y, k, yNew, estimate []T) error {
	// The C ABI omits output lengths; reuse input validation before crossing it.
	if len(yNew) < len(y) || len(estimate) < len(y) {
		return ode.Step(tab, f, t, h, y, k, yNew, estimate)
	}
	return call(4, tab, &callbacks[T]{rhs: f}, t, h, y, k, yNew, nil, estimate, nil, 0, nil, len(y)).err
}

// StepF32 is the f32 entry point of Step.
func StepF32(tab *ode.Tableau[f32], f func(f32, []f32, []f32), t, h f32, y, k, yNew, estimate []f32) error {
	return Step[f32](tab, f, t, h, y, k, yNew, estimate)
}

// InitialStep calls the corresponding Rust function; units and buffers follow ode.InitialStep.
func InitialStep[T ode.Float](f func(T, []T, []T), t0, t1 T, y, f0 []T, q uint32, o *ode.Options[T], work []T) (T, error) {
	// With a short f0, validation returns before evaluating the right-hand side.
	if len(f0) < len(y) {
		return ode.InitialStep(f, t0, t1, y, f0, q, o, work)
	}
	return call(5, nil, &callbacks[T]{rhs: f}, t0, t1, y, f0, nil, work, nil, nil, q, o, len(y)).scalar()
}

// InitialStepF32 is the f32 entry point of InitialStep.
func InitialStepF32(f func(f32, []f32, []f32), t0, t1 f32, y, f0 []f32, q uint32, o *ode.Options[f32], work []f32) (float32, error) {
	return InitialStep[f32](f, t0, t1, y, f0, q, o, work)
}

// Solve calls the corresponding Rust function; units and buffers follow ode.Solve.
func Solve[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t0, t1 T, y []T, o *ode.Options[T], work []T) (ode.Stats, error) {
	return call(6, tab, &callbacks[T]{rhs: f}, t0, t1, y, nil, nil, work, nil, nil, 0, o, len(y)).state()
}

// SolveF32 is the f32 entry point of Solve.
func SolveF32(tab *ode.Tableau[f32], f func(f32, []f32, []f32), t0, t1 f32, y []f32, o *ode.Options[f32], work []f32) (ode.Stats, error) {
	return Solve[f32](tab, f, t0, t1, y, o, work)
}

// SolveWith calls the corresponding Rust function; units and buffers follow ode.SolveWith.
func SolveWith[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t0, t1 T, y []T, o *ode.Options[T], work []T, observe func(*ode.Accepted[T]) bool) (ode.Stats, error) {
	return call(7, tab, &callbacks[T]{rhs: f, observe: observe}, t0, t1, y, nil, nil, work, nil, nil, 0, o, len(y)).state()
}

// SolveWithF32 is the f32 entry point of SolveWith.
func SolveWithF32(tab *ode.Tableau[f32], f func(f32, []f32, []f32), t0, t1 f32, y []f32, o *ode.Options[f32], work []f32, observe func(*ode.Accepted[f32]) bool) (ode.Stats, error) {
	return SolveWith[f32](tab, f, t0, t1, y, o, work, observe)
}

// SolveFixed calls the corresponding Rust function; units and buffers follow ode.SolveFixed.
func SolveFixed[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t0, t1 T, steps uint32, y, work []T) (ode.Stats, error) {
	return call(8, tab, &callbacks[T]{rhs: f}, t0, t1, y, nil, nil, work, nil, nil, steps, nil, len(y)).state()
}

// SolveFixedF32 is the f32 entry point of SolveFixed.
func SolveFixedF32(tab *ode.Tableau[f32], f func(f32, []f32, []f32), t0, t1 f32, steps uint32, y, work []f32) (ode.Stats, error) {
	return SolveFixed[f32](tab, f, t0, t1, steps, y, work)
}

// SolveDense calls the corresponding Rust function; units and buffers follow ode.SolveDense.
func SolveDense[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t0 T, y, tOut, yOut []T, o *ode.Options[T], work []T) (ode.Stats, error) {
	return call(9, tab, &callbacks[T]{rhs: f}, t0, T(0), y, tOut, yOut, work, nil, nil, 0, o, len(y)).state()
}

// SolveDenseF32 is the f32 entry point of SolveDense.
func SolveDenseF32(tab *ode.Tableau[f32], f func(f32, []f32, []f32), t0 f32, y, tOut, yOut []f32, o *ode.Options[f32], work []f32) (ode.Stats, error) {
	return SolveDense[f32](tab, f, t0, y, tOut, yOut, o, work)
}

// SolveEvent calls the corresponding Rust function; units and buffers follow ode.SolveEvent.
func SolveEvent[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), g func(T, []T) T, t0, t1 T, y []T, o *ode.Options[T], work []T) (ode.Event[T], error) {
	r := call(10, tab, &callbacks[T]{rhs: f, event: g}, t0, t1, y, nil, nil, work, nil, nil, 0, o, len(y))
	return ode.Event[T]{Found: r.found, T: r.value, Stats: r.stats}, r.err
}

// SolveEventF32 is the f32 entry point of SolveEvent.
func SolveEventF32(tab *ode.Tableau[f32], f func(f32, []f32, []f32), g func(f32, []f32) f32, t0, t1 f32, y []f32, o *ode.Options[f32], work []f32) (ode.Event[f32], error) {
	return SolveEvent[f32](tab, f, g, t0, t1, y, o, work)
}

// Rosenbrock23Step calls the corresponding Rust function; units and buffers follow ode.Rosenbrock23Step.
func Rosenbrock23Step[T ode.Float](f func(T, []T, []T), jac func(T, []T, []T, []T), t, h T, y, out, work []T, pivots []int) error {
	return call(11, nil, &callbacks[T]{rhs: f, jac: jac}, t, h, y, nil, out, work, nil, pivots, 0, nil, len(y)).err
}

// Rosenbrock23StepF32 is the f32 entry point of Rosenbrock23Step.
func Rosenbrock23StepF32(f func(f32, []f32, []f32), jac func(f32, []f32, []f32, []f32), t, h f32, y, out, work []f32, pivots []int) error {
	return Rosenbrock23Step[f32](f, jac, t, h, y, out, work, pivots)
}

// Rosenbrock23 calls the corresponding Rust function; units and buffers follow ode.Rosenbrock23.
func Rosenbrock23[T ode.Float](f func(T, []T, []T), jac func(T, []T, []T, []T), t0, t1 T, y []T, o *ode.Options[T], work []T, pivots []int) (ode.Stats, error) {
	return call(12, nil, &callbacks[T]{rhs: f, jac: jac}, t0, t1, y, nil, nil, work, nil, pivots, 0, o, len(y)).state()
}

// Rosenbrock23F32 is the f32 entry point of Rosenbrock23.
func Rosenbrock23F32(f func(f32, []f32, []f32), jac func(f32, []f32, []f32, []f32), t0, t1 f32, y []f32, o *ode.Options[f32], work []f32, pivots []int) (ode.Stats, error) {
	return Rosenbrock23[f32](f, jac, t0, t1, y, o, work, pivots)
}

// RichardsonWorkLen returns saturated work storage for Richardson extrapolation.
func RichardsonWorkLen(stages, n int) int {
	if stages < 0 || n < 0 {
		return 0
	}
	var out C.size_t
	var d C.rm_ode_error_detail
	C.rm_ode_richardson_work_len(C.size_t(stages), C.size_t(n), &out, &d)
	return int(min(uint64(out), uint64(^uint(0)>>1)))
}

// BandLen returns saturated band storage; negative sizes saturate unless n is zero.
func BandLen(n, kl, ku int) int {
	if n == 0 {
		return 0
	}
	if n < 0 || kl < 0 || ku < 0 {
		return int(^uint(0) >> 1)
	}
	var out C.size_t
	var d C.rm_ode_error_detail
	C.rm_ode_band_len(C.size_t(n), C.size_t(kl), C.size_t(ku), &out, &d)
	return int(min(uint64(out), uint64(^uint(0)>>1)))
}

// Rosenbrock23FdWorkLen returns saturated finite-difference Rosenbrock storage.
func Rosenbrock23FdWorkLen(n int) int {
	if n < 0 {
		return 0
	}
	var out C.size_t
	var d C.rm_ode_error_detail
	C.rm_ode_rosenbrock23_fd_work_len(C.size_t(n), &out, &d)
	return int(min(uint64(out), uint64(^uint(0)>>1)))
}

// SolveIntegral calls Rust; units, storage and errors follow ode.SolveIntegral.
func SolveIntegral[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t0, t1 T, y, integral []T, o *ode.Options[T], work []T) (ode.Stats, error) {
	return call(14, tab, &callbacks[T]{rhs: f}, t0, t1, y, integral, nil, work, nil, nil, 0, o, len(y)).state()
}

// SolveIntegralF32 is the f32 entry point of SolveIntegral.
func SolveIntegralF32(tab *ode.Tableau[f32], f func(f32, []f32, []f32), t0, t1 f32, y, integral []f32, o *ode.Options[f32], work []f32) (ode.Stats, error) {
	return SolveIntegral[f32](tab, f, t0, t1, y, integral, o, work)
}

// SolveEventDir calls Rust; units, storage and errors follow ode.SolveEventDir.
func SolveEventDir[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), g func(T, []T) T, t0, t1 T, y []T, eo *ode.EventOptions[T], work []T) (ode.Event[T], error) {
	r := call(15, tab, &callbacks[T]{rhs: f, event: g}, t0, t1, y, nil, nil, work, nil, nil, 0, eo.Solve, len(y), 0, 0, int(eo.Direction))
	return ode.Event[T]{Found: r.found, T: r.value, Stats: r.stats}, r.err
}

// SolveEventDirF32 is the f32 entry point of SolveEventDir.
func SolveEventDirF32(tab *ode.Tableau[f32], f func(f32, []f32, []f32), g func(f32, []f32) f32, t0, t1 f32, y []f32, eo *ode.EventOptions[f32], work []f32) (ode.Event[f32], error) {
	return SolveEventDir[f32](tab, f, g, t0, t1, y, eo, work)
}

// SolveFixedRichardson calls Rust; units, storage and errors follow ode.SolveFixedRichardson.
func SolveFixedRichardson[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t0, t1 T, steps uint32, y, estimate, work []T) (ode.Stats, error) {
	return call(16, tab, &callbacks[T]{rhs: f}, t0, t1, y, estimate, nil, work, nil, nil, steps, nil, len(y)).state()
}

// SolveFixedRichardsonF32 is the f32 entry point of SolveFixedRichardson.
func SolveFixedRichardsonF32(tab *ode.Tableau[f32], f func(f32, []f32, []f32), t0, t1 f32, steps uint32, y, estimate, work []f32) (ode.Stats, error) {
	return SolveFixedRichardson[f32](tab, f, t0, t1, steps, y, estimate, work)
}

// FdJacobian calls Rust; units, storage and errors follow ode.FdJacobian.
func FdJacobian[T ode.Float](f func(T, []T, []T), t T, y, f0, jy, jt, work []T) error {
	return call(24, nil, &callbacks[T]{rhs: f}, t, T(0), y, f0, jy, work, jt, nil, 0, nil, len(y)).err
}

// FdJacobianF32 is the f32 entry point of FdJacobian.
func FdJacobianF32(f func(f32, []f32, []f32), t f32, y, f0, jy, jt, work []f32) error {
	return FdJacobian[f32](f, t, y, f0, jy, jt, work)
}

// Rosenbrock23Fd calls Rust; units, storage and errors follow ode.Rosenbrock23Fd.
func Rosenbrock23Fd[T ode.Float](f func(T, []T, []T), t0, t1 T, y []T, o *ode.Options[T], work []T, pivots []int) (ode.Stats, error) {
	return call(25, nil, &callbacks[T]{rhs: f}, t0, t1, y, nil, nil, work, nil, pivots, 0, o, len(y)).state()
}

// Rosenbrock23FdF32 is the f32 entry point of Rosenbrock23Fd.
func Rosenbrock23FdF32(f func(f32, []f32, []f32), t0, t1 f32, y []f32, o *ode.Options[f32], work []f32, pivots []int) (ode.Stats, error) {
	return Rosenbrock23Fd[f32](f, t0, t1, y, o, work, pivots)
}

// BandLuFactor calls Rust; units, storage and errors follow ode.BandLuFactor.
func BandLuFactor[T ode.Float](a []T, n, kl, ku int, pivots []int) error {
	if n < 0 || kl < 0 || ku < 0 {
		return ode.BandLuFactor(a, n, kl, ku, pivots)
	}
	return call(17, nil, nil, T(0), T(0), a, a, nil, nil, nil, pivots, 0, nil, n, kl, ku).err
}

// BandLuFactorF32 is the f32 entry point of BandLuFactor.
func BandLuFactorF32(a []f32, n, kl, ku int, pivots []int) error {
	return BandLuFactor[f32](a, n, kl, ku, pivots)
}

// BandLuSolve calls Rust; units, storage and errors follow ode.BandLuSolve.
func BandLuSolve[T ode.Float](a []T, n, kl, ku int, pivots []int, b []T) error {
	if n < 0 || kl < 0 || ku < 0 {
		return ode.BandLuSolve(a, n, kl, ku, pivots, b)
	}
	return call(18, nil, nil, T(0), T(0), a, a, b, nil, nil, pivots, 0, nil, n, kl, ku).err
}

// BandLuSolveF32 is the f32 entry point of BandLuSolve.
func BandLuSolveF32(a []f32, n, kl, ku int, pivots []int, b []f32) error {
	return BandLuSolve[f32](a, n, kl, ku, pivots, b)
}

// LuDet calls Rust; units, storage and errors follow ode.LuDet.
func LuDet[T ode.Float](a []T, n int, pivots []int) (T, error) {
	if n < 0 {
		return ode.LuDet(a, n, pivots)
	}
	return call(19, nil, nil, T(0), T(0), a, a, nil, nil, nil, pivots, 0, nil, n).scalar()
}

// LuDetF32 is the f32 entry point of LuDet.
func LuDetF32(a []f32, n int, pivots []int) (float32, error) { return LuDet[f32](a, n, pivots) }

// LuSolveTranspose calls Rust; units, storage and errors follow ode.LuSolveTranspose.
func LuSolveTranspose[T ode.Float](a []T, n int, pivots []int, b []T) error {
	if n < 0 {
		return ode.LuSolveTranspose(a, n, pivots, b)
	}
	return call(20, nil, nil, T(0), T(0), a, a, b, nil, nil, pivots, 0, nil, n).err
}

// LuSolveTransposeF32 is the f32 entry point of LuSolveTranspose.
func LuSolveTransposeF32(a []f32, n int, pivots []int, b []f32) error {
	return LuSolveTranspose[f32](a, n, pivots, b)
}

// BandLuDet calls Rust; units, storage and errors follow ode.BandLuDet.
func BandLuDet[T ode.Float](a []T, n, kl, ku int, pivots []int) (T, error) {
	if n < 0 || kl < 0 || ku < 0 {
		return ode.BandLuDet(a, n, kl, ku, pivots)
	}
	return call(21, nil, nil, T(0), T(0), a, a, nil, nil, nil, pivots, 0, nil, n, kl, ku).scalar()
}

// BandLuDetF32 is the f32 entry point of BandLuDet.
func BandLuDetF32(a []f32, n, kl, ku int, pivots []int) (float32, error) {
	return BandLuDet[f32](a, n, kl, ku, pivots)
}

// MatrixNorm1 calls Rust; units, storage and errors follow ode.MatrixNorm1.
func MatrixNorm1[T ode.Float](a []T, n int) (T, error) {
	if n < 0 {
		return ode.MatrixNorm1(a, n)
	}
	return call(22, nil, nil, T(0), T(0), a, a, nil, nil, nil, nil, 0, nil, n).scalar()
}

// MatrixNorm1F32 is the f32 entry point of MatrixNorm1.
func MatrixNorm1F32(a []f32, n int) (float32, error) { return MatrixNorm1[f32](a, n) }

// LuRcond1 calls Rust; units, storage and errors follow ode.LuRcond1.
func LuRcond1[T ode.Float](a []T, n int, pivots []int, anorm T, work []T) (T, error) {
	if n < 0 {
		return ode.LuRcond1(a, n, pivots, anorm, work)
	}
	return call(23, nil, nil, anorm, T(0), a, a, nil, work, nil, pivots, 0, nil, n).scalar()
}

// LuRcond1F32 is the f32 entry point of LuRcond1.
func LuRcond1F32(a []f32, n int, pivots []int, anorm f32, work []f32) (float32, error) {
	return LuRcond1[f32](a, n, pivots, anorm, work)
}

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
