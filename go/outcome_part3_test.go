package ode

import (
	"errors"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"math"
	"strings"
	"testing"
)

// Given generated fixtures, when replayed, then O, X and error checks pass in both precisions.
func TestPart3Replay(t *testing.T) { part3Replay[float64](t); part3Replay[float32](t) }

func part3Replay[T Float](t *testing.T) {
	for i, r := range []replayReport{replayNorm(t, ErrorNorm[T]), replayStart(t, InitialStep[T]), replayHermite(t, Hermite[T])} {
		part3Check(t, !(r.Rows != []int{23, 74, 30}[i] || r.ErrorRows != []int{0, 2, 0}[i]), r)
		t.Logf("%+v", r)
	}
}

// Given event parts, when constructed, then all counters and values survive unchanged.
func TestEventStatsAccepted(t *testing.T) {
	s := Stats{Steps: 3, Accepted: 2, Rejected: 1, Evaluations: 7, Jacobians: 4}
	e := NewEvent(true, 1.5, s)
	part3Check(t, !(!e.Found || e.T != 1.5 || e.Stats != s), e)
}

// Given a cubic step, when evaluated inside and at its ends, then values are exact to rounding.
func TestHermiteExactForCubics(t *testing.T) {
	y := func(t float64) float64 { return 2*t*t*t - t + 1 }
	dy := func(t float64) float64 { return 6*t*t - 1 }
	s := Accepted[float64]{T0: 1, T1: 3, Y0: []float64{y(1)}, Y1: []float64{y(3)}, F0: []float64{dy(1)}, F1: []float64{dy(3)}}
	for _, time := range []float64{1, 1.5, 2.25, 2.9, 3} {
		out := []float64{0}
		Hermite(&s, time, out)
		part3Check(t, !(math.Abs(out[0]-y(time)) > 64*float64(epsilon[float64]())*math.Abs(y(time))), time, out)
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
			part3Check(t, !(math.Float64bits(out[i]) != math.Float64bits(want[i])), out, want)
		}
	}
}

// Given empty or elementary errors, when normalized, then the RMS definition holds.
func TestErrorNormEmpty(t *testing.T) {
	part3Check(t, !(ErrorNorm[float64](nil, nil, nil, 1, 1) != 0 || abs(ErrorNorm([]float32{3, 4}, []float32{0, 0}, []float32{0, 0}, 1, 0)-sqrt(float32(12.5))) > 4*epsilon[float32]()), "RMS")
}

// Given invalid inputs and short spans, when choosing a step, then checks precede callback and limits hold.
func TestInitialStepChecksAndLimits(t *testing.T) {
	o := Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
	f := func(_ float64, y, dy []float64) {
		for i := range dy {
			dy[i] = -y[i]
		}
	}
	for _, tc := range []struct {
		t0, t1   float64
		y, f0, w []float64
		name     string
	}{
		{math.NaN(), math.NaN(), nil, nil, nil, "t0"},
		{0, math.Inf(1), nil, nil, nil, "t1"},
		{0, 0, nil, nil, nil, "t1"},
		{0, 1, nil, nil, nil, "y"},
		{0, 1, []float64{math.NaN()}, nil, nil, "y"},
		{0, 1, []float64{1}, nil, nil, "f0"},
		{0, 1, []float64{1}, []float64{-1}, []float64{0}, "work"},
	} {
		_, err := InitialStep(f, tc.t0, tc.t1, tc.y, tc.f0, 2, &o, tc.w)
		var e *InvalidInputError
		part3Check(t, !(!errors.As(err, &e) || e.Name != tc.name), tc.name, err)
	}
	for _, end := range []float64{1e-9, -1} {
		h, err := InitialStep(f, 0, end, []float64{1}, []float64{-1}, 2, &o, make([]float64, 2))
		part3Check(t, !(err != nil || h <= 0 || h > math.Abs(end) || (end == 1e-9 && h != end)), h, err)
	}
	zero := func(_ float64, _, dy []float64) { clear(dy) }
	h, err := InitialStep(zero, 0., 10., []float64{0}, []float64{0}, 4, &o, make([]float64, 2))
	part3Check(t, !(err != nil || h != 1e-6), h, err)
}

// Given a BS23 tableau and an unembedded method, when inspected, then shape, weights and orders agree.
func TestTableauShape(t *testing.T) {
	tab := NewTableau[float64]("bs23", [][]float64{{0, 0, 0, 0}, {0.5, 0, 0, 0}, {0, 0.75, 0, 0}, {2. / 9, 1. / 3, 4. / 9, 0}}, []float64{2. / 9, 1. / 3, 4. / 9, 0}, []float64{-5. / 72, 1. / 12, 1. / 9, -1. / 8}, []float64{0, 0.5, 0.75, 1}, 3, 2, true)
	part3Check(t, !(tab.Name != "bs23" || tab.Stages() != 4 || tab.StepOrder() != 2 || !tab.Fsal), tab)
	var b, e float64
	for i, row := range tab.A {
		var sum float64
		for _, v := range row {
			sum += v
		}
		part3Check(t, !(math.Abs(sum-tab.C[i]) > 4*epsilon[float64]()), row)
		b += tab.B[i]
		e += tab.E[i]
	}
	part3Check(t, !(math.Abs(b-1) > 4*epsilon[float64]() || math.Abs(e) > 4*epsilon[float64]()), b, e)
	part3Check(t, !(NewTableau[float32]("x", nil, []float64{1}, nil, nil, 1, 0, false).StepOrder() != 0), "order")
}

type replayDiagnostics struct{ messages []string }

func (d *replayDiagnostics) Helper() {}
func (d *replayDiagnostics) Errorf(f string, a ...any) {
	d.messages = append(d.messages, fmt.Sprintf(f, a...))
}

// Given corrupted oracle values or absent functions, when replayed, then one failed-rows report is produced.
func TestReplayRejectsCorruption(t *testing.T) {
	for _, function := range []string{"error_norm", "absent"} {
		d := &replayDiagnostics{}
		replay(d, function, "-", func(c replayCase) (replayOutcome[float64], error) {
			return replayOutcome[float64]{Values: []float64{c.num("o") * (1 + 1e-6)}}, nil
		})
		part3Check(t, !(len(d.messages) != 1 || !strings.HasPrefix(d.messages[0], "failed rows")), d.messages)
	}
}

// Given exported functions, when Go syntax is parsed, then every declaration has documentation.
func TestPart3FunctionDocs(t *testing.T) {
	for _, name := range []string{"outcome.go", "tableau.go", "control.go", "hermite.go"} {
		f, e := parser.ParseFile(token.NewFileSet(), name, nil, parser.ParseComments)
		part3Check(t, !(e != nil), e)
		for _, decl := range f.Decls {
			if fn, ok := decl.(*ast.FuncDecl); ok && fn.Name.IsExported() {
				part3Check(t, fn.Doc != nil, name, fn.Name.Name)
			}
		}
	}
}

func part3Check(t *testing.T, ok bool, details ...any) {
	t.Helper()
	if !ok {
		t.Fatal(details...)
	}
}
