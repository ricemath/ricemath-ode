package ode

import (
	"errors"
	"math"
	"testing"
)

// d510Variants reaches each error variant through a solver call in precision T and checks its details.
func d510Variants[T Float](t *testing.T, precision string) {
	t.Helper()
	tab := testTableau[T]("dopri5")
	work := make([]T, WorkLen(tab.Stages(), 1))
	opts := func(rtol T, maxSteps uint32) *Options[T] {
		return &Options[T]{Rtol: rtol, Atol: 1e-6, MaxStep: T(math.Inf(1)), MaxSteps: maxSteps}
	}
	decay := func(_ T, y, dy []T) { dy[0] = -y[0] }
	blowUp := func(_ T, y, dy []T) { dy[0] = y[0] * y[0] }
	nan := func(_ T, _, dy []T) { dy[0] = T(math.NaN()) }

	_, err := Solve(&tab, decay, 0, 1, []T{1}, opts(-1, 1000), work)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || !errors.Is(err, ErrInvalidInput) || invalid.Name != "rtol" {
		t.Fatalf("%s InvalidInput: got %v", precision, err)
	}
	_, err = Solve(&tab, blowUp, 0, 2, []T{1}, opts(1e-6, 100000), work)
	var small *StepSizeTooSmallError[T]
	if !errors.As(err, &small) || !errors.Is(err, ErrStepSizeTooSmall) || small.T <= 0 || small.T >= 2 || small.H < 0 || math.IsNaN(float64(small.H)) {
		t.Fatalf("%s StepSizeTooSmall: got %v", precision, err)
	}
	_, err = Solve(&tab, decay, 0, 1, []T{1}, opts(1e-6, 1), work)
	var many *TooManyStepsError[T]
	if !errors.As(err, &many) || !errors.Is(err, ErrTooManySteps) || many.T < 0 || many.T >= 1 {
		t.Fatalf("%s TooManySteps: got %v", precision, err)
	}
	_, err = Solve(&tab, nan, 0, 1, []T{1}, opts(1e-6, 1000), work)
	var nonFinite *NonFiniteValueError[T]
	if !errors.As(err, &nonFinite) || !errors.Is(err, ErrNonFiniteValue) || nonFinite.T != 0 {
		t.Fatalf("%s NonFiniteValue: got %v", precision, err)
	}
	err = LuFactor([]T{0, 0, 0, 0}, 2, make([]int, 2))
	var singular *SingularMatrixError
	if !errors.As(err, &singular) || !errors.Is(err, ErrSingularMatrix) || singular.Column != 0 {
		t.Fatalf("%s SingularMatrix: got %v", precision, err)
	}
}

// Given one call per error variant, when it runs in f64 and f32, then each variant and its details are reached (D5.10).
func TestD510EveryErrorVariantIsReachedWithDetails(t *testing.T) {
	d510Variants[float64](t, "f64")
	d510Variants[float32](t, "f32")
}

// Given a panicking callback, when Solve runs, then the panic reaches the caller and the package stays usable (D5.15).
func TestD515CallbackFailureContract(t *testing.T) {
	tab := testTableau[float64]("dopri5")
	work := make([]float64, WorkLen(tab.Stages(), 1))
	opts := &Options[float64]{Rtol: 1e-6, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 1000}
	boom := errors.New("callback failed")
	func() {
		defer func() {
			if r, ok := recover().(error); !ok || !errors.Is(r, boom) {
				t.Fatalf("got panic %v, want the callback panic", r)
			}
		}()
		_, err := Solve(&tab, func(_ float64, _, _ []float64) { panic(boom) }, 0, 1, []float64{1}, opts, work)
		t.Fatalf("Solve returned err %v, want the callback panic", err)
	}()
	y := []float64{1}
	if _, err := Solve(&tab, func(_ float64, y, dy []float64) { dy[0] = -y[0] }, 0, 1, y, opts, work); err != nil || math.Abs(y[0]-math.Exp(-1)) > 1e-4 {
		t.Fatalf("after panic: y %v, err %v", y, err)
	}
}
