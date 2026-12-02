package ode

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

func TestSolveIntegralReplay(t *testing.T) { integralReplay[float64](t); integralReplay[float32](t) }

func integralReplay[T Float](t *testing.T) {
	file := "solve_integral.tsv"
	if is32[T]() {
		file = "solve_integral_f32.tsv"
	}
	table, e := fixture.Read("../tests/data/" + file)
	if e != nil {
		t.Fatal(e)
	}
	count := 0
	for _, row := range table.Rows {
		for run := range strings.Split(row[3], ";") {
			c := replayCase{}
			for j, key := range table.Columns {
				values := strings.Split(row[j], ";")
				c[key] = values[min(run, len(values)-1)]
			}
			integralRun[T](t, c)
			count++
		}
	}
	part3Check(t, len(table.Rows) == 9, len(table.Rows))
	t.Logf("SolveIntegral %s: %d rows, %d runs", file, len(table.Rows), count)
}

func integralRun[T Float](t *testing.T, c replayCase) {
	tab := testTableau[T](c["method"])
	y := optionProblem[T](c["problem"])
	z := make([]T, len(y))
	w := make([]T, WorkLen(tab.Stages(), len(y)))
	o := replayOptionsFor[T](c)
	start, end := T(0), T(c.num("t1"))
	variant := c["variant"]
	if set := map[string]func(){
		"t0": func() { start = T(math.NaN()) }, "t1": func() { end = T(math.Inf(1)) },
		"empty": func() { y = nil }, "nonfinite": func() { y[0] = T(math.NaN()) },
		"integral": func() { z = nil }, "rtol": func() { o.Rtol = -1 },
		"work": func() { w = nil }, "steps": func() { o.MaxSteps = 1 },
	}[variant]; set != nil {
		set()
	}
	s, e := SolveIntegral(&tab, func(time T, y, dy []T) {
		if c["problem"] == "cubic" {
			dy[0] = T(3*time) * time
		} else {
			optionRHS(c["problem"], time, y, dy)
		}
	}, start, end, y, z, &o, w)
	if variant != "-" {
		want := map[string]string{"t0": "InvalidInput:t0", "t1": "InvalidInput:t1", "empty": "InvalidInput:y", "nonfinite": "InvalidInput:y", "integral": "InvalidInput:integral", "rtol": "InvalidInput:rtol", "work": "InvalidInput:work", "steps": "TooManySteps"}[variant]
		part3Check(t, replayError(want, e), c, e)
		return
	}
	part3Check(t, e == nil, c, e)
	checkIntegralValues(t, c, z, &o, s)
}

func checkIntegralValues[T Float](t *testing.T, c replayCase, z []T, o *Options[T], s Stats) {
	oracle, e := fixture.Floats(c["o"], ",")
	part3Check(t, e == nil, e)
	k, e := fixture.Floats(c["k"], ",")
	part3Check(t, e == nil, e)
	x, e := fixture.Floats(c["x"], ",")
	part3Check(t, e == nil, e)
	for i, v := range z {
		bound := k[i] * (float64(o.Atol) + float64(o.Rtol)*math.Abs(oracle[i]))
		part3Check(t, math.Abs(float64(v)-oracle[i]) <= bound && math.Abs(float64(v)-x[i]) <= bound+math.Abs(x[i]-oracle[i]), c, v, bound)
	}
	part3Check(t, math.Abs(float64(s.Steps)-c.num("steps")) <= math.Max(3, math.Floor(c.num("steps")/5)), c, s)
}
