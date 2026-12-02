package ode

import (
	"math"
	"testing"
)

// Given generated fixtures, when replayed, then O, X and error checks pass in both precisions.
func TestPart3Replay(t *testing.T) { part3Replay[float64](t); part3Replay[float32](t) }
func part3Replay[T Float](t *testing.T) {
	for _, r := range []replayReport{replayNorm(t, ErrorNorm[T]), replayStart(t, InitialStep[T]), replayHermite(t, Hermite[T])} {
		t.Logf("%+v", r)
	}
}

// Given event parts, when constructed, then all counters and values survive unchanged.
func TestEventStatsAccepted(t *testing.T) {
	s := Stats{Steps: 3, Accepted: 2, Rejected: 1, Evaluations: 7, Jacobians: 4}
	e := NewEvent(true, 1.5, s)
	if !e.Found || e.T != 1.5 || e.Stats != s {
		t.Fatal(e)
	}
}

// Given a cubic step, when evaluated inside and at its ends, then values are exact to rounding.
func TestHermiteExactForCubics(t *testing.T) {
	y := func(t float64) float64 { return 2*t*t*t - t + 1 }
	dy := func(t float64) float64 { return 6*t*t - 1 }
	s := Accepted[float64]{T0: 1, T1: 3, Y0: []float64{y(1)}, Y1: []float64{y(3)}, F0: []float64{dy(1)}, F1: []float64{dy(3)}}
	for _, time := range []float64{1, 1.5, 2.25, 2.9, 3} {
		out := []float64{0}
		Hermite(&s, time, out)
		if math.Abs(out[0]-y(time)) > 64*float64(epsilon[float64]())*math.Abs(y(time)) {
			t.Fatal(time, out)
		}
	}
	s = Accepted[float64]{T0: 1, T1: 1.5, Y0: []float64{0.3, -2}, Y1: []float64{0.7, 4}, F0: []float64{1, 9}, F1: []float64{-1, 3}}
	for _, time := range []float64{1, 1.5} {
		out := make([]float64, 2)
		Hermite(&s, time, out)
		want := s.Y0
		if time == s.T1 {
			want = s.Y1
		}
		for i := range out {
			if math.Float64bits(out[i]) != math.Float64bits(want[i]) {
				t.Fatal(out, want)
			}
		}
	}
}

// Given empty or elementary errors, when normalized, then the RMS definition holds.
func TestErrorNormEmpty(t *testing.T) {
	if ErrorNorm[float64](nil, nil, nil, 1, 1) != 0 || abs(ErrorNorm([]float32{3, 4}, []float32{0, 0}, []float32{0, 0}, 1, 0)-sqrt(float32(12.5))) > 4*epsilon[float32]() {
		t.Fatal("RMS")
	}
}
