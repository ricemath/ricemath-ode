//go:build cgo

package odecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_ode_capi.a -ldl -lpthread -lm
#include "ricemath_ode.h"
extern void goRHS64(double, void*, void*, size_t, uintptr_t);
extern void goJac64(double, void*, void*, void*, size_t, uintptr_t);
extern double goEvent64(double, void*, size_t, uintptr_t);
extern int32_t goObserve64(void*, uintptr_t);
static void rhs64(double t, const double *y, double *d, size_t n, void *h) { goRHS64(t,(void*)y,d,n,(uintptr_t)h); }
static void jac64(double t, const double *y, double *a, double *b, size_t n, void *h) { goJac64(t,(void*)y,a,b,n,(uintptr_t)h); }
static double event64(double t, const double *y, size_t n, void *h) { return goEvent64(t,(void*)y,n,(uintptr_t)h); }
static int32_t observe64(const rm_ode_accepted *s, void *h) { return goObserve64((void*)s,(uintptr_t)h); }
extern void goRHS32(float, void*, void*, size_t, uintptr_t);
extern void goJac32(float, void*, void*, void*, size_t, uintptr_t);
extern float goEvent32(float, void*, size_t, uintptr_t);
extern int32_t goObserve32(void*, uintptr_t);
static void rhs32(float t, const float *y, float *d, size_t n, void *h) { goRHS32(t,(void*)y,d,n,(uintptr_t)h); }
static void jac32(float t, const float *y, float *a, float *b, size_t n, void *h) { goJac32(t,(void*)y,a,b,n,(uintptr_t)h); }
static float event32(float t, const float *y, size_t n, void *h) { return goEvent32(t,(void*)y,n,(uintptr_t)h); }
static int32_t observe32(const rm_ode_accepted_f32 *s, void *h) { return goObserve32((void*)s,(uintptr_t)h); }
typedef struct { double value; rm_ode_stats stats; int32_t found; } result;
static int32_t invoke(int op, int single, int method, uintptr_t handle,
 double t, double end, void *y, size_t n, void *a, size_t na,
 void *b, size_t nb, void *w, size_t nw, void *v, size_t nv,
 size_t *p, size_t np, uint32_t count, rm_ode_options opt,
 result *out, rm_ode_error_detail *detail) {
 void *ctx=(void*)handle;
 if (single) {
 rm_ode_options_f32 o={(float)opt.rtol,(float)opt.atol,(float)opt.first_step,(float)opt.max_step,opt.max_steps};
 float value=0; rm_ode_event_f32 ev={0};
 rm_ode_accepted_f32 accepted={(float)t,(float)end,y,a,b,w,n};
 int32_t status;
 switch(op) {
 case 0: status=rm_ode_error_norm_f32(y,a,b,n,(float)t,(float)end,&value,detail); break;
 case 1: status=rm_ode_hermite_f32(&accepted,(float)opt.first_step,v,nv,detail); break;
 case 2: status=rm_ode_lu_factor_f32(y,na,n,p,np,detail); break;
 case 3: status=rm_ode_lu_solve_f32(y,na,n,p,np,b,nb,detail); break;
 case 4: status=rm_ode_step_f32(method,rhs32,ctx,t,end,y,n,a,na,b,v,detail); break;
 case 5: status=rm_ode_initial_step_f32(rhs32,ctx,t,end,y,a,n,count,&o,w,nw,&value,detail); break;
 case 6: status=rm_ode_solve_f32(method,rhs32,ctx,t,end,y,n,&o,w,nw,&out->stats,detail); break;
 case 7: status=rm_ode_solve_with_f32(method,rhs32,observe32,ctx,t,end,y,n,&o,w,nw,&out->stats,detail); break;
 case 8: status=rm_ode_solve_fixed_f32(method,rhs32,ctx,t,end,count,y,n,w,nw,&out->stats,detail); break;
 case 9: status=rm_ode_solve_dense_f32(method,rhs32,ctx,t,y,n,a,na,b,nb,&o,w,nw,&out->stats,detail); break;
 case 10: status=rm_ode_solve_event_f32(method,rhs32,event32,ctx,t,end,y,n,&o,w,nw,&ev,detail); break;
 case 11: status=rm_ode_rosenbrock23_step_f32(rhs32,jac32,ctx,t,end,y,n,b,nb,w,nw,p,np,detail); break;
 case 12: status=rm_ode_rosenbrock23_f32(rhs32,jac32,ctx,t,end,y,n,&o,w,nw,p,np,&out->stats,detail); break;
 case 13: status=rm_ode_validate_options_f32(&o,detail); break;
 case 14: status=rm_ode_default_options_f32(&o,detail); break;
 default: return RM_ODE_UNKNOWN_ERROR;
 }
 if (op==10) { out->value=ev.t; out->found=ev.found; out->stats=ev.stats; } else out->value=value;
 return status;
 }
 else {
 rm_ode_options o={(double)opt.rtol,(double)opt.atol,(double)opt.first_step,(double)opt.max_step,opt.max_steps};
 double value=0; rm_ode_event ev={0};
 rm_ode_accepted accepted={(double)t,(double)end,y,a,b,w,n};
 int32_t status;
 switch(op) {
 case 0: status=rm_ode_error_norm(y,a,b,n,(double)t,(double)end,&value,detail); break;
 case 1: status=rm_ode_hermite(&accepted,(double)opt.first_step,v,nv,detail); break;
 case 2: status=rm_ode_lu_factor(y,na,n,p,np,detail); break;
 case 3: status=rm_ode_lu_solve(y,na,n,p,np,b,nb,detail); break;
 case 4: status=rm_ode_step(method,rhs64,ctx,t,end,y,n,a,na,b,v,detail); break;
 case 5: status=rm_ode_initial_step(rhs64,ctx,t,end,y,a,n,count,&o,w,nw,&value,detail); break;
 case 6: status=rm_ode_solve(method,rhs64,ctx,t,end,y,n,&o,w,nw,&out->stats,detail); break;
 case 7: status=rm_ode_solve_with(method,rhs64,observe64,ctx,t,end,y,n,&o,w,nw,&out->stats,detail); break;
 case 8: status=rm_ode_solve_fixed(method,rhs64,ctx,t,end,count,y,n,w,nw,&out->stats,detail); break;
 case 9: status=rm_ode_solve_dense(method,rhs64,ctx,t,y,n,a,na,b,nb,&o,w,nw,&out->stats,detail); break;
 case 10: status=rm_ode_solve_event(method,rhs64,event64,ctx,t,end,y,n,&o,w,nw,&ev,detail); break;
 case 11: status=rm_ode_rosenbrock23_step(rhs64,jac64,ctx,t,end,y,n,b,nb,w,nw,p,np,detail); break;
 case 12: status=rm_ode_rosenbrock23(rhs64,jac64,ctx,t,end,y,n,&o,w,nw,p,np,&out->stats,detail); break;
 case 13: status=rm_ode_validate_options(&o,detail); break;
 case 14: status=rm_ode_default_options(&o,detail); break;
 default: return RM_ODE_UNKNOWN_ERROR;
 }
 if (op==10) { out->value=ev.t; out->found=ev.found; out->stats=ev.stats; } else out->value=value;
 return status;
 }
}
*/
import "C"

import (
	"fmt"
	"math"
	"runtime/cgo"
	"unsafe"

	ode "github.com/ricemath/ricemath-ode-rust/go"
)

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

// pointer supplies the non-null empty-slice pointer required by the C ABI.
func pointer[T any](s []T) unsafe.Pointer {
	if len(s) == 0 {
		return unsafe.Pointer(new(T))
	}
	return unsafe.Pointer(&s[0])
}

func length(name string, found, needed int) error {
	if found < needed {
		return &ode.InvalidInputError{Name: name, Reason: "is shorter than the length that the function needs"}
	}
	return nil
}

func method[T ode.Float](tab *ode.Tableau[T]) C.int {
	if tab == nil {
		return -1
	}
	return C.int(map[string]int{"bs23": 1, "dopri5": 2, "rkf45": 3, "cash_karp": 4, "rk4": 5}[tab.Name] - 1)
}

func call[T ode.Float](op int, tab *ode.Tableau[T], cb *callbacks[T], t, end T, y, a, b, w, v []T, pivots []int, count uint32, options *ode.Options[T], dimension int) (T, ode.Stats, bool, error) {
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
			if cb.panicked {
				panic(cb.panicValue)
			}
		}()
	}
	p := make([]C.size_t, len(pivots))
	for i, x := range pivots {
		p[i] = C.size_t(x)
	}
	single := C.int(0)
	var zero T
	if unsafe.Sizeof(zero) == 4 {
		single = 1
	}
	code := C.invoke(C.int(op), single, method(tab), C.uintptr_t(h), C.double(t), C.double(end), pointer(y), C.size_t(dimension), pointer(a), C.size_t(len(a)), pointer(b), C.size_t(len(b)), pointer(w), C.size_t(len(w)), pointer(v), C.size_t(len(v)), (*C.size_t)(pointer(p)), C.size_t(len(p)), C.uint32_t(count), o, &r, &d)
	for i, x := range p {
		pivots[i] = int(x)
	}
	s := r.stats
	return T(r.value), ode.Stats{Steps: uint32(s.steps), Accepted: uint32(s.accepted), Rejected: uint32(s.rejected), Evaluations: uint32(s.evaluations), Jacobians: uint32(s.jacobians)}, r.found != 0, statusError[T](code, &d)
}

// WorkLen returns the saturated work length, in elements.
func WorkLen(stages, n int) int {
	if stages < 0 || n < 0 {
		return 0
	}
	var out C.size_t
	var d C.rm_ode_error_detail
	C.rm_ode_work_len(C.size_t(stages), C.size_t(n), &out, &d)
	return int(min(uint64(out), uint64(^uint(0)>>1)))
}

// Rosenbrock23WorkLen returns the saturated Rosenbrock work length, in elements.
func Rosenbrock23WorkLen(n int) int {
	if n < 0 {
		return 0
	}
	var out C.size_t
	var d C.rm_ode_error_detail
	C.rm_ode_rosenbrock23_work_len(C.size_t(n), &out, &d)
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
 var o C.rm_ode_options; var d C.rm_ode_error_detail
 code:=C.rm_ode_default_options(&o,&d)
 if e:=statusError[T](code,&d); e!=nil { panic(e) }
 return ode.Options[T]{Rtol:T(o.rtol),Atol:T(o.atol),FirstStep:T(o.first_step),MaxStep:T(o.max_step),MaxSteps:uint32(o.max_steps)}
}
// DefaultOptionsF32 returns default float32 options.
func DefaultOptionsF32() ode.Options[float32] { var o C.rm_ode_options_f32; var d C.rm_ode_error_detail; code:=C.rm_ode_default_options_f32(&o,&d); if e:=statusError[float32](code,&d); e!=nil { panic(e) }; return ode.Options[float32]{Rtol:float32(o.rtol),Atol:float32(o.atol),FirstStep:float32(o.first_step),MaxStep:float32(o.max_step),MaxSteps:uint32(o.max_steps)} }
// ErrorKind extracts a C status kind.
func ErrorKind(code int32) int32 { return int32(C.rm_ode_error_kind(C.int32_t(code))) }
// ErrorKindName returns the C name of a status kind.
func ErrorKindName(code int32) string { return C.GoString(C.rm_ode_error_kind_name(C.int32_t(code))) }
// ValidateOptionsF32 validates float32 options.
func ValidateOptionsF32(o *ode.Options[float32]) error { return ValidateOptions(o) }

// ValidateOptions validates options through Rust.
func ValidateOptions[T ode.Float](o *ode.Options[T]) error {
	_, _, _, e := call(13, nil, nil, T(0), T(0), nil, nil, nil, nil, nil, nil, 0, o, 0)
	return e
}

// ErrorNorm calls the corresponding Rust function; units and buffers follow ode.ErrorNorm.
func ErrorNorm[T ode.Float](err, y0, y1 []T, atol, rtol T) T {
	if len(y0) < len(err) || len(y1) < len(err) {
		return T(math.NaN())
	}
	v, _, _, e := call(0, nil, nil, atol, rtol, err, y0, y1, nil, nil, nil, 0, nil, len(err))
	if e != nil {
		panic(e)
	}
	return v
}

// ErrorNormF32 is the float32 entry point of ErrorNorm.
func ErrorNormF32(err, y0, y1 []float32, atol, rtol float32) float32 {
	return ErrorNorm[float32](err, y0, y1, atol, rtol)
}

// Hermite calls the corresponding Rust function; units and buffers follow ode.Hermite.
func Hermite[T ode.Float](s *ode.Accepted[T], t T, out []T) {
	n := min(len(out), len(s.Y0), len(s.Y1), len(s.F0), len(s.F1))
	o := ode.Options[T]{FirstStep: t}
	_, _, _, e := call(1, nil, nil, s.T0, s.T1, s.Y0[:n], s.Y1[:n], s.F0[:n], s.F1[:n], out[:n], nil, 0, &o, n)
	if e != nil {
		panic(e)
	}
}

// HermiteF32 is the float32 entry point of Hermite.
func HermiteF32(s *ode.Accepted[float32], t float32, out []float32) { Hermite[float32](s, t, out) }

// LuFactor calls the corresponding Rust function; units and buffers follow ode.LuFactor.
func LuFactor[T ode.Float](a []T, n int, pivots []int) error {
	if n < 0 {
		return &ode.InvalidInputError{Name: "n", Reason: "must be greater than 0"}
	}
	_, _, _, e := call(2, nil, nil, T(0), T(0), a, a, nil, nil, nil, pivots, 0, nil, n)
	return e
}

// LuFactorF32 is the float32 entry point of LuFactor.
func LuFactorF32(a []float32, n int, pivots []int) error { return LuFactor[float32](a, n, pivots) }

// LuSolve calls the corresponding Rust function; units and buffers follow ode.LuSolve.
func LuSolve[T ode.Float](a []T, n int, pivots []int, b []T) error {
	if n < 0 {
		return &ode.InvalidInputError{Name: "n", Reason: "must be greater than 0"}
	}
	_, _, _, e := call(3, nil, nil, T(0), T(0), a, a, b, nil, nil, pivots, 0, nil, n)
	return e
}

// LuSolveF32 is the float32 entry point of LuSolve.
func LuSolveF32(a []float32, n int, pivots []int, b []float32) error {
	return LuSolve[float32](a, n, pivots, b)
}

// Step calls the corresponding Rust function; units and buffers follow ode.Step.
func Step[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t, h T, y, k, yNew, estimate []T) error {
	if e := length("y_new", len(yNew), len(y)); e != nil {
		return e
	}
	if e := length("err", len(estimate), len(y)); e != nil {
		return e
	}
	_, _, _, e := call(4, tab, &callbacks[T]{rhs: f}, t, h, y, k, yNew, nil, estimate, nil, 0, nil, len(y))
	return e
}

// StepF32 is the float32 entry point of Step.
func StepF32(tab *ode.Tableau[float32], f func(float32, []float32, []float32), t, h float32, y, k, yNew, estimate []float32) error {
	return Step[float32](tab, f, t, h, y, k, yNew, estimate)
}

// InitialStep calls the corresponding Rust function; units and buffers follow ode.InitialStep.
func InitialStep[T ode.Float](f func(T, []T, []T), t0, t1 T, y, f0 []T, q uint32, o *ode.Options[T], work []T) (T, error) {
	if e := length("f0", len(f0), len(y)); e != nil {
		return 0, e
	}
	v, _, _, e := call(5, nil, &callbacks[T]{rhs: f}, t0, t1, y, f0, nil, work, nil, nil, q, o, len(y))
	return v, e
}

// InitialStepF32 is the float32 entry point of InitialStep.
func InitialStepF32(f func(float32, []float32, []float32), t0, t1 float32, y, f0 []float32, q uint32, o *ode.Options[float32], work []float32) (float32, error) {
	return InitialStep[float32](f, t0, t1, y, f0, q, o, work)
}

// Solve calls the corresponding Rust function; units and buffers follow ode.Solve.
func Solve[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t0, t1 T, y []T, o *ode.Options[T], work []T) (ode.Stats, error) {
	_, s, _, e := call(6, tab, &callbacks[T]{rhs: f}, t0, t1, y, nil, nil, work, nil, nil, 0, o, len(y))
	return s, e
}

// SolveF32 is the float32 entry point of Solve.
func SolveF32(tab *ode.Tableau[float32], f func(float32, []float32, []float32), t0, t1 float32, y []float32, o *ode.Options[float32], work []float32) (ode.Stats, error) {
	return Solve[float32](tab, f, t0, t1, y, o, work)
}

// SolveWith calls the corresponding Rust function; units and buffers follow ode.SolveWith.
func SolveWith[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t0, t1 T, y []T, o *ode.Options[T], work []T, observe func(*ode.Accepted[T]) bool) (ode.Stats, error) {
	_, s, _, e := call(7, tab, &callbacks[T]{rhs: f, observe: observe}, t0, t1, y, nil, nil, work, nil, nil, 0, o, len(y))
	return s, e
}

// SolveWithF32 is the float32 entry point of SolveWith.
func SolveWithF32(tab *ode.Tableau[float32], f func(float32, []float32, []float32), t0, t1 float32, y []float32, o *ode.Options[float32], work []float32, observe func(*ode.Accepted[float32]) bool) (ode.Stats, error) {
	return SolveWith[float32](tab, f, t0, t1, y, o, work, observe)
}

// SolveFixed calls the corresponding Rust function; units and buffers follow ode.SolveFixed.
func SolveFixed[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t0, t1 T, steps uint32, y, work []T) (ode.Stats, error) {
	_, s, _, e := call(8, tab, &callbacks[T]{rhs: f}, t0, t1, y, nil, nil, work, nil, nil, steps, nil, len(y))
	return s, e
}

// SolveFixedF32 is the float32 entry point of SolveFixed.
func SolveFixedF32(tab *ode.Tableau[float32], f func(float32, []float32, []float32), t0, t1 float32, steps uint32, y, work []float32) (ode.Stats, error) {
	return SolveFixed[float32](tab, f, t0, t1, steps, y, work)
}

// SolveDense calls the corresponding Rust function; units and buffers follow ode.SolveDense.
func SolveDense[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), t0 T, y, tOut, yOut []T, o *ode.Options[T], work []T) (ode.Stats, error) {
	_, s, _, e := call(9, tab, &callbacks[T]{rhs: f}, t0, T(0), y, tOut, yOut, work, nil, nil, 0, o, len(y))
	return s, e
}

// SolveDenseF32 is the float32 entry point of SolveDense.
func SolveDenseF32(tab *ode.Tableau[float32], f func(float32, []float32, []float32), t0 float32, y, tOut, yOut []float32, o *ode.Options[float32], work []float32) (ode.Stats, error) {
	return SolveDense[float32](tab, f, t0, y, tOut, yOut, o, work)
}

// SolveEvent calls the corresponding Rust function; units and buffers follow ode.SolveEvent.
func SolveEvent[T ode.Float](tab *ode.Tableau[T], f func(T, []T, []T), g func(T, []T) T, t0, t1 T, y []T, o *ode.Options[T], work []T) (ode.Event[T], error) {
	v, s, found, e := call(10, tab, &callbacks[T]{rhs: f, event: g}, t0, t1, y, nil, nil, work, nil, nil, 0, o, len(y))
	return ode.Event[T]{Found: found, T: v, Stats: s}, e
}

// SolveEventF32 is the float32 entry point of SolveEvent.
func SolveEventF32(tab *ode.Tableau[float32], f func(float32, []float32, []float32), g func(float32, []float32) float32, t0, t1 float32, y []float32, o *ode.Options[float32], work []float32) (ode.Event[float32], error) {
	return SolveEvent[float32](tab, f, g, t0, t1, y, o, work)
}

// Rosenbrock23Step calls the corresponding Rust function; units and buffers follow ode.Rosenbrock23Step.
func Rosenbrock23Step[T ode.Float](f func(T, []T, []T), jac func(T, []T, []T, []T), t, h T, y, out, work []T, pivots []int) error {
	_, _, _, e := call(11, nil, &callbacks[T]{rhs: f, jac: jac}, t, h, y, nil, out, work, nil, pivots, 0, nil, len(y))
	return e
}

// Rosenbrock23StepF32 is the float32 entry point of Rosenbrock23Step.
func Rosenbrock23StepF32(f func(float32, []float32, []float32), jac func(float32, []float32, []float32, []float32), t, h float32, y, out, work []float32, pivots []int) error {
	return Rosenbrock23Step[float32](f, jac, t, h, y, out, work, pivots)
}

// Rosenbrock23 calls the corresponding Rust function; units and buffers follow ode.Rosenbrock23.
func Rosenbrock23[T ode.Float](f func(T, []T, []T), jac func(T, []T, []T, []T), t0, t1 T, y []T, o *ode.Options[T], work []T, pivots []int) (ode.Stats, error) {
	_, s, _, e := call(12, nil, &callbacks[T]{rhs: f, jac: jac}, t0, t1, y, nil, nil, work, nil, pivots, 0, o, len(y))
	return s, e
}

// Rosenbrock23F32 is the float32 entry point of Rosenbrock23.
func Rosenbrock23F32(f func(float32, []float32, []float32), jac func(float32, []float32, []float32, []float32), t0, t1 float32, y []float32, o *ode.Options[float32], work []float32, pivots []int) (ode.Stats, error) {
	return Rosenbrock23[float32](f, jac, t0, t1, y, o, work, pivots)
}
