package ode

import (
	"math"
	"reflect"
)

// Abs, comparisons and conversions are exact IEEE operations (conversions round),
// matching Rust/libm for both types. Sqrt is correctly rounded for float64; the
// float32 wrapper rounds a float64 result again. Pow, Exp, Sin and Cos use Go's
// algorithms, not libm; float32 computes in float64 before rounding. These
// transcendental wrappers agree within fixture tolerances, not necessarily bits.
func is32[T Float]() bool { var v T; return reflect.TypeOf(v).Bits() == 32 }

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func fromLen[T Float](n int) T {
	if uint64(n) > math.MaxUint32 {
		return fromU32[T](math.MaxUint32)
	}
	return fromU32[T](uint32(n))
}

func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func powf[T Float](x, e T) T     { return T(math.Pow(float64(x), float64(e))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }
func sin[T Float](x T) T         { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T         { return T(math.Cos(float64(x))) }
func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return nil
}

func checkState[T Float](y []T) error {
	if len(y) == 0 {
		return &InvalidInputError{Name: "y", Reason: "must hold at least one value"}
	}
	for _, v := range y {
		if !isFinite(v) {
			return &InvalidInputError{Name: "y", Reason: "each value must be finite"}
		}
	}
	return nil
}

func checkLen[U any](name string, s []U, needed int) error {
	if len(s) < needed {
		return &InvalidInputError{Name: name, Reason: "is shorter than the length that the function needs"}
	}
	return nil
}
