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
	panicValue any
}

func borrowed[T ode.Float](p unsafe.Pointer, n C.size_t) []T { return unsafe.Slice((*T)(p), int(n)) }

type callback interface {
	rhsCall(float64, unsafe.Pointer, unsafe.Pointer, C.size_t)
	jacCall(float64, unsafe.Pointer, unsafe.Pointer, unsafe.Pointer, C.size_t)
	eventCall(float64, unsafe.Pointer, C.size_t) float64
	observeCall(float64, float64, unsafe.Pointer, unsafe.Pointer, unsafe.Pointer, unsafe.Pointer, C.size_t) C.int32_t
}

func context(h C.uintptr_t) callback {
	cb, ok := cgo.Handle(h).Value().(callback)
	if !ok {
		panic("odecgo: invalid callback context")
	}
	return cb
}

func (cb *callbacks[T]) protect(f func()) {
	defer func() {
		if v := recover(); v != nil {
			cb.panicValue = v
		}
	}()
	if cb.panicValue == nil {
		f()
	}
}

func (cb *callbacks[T]) rhsCall(t float64, y, dy unsafe.Pointer, n C.size_t) {
	d := borrowed[T](dy, n)
	cb.protect(func() { cb.rhs(T(t), borrowed[T](y, n), d) })
	if cb.panicValue != nil {
		for i := range d {
			d[i] = T(math.NaN())
		}
	}
}

func (cb *callbacks[T]) jacCall(t float64, y, a, b unsafe.Pointer, n C.size_t) {
	ja, jt := borrowed[T](a, n*n), borrowed[T](b, n)
	cb.protect(func() { cb.jac(T(t), borrowed[T](y, n), ja, jt) })
	if cb.panicValue != nil {
		for i := range ja {
			ja[i] = T(math.NaN())
		}
		for i := range jt {
			jt[i] = T(math.NaN())
		}
	}
}

func (cb *callbacks[T]) eventCall(t float64, y unsafe.Pointer, n C.size_t) float64 {
	out := T(math.NaN())
	cb.protect(func() { out = cb.event(T(t), borrowed[T](y, n)) })
	return float64(out)
}

func (cb *callbacks[T]) observeCall(t0, t1 float64, y0, y1, f0, f1 unsafe.Pointer, n C.size_t) C.int32_t {
	stop := true
	cb.protect(func() {
		a := ode.Accepted[T]{T0: T(t0), T1: T(t1), Y0: borrowed[T](y0, n), Y1: borrowed[T](y1, n), F0: borrowed[T](f0, n), F1: borrowed[T](f1, n)}
		stop = cb.observe(&a)
	})
	if stop || cb.panicValue != nil {
		return 1
	}
	return 0
}

//export goRHS64
func goRHS64(t C.double, y, dy unsafe.Pointer, n C.size_t, h C.uintptr_t) {
	context(h).rhsCall(float64(t), y, dy, n)
}

//export goJac64
func goJac64(t C.double, y, a, b unsafe.Pointer, n C.size_t, h C.uintptr_t) {
	context(h).jacCall(float64(t), y, a, b, n)
}

//export goEvent64
func goEvent64(t C.double, y unsafe.Pointer, n C.size_t, h C.uintptr_t) C.double {
	return C.double(context(h).eventCall(float64(t), y, n))
}

//export goObserve64
func goObserve64(p unsafe.Pointer, h C.uintptr_t) C.int32_t {
	s := (*C.rm_ode_accepted)(p)
	return context(h).observeCall(float64(s.t0), float64(s.t1), unsafe.Pointer(s.y0), unsafe.Pointer(s.y1), unsafe.Pointer(s.f0), unsafe.Pointer(s.f1), s.n)
}

//export goRHS32
func goRHS32(t C.float, y, dy unsafe.Pointer, n C.size_t, h C.uintptr_t) {
	context(h).rhsCall(float64(t), y, dy, n)
}

//export goJac32
func goJac32(t C.float, y, a, b unsafe.Pointer, n C.size_t, h C.uintptr_t) {
	context(h).jacCall(float64(t), y, a, b, n)
}

//export goEvent32
func goEvent32(t C.float, y unsafe.Pointer, n C.size_t, h C.uintptr_t) C.float {
	return C.float(context(h).eventCall(float64(t), y, n))
}

//export goObserve32
func goObserve32(p unsafe.Pointer, h C.uintptr_t) C.int32_t {
	s := (*C.rm_ode_accepted_f32)(p)
	return context(h).observeCall(float64(s.t0), float64(s.t1), unsafe.Pointer(s.y0), unsafe.Pointer(s.y1), unsafe.Pointer(s.f0), unsafe.Pointer(s.f1), s.n)
}
