//go:build cgo && ricemath_capi

package odecgo

import (
	"math"
	"testing"
)

func decay(_ float64, y, dy []float64) { dy[0] = -y[0] }

func TestDop853SolveDecayAndInvalid(t *testing.T) {
	y := []float64{1}
	work := make([]float64, Dop853WorkLen(1))
	if _, err := Dop853Solve(decay, 0, 1, y, nil, work); err != nil {
		t.Fatal(err)
	}
	if math.Abs(y[0]-math.Exp(-1)) > 1e-5 {
		t.Fatalf("y = %v", y[0])
	}
	if _, err := Dop853Solve(decay, 0, 1, []float64{1}, nil, nil); err == nil {
		t.Fatal("short work must fail")
	}
}

func TestDop853CallbackPanicDoesNotCrossC(t *testing.T) {
	defer func() {
		if recover() == nil {
			t.Fatal("panic lost")
		}
	}()
	_, _ = Dop853Solve(func(float64, []float64, []float64) { panic("x") }, 0, 1, []float64{1}, nil, make([]float64, 26))
}

func TestDop853EventAndDense(t *testing.T) {
	y := []float64{1}
	ev, err := Dop853SolveEvent(decay, func(_ float64, y []float64) float64 { return y[0] - 0.5 }, 0, 2, y, nil, make([]float64, 52))
	if err != nil || !ev.Found || math.Abs(ev.T-math.Ln2) > 1e-4 {
		t.Fatalf("%v %v", ev, err)
	}
	out := make([]float64, 2)
	if _, err := Dop853SolveDense(decay, 0, []float64{1}, []float64{0.5, 1}, out, nil, make([]float64, 52)); err != nil || math.Abs(out[1]-math.Exp(-1)) > 1e-4 {
		t.Fatalf("%v %v", out, err)
	}
}
