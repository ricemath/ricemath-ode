package ode

import (
	"errors"
	"math"
	"reflect"
	"strconv"
)

// Sentinels identify error kinds through errors.Is.
var (
	ErrInvalidInput     = errors.New("invalid input")
	ErrStepSizeTooSmall = errors.New("step size too small")
	ErrTooManySteps     = errors.New("too many steps")
	ErrNonFiniteValue   = errors.New("non-finite value")
	ErrSingularMatrix   = errors.New("singular matrix")
)

// InvalidInputError identifies an invalid argument and its reason.
type (
	InvalidInputError struct{ Name, Reason string }
	// StepSizeTooSmallError records the time and step size below time resolution.
	StepSizeTooSmallError[T Float] struct{ T, H T }
	// TooManyStepsError records where the solver exhausted its step limit.
	TooManyStepsError[T Float] struct{ T T }
	// NonFiniteValueError records where the right-hand side was not finite.
	NonFiniteValueError[T Float] struct{ T T }
	// SingularMatrixError identifies the zero pivot column, counting from zero.
	SingularMatrixError struct{ Column int }
)

func number[T Float](v T) string {
	if math.IsInf(float64(v), 1) {
		return "inf"
	}
	if math.IsInf(float64(v), -1) {
		return "-inf"
	}
	return strconv.FormatFloat(float64(v), 'f', -1, reflect.TypeOf(v).Bits())
}

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }
func (e *StepSizeTooSmallError[T]) Error() string {
	return "step size " + number(e.H) + " too small at t = " + number(e.T)
}

func (e *TooManyStepsError[T]) Error() string { return "too many steps, stopped at t = " + number(e.T) }

func (e *NonFiniteValueError[T]) Error() string { return "non-finite value of f at t = " + number(e.T) }

func (e *SingularMatrixError) Error() string {
	return "singular matrix at column " + strconv.Itoa(e.Column)
}

// Is reports whether target is the sentinel for this error kind.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// Is reports whether target is the sentinel for this error kind.
func (e *StepSizeTooSmallError[T]) Is(target error) bool { return target == ErrStepSizeTooSmall }

// Is reports whether target is the sentinel for this error kind.
func (e *TooManyStepsError[T]) Is(target error) bool { return target == ErrTooManySteps }

// Is reports whether target is the sentinel for this error kind.
func (e *NonFiniteValueError[T]) Is(target error) bool { return target == ErrNonFiniteValue }

// Is reports whether target is the sentinel for this error kind.
func (e *SingularMatrixError) Is(target error) bool { return target == ErrSingularMatrix }
