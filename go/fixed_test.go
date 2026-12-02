package ode

import (
	"math"
	"strconv"
	"testing"

	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

// fixedTableau supplies coefficients already published in src/fixed.rs; their Go API belongs to another row.
func fixedTableau[T Float](name string) Tableau[T] {
	switch name {
	case "euler":
		return NewTableau[T](name, [][]float64{{0}}, []float64{1}, []float64{0}, []float64{0}, 1, 0, false)
	case "heun":
		return NewTableau[T](name, [][]float64{{0, 0}, {1, 0}}, []float64{0.5, 0.5}, []float64{0, 0}, []float64{0, 1}, 2, 0, false)
	case "rk38":
		return NewTableau[T](name, [][]float64{{0, 0, 0, 0}, {1. / 3, 0, 0, 0}, {-1. / 3, 1, 0, 0}, {1, -1, 1, 0}}, []float64{1. / 8, 3. / 8, 3. / 8, 1. / 8}, []float64{0, 0, 0, 0}, []float64{0, 1. / 3, 2. / 3, 1}, 4, 0, false)
	case "rk4":
		return NewTableau[T](name, [][]float64{{0, 0, 0, 0}, {0.5, 0, 0, 0}, {0, 0.5, 0, 0}, {0, 0, 1, 0}}, []float64{1. / 6, 1. / 3, 1. / 3, 1. / 6}, []float64{0, 0, 0, 0}, []float64{0, 0.5, 0.5, 1}, 4, 0, false)
	default:
		return testTableau[T](name)
	}
}

func TestSolveFixedReplay(t *testing.T) { fixedReplay[float64](t); fixedReplay[float32](t) }
func fixedReplay[T Float](t *testing.T) {
	for _, method := range []string{"rk4", "bs23"} {
		tab := fixedTableau[T](method)
		r := replay(t, "solve_fixed", method, func(c replayCase) (replayOutcome[T], error) {
			y := optionProblem[T](c["problem"])
			size := WorkLen(tab.Stages(), len(y))
			if c["variant"] == "short_work" {
				size--
			}
			s, e := SolveFixed(&tab, func(time T, y, dy []T) { optionRHS(c["problem"], time, y, dy) }, T(c.num("t0")), T(c.num("t1")), uint32(c.num("extra")), y, make([]T, size))
			return replayOutcome[T]{Values: y, Steps: &s.Steps}, e
		})
		part3Check(t, r.Rows == 30 && r.ErrorRows == 3, r)
		t.Logf("SolveFixed %s f32=%v: %+v", method, is32[T](), r)
	}
}

func TestRichardsonWorkLen(t *testing.T) {
	largest := int(^uint(0) >> 1)
	for _, c := range []struct{ stages, n, want int }{{4, 1, 8}, {4, 0, 0}, {4, largest, largest}, {largest, 2, largest}, {-1, 2, 0}, {4, -1, 0}} {
		part3Check(t, RichardsonWorkLen(c.stages, c.n) == c.want, c)
	}
}

func TestSolveFixedRichardsonReplay(t *testing.T) {
	richardsonReplay[float64](t)
	richardsonReplay[float32](t)
}

func richardsonReplay[T Float](t *testing.T) {
	file := "fixed_richardson.tsv"
	if is32[T]() {
		file = "fixed_richardson_f32.tsv"
	}
	table, e := fixture.Read("../tests/data/" + file)
	if e != nil {
		t.Fatal(e)
	}
	for _, row := range table.Rows {
		c := replayCase{}
		for i, key := range table.Columns {
			c[key] = row[i]
		}
		tab := fixedTableau[T](c["method"])
		y := optionProblem[T](c["problem"])
		if c["problem"] == "logistic" {
			y[0] = 0.25
		}
		estimate, w := make([]T, len(y)), make([]T, RichardsonWorkLen(tab.Stages(), len(y)))
		steps := uint32(c.num("steps"))
		steps, estimate, w = richardsonInvalid(c, &tab, steps, estimate, w)
		calls := uint32(0)
		s, e := SolveFixedRichardson(&tab, func(time T, y, dy []T) { calls++; optionRHS(c["problem"], time, y, dy) }, 0, 1, steps, y, estimate, w)
		if c["kind"] == "error" {
			part3Check(t, replayError("InvalidInput:"+c["o"], e) && calls == 0, c, e)
			continue
		}
		part3Check(t, e == nil && s.Steps == 3*steps && s.Accepted == s.Steps && s.Evaluations == calls && int(calls) == 3*int(steps)*tab.Stages() && s.Rejected == 0 && s.Jacobians == 0, c, s, e)
		index, parse := strconv.Atoi(c["i"])
		part3Check(t, parse == nil, parse)
		value := float64(y[index])
		if c["kind"] == "err" {
			value = float64(estimate[index])
		}
		oracle, bound := c.num("o"), c.num("k")*float64(epsilon[T]())*c.num("scale")
		part3Check(t, math.Abs(value-oracle) <= bound, c, value, bound)
		if c["kind"] == "y" {
			x := c.num("x")
			part3Check(t, math.Abs(math.Abs(value-x)-math.Abs(oracle-x)) <= bound+1e-15, c, "route X")
		}
	}
	part3Check(t, len(table.Rows) == 124, len(table.Rows))
	t.Logf("SolveFixedRichardson %s: %d rows", file, len(table.Rows))
}

func TestSolveFixedProperties(t *testing.T) {
	tab := fixedTableau[float64]("rk4")
	run := func(steps uint32) float64 {
		y := []float64{1}
		calls := uint32(0)
		s, e := SolveFixed(&tab, func(_ float64, y, dy []float64) { calls++; dy[0] = -y[0] }, 0, 1, steps, y, make([]float64, 6))
		part3Check(t, e == nil && s == (Stats{Steps: steps, Accepted: steps, Evaluations: 4 * steps}) && calls == 4*steps, s, e, calls)
		return y[0]
	}
	slope := math.Log2(math.Abs(run(20)-math.Exp(-1)) / math.Abs(run(40)-math.Exp(-1)))
	part3Check(t, math.Abs(slope-4) < 0.2, slope)
	run(10)
	_, e := SolveFixed(&tab, func(_ float64, _, _ []float64) { t.Fatal("unexpected callback") }, 0, 1, 0, nil, nil)
	part3Check(t, replayError("InvalidInput:steps", e), e)
	y := []float64{1, 2}
	s, e := SolveFixed(&tab, func(_ float64, y, dy []float64) { copy(dy, y) }, 0.5, 0.5, 5, y, make([]float64, 12))
	part3Check(t, e == nil && y[0] == 1 && y[1] == 2 && s.Steps == 5 && s.Evaluations == 20, y, s, e)
}

func TestSolveFixedRichardsonDecay(t *testing.T) {
	tab := fixedTableau[float64]("rk4")
	exact := math.Exp(-1)
	run := func(steps uint32) (float64, float64) {
		y, estimate := []float64{1}, []float64{0}
		_, e := SolveFixedRichardson(&tab, func(_ float64, y, dy []float64) { dy[0] = -y[0] }, 0, 1, steps, y, estimate, make([]float64, 8))
		part3Check(t, e == nil, e)
		return y[0], estimate[0]
	}
	y, e1 := run(10)
	_, e2 := run(20)
	fine := []float64{1}
	_, e := SolveFixed(&tab, func(_ float64, y, dy []float64) { dy[0] = -y[0] }, 0, 1, 20, fine, make([]float64, 6))
	part3Check(t, e == nil, e)
	trueError := exact - fine[0]
	part3Check(t, math.Abs(y-exact) < math.Abs(trueError) && math.Abs(e1-trueError) <= 0.2*math.Abs(trueError) && e1/e2 > 8 && e1/e2 < 32, y, e1, e2)
}

func richardsonInvalid[T Float](c replayCase, tab *Tableau[T], steps uint32, estimate, work []T) (uint32, []T, []T) {
	if c["kind"] == "error" {
		switch c["o"] {
		case "steps":
			steps = ^uint32(0)
		case "tableau":
			tab.Order = 0
		case "err":
			estimate = nil
		case "work":
			work = work[:len(work)-1]
		}
	}
	return steps, estimate, work
}

// Given several invalid arguments, when either fixed solver runs, then the first Rust check wins without callbacks.
func TestSolveFixedInputOrder(t *testing.T) {
	tab := fixedTableau[float64]("rk4")
	for _, c := range []struct {
		start, end float64
		steps      uint32
		y          []float64
		want       string
	}{
		{math.NaN(), math.Inf(1), 0, nil, "t0"},
		{0, math.Inf(1), 0, nil, "t1"},
		{0, 1, 0, nil, "steps"},
		{0, 1, 1, nil, "y"},
		{0, 1, 1, []float64{math.NaN()}, "y"},
		{0, 1, 1, []float64{1}, "work"},
	} {
		f := func(_ float64, _, _ []float64) { t.Fatal("unexpected callback") }
		_, e := SolveFixed(&tab, f, c.start, c.end, c.steps, c.y, nil)
		part3Check(t, replayError("InvalidInput:"+c.want, e), c, e)
		_, e = SolveFixedRichardson(&tab, f, c.start, c.end, c.steps, c.y, make([]float64, len(c.y)), nil)
		part3Check(t, replayError("InvalidInput:"+c.want, e), c, e)
	}
}

// Given oversized buffers and equal times, when Richardson runs, then only the state-sized error prefix changes.
func TestSolveFixedRichardsonBuffers(t *testing.T) {
	tab := fixedTableau[float64]("rk4")
	y, estimate := []float64{1}, []float64{9, 7}
	w := make([]float64, 10)
	w[8] = 3
	w[9] = 4
	s, e := SolveFixedRichardson(&tab, func(_ float64, y, dy []float64) { dy[0] = -y[0] }, 0.5, 0.5, 5, y, estimate, w)
	part3Check(t, e == nil && y[0] == 1 && estimate[0] == 0 && estimate[1] == 7 && w[8] == 3 && w[9] == 4 && s.Steps == 15 && s.Evaluations == 60, y, estimate, w, s, e)
}
