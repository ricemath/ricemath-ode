//go:build cgo

package odecgo

/*
#include "ricemath_ode.h"
*/
import "C"

import (
	"math"
	"runtime/cgo"
	"unsafe"

	ode "github.com/ricemath/ricemath-ode-rust/go"
)

type callbacks[T ode.Float] struct {
	rhs        func(T, []T, []T)
	jac        func(T, []T, []T, []T)
	event      func(T, []T) T
	observe    func(*ode.Accepted[T]) bool
	panicked   bool
	panicValue any
}

func borrowed[T ode.Float](p unsafe.Pointer, n C.size_t) []T { return unsafe.Slice((*T)(p), int(n)) }

func context[T ode.Float](h C.uintptr_t) *callbacks[T] { return cgo.Handle(h).Value().(*callbacks[T]) }

// protect keeps panics on the Go side of the C boundary and poisons outputs.
func protect[T ode.Float](cb *callbacks[T], f func(), outputs ...[]T) {
	defer func() {
		if v := recover(); v != nil {
			cb.panicked = true
			cb.panicValue = v
		}
		if cb.panicked {
			for _, s := range outputs {
				for i := range s {
					s[i] = T(math.NaN())
				}
			}
		}
	}()
	if !cb.panicked {
		f()
	}
}

//export goRHS64
func goRHS64(t C.double, y, dy unsafe.Pointer, n C.size_t, h C.uintptr_t) {
	cb := context[float64](h)
	d := borrowed[float64](dy, n)
	protect(cb, func() { cb.rhs(float64(t), borrowed[float64](y, n), d) }, d)
}

//export goJac64
func goJac64(t C.double, y, a, b unsafe.Pointer, n C.size_t, h C.uintptr_t) {
	cb := context[float64](h)
	ja, jt := borrowed[float64](a, n*n), borrowed[float64](b, n)
	protect(cb, func() { cb.jac(float64(t), borrowed[float64](y, n), ja, jt) }, ja, jt)
}

//export goEvent64
func goEvent64(t C.double, y unsafe.Pointer, n C.size_t, h C.uintptr_t) C.double {
	cb := context[float64](h)
	out := []float64{float64(math.NaN())}
	protect(cb, func() { out[0] = cb.event(float64(t), borrowed[float64](y, n)) }, out)
	return C.double(out[0])
}

//export goObserve64
func goObserve64(p unsafe.Pointer, h C.uintptr_t) C.int32_t {
	cb := context[float64](h)
	s := (*C.rm_ode_accepted)(p)
	stop := true
	protect(cb, func() {
		a := ode.Accepted[float64]{T0: float64(s.t0), T1: float64(s.t1), Y0: borrowed[float64](unsafe.Pointer(s.y0), s.n), Y1: borrowed[float64](unsafe.Pointer(s.y1), s.n), F0: borrowed[float64](unsafe.Pointer(s.f0), s.n), F1: borrowed[float64](unsafe.Pointer(s.f1), s.n)}
		stop = cb.observe(&a)
	})
	if stop || cb.panicked {
		return 1
	}
	return 0
}

//export goRHS32
func goRHS32(t C.float, y, dy unsafe.Pointer, n C.size_t, h C.uintptr_t) {
	cb := context[float32](h)
	d := borrowed[float32](dy, n)
	protect(cb, func() { cb.rhs(float32(t), borrowed[float32](y, n), d) }, d)
}

//export goJac32
func goJac32(t C.float, y, a, b unsafe.Pointer, n C.size_t, h C.uintptr_t) {
	cb := context[float32](h)
	ja, jt := borrowed[float32](a, n*n), borrowed[float32](b, n)
	protect(cb, func() { cb.jac(float32(t), borrowed[float32](y, n), ja, jt) }, ja, jt)
}

//export goEvent32
func goEvent32(t C.float, y unsafe.Pointer, n C.size_t, h C.uintptr_t) C.float {
	cb := context[float32](h)
	out := []float32{float32(math.NaN())}
	protect(cb, func() { out[0] = cb.event(float32(t), borrowed[float32](y, n)) }, out)
	return C.float(out[0])
}

//export goObserve32
func goObserve32(p unsafe.Pointer, h C.uintptr_t) C.int32_t {
	cb := context[float32](h)
	s := (*C.rm_ode_accepted_f32)(p)
	stop := true
	protect(cb, func() {
		a := ode.Accepted[float32]{T0: float32(s.t0), T1: float32(s.t1), Y0: borrowed[float32](unsafe.Pointer(s.y0), s.n), Y1: borrowed[float32](unsafe.Pointer(s.y1), s.n), F0: borrowed[float32](unsafe.Pointer(s.f0), s.n), F1: borrowed[float32](unsafe.Pointer(s.f1), s.n)}
		stop = cb.observe(&a)
	})
	if stop || cb.panicked {
		return 1
	}
	return 0
}
