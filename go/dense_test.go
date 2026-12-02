package ode

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

// Given generated dense groups, when sampled, then every component meets routes O and X.
func TestSolveDenseReplay(t *testing.T) { denseReplay[float64](t); denseReplay[float32](t) }

func denseReplay[T Float](t *testing.T) {
	for _, method := range []string{"bs23", "dopri5"} {
		tab := testTableau[T](method)
		r := replay(t, "solve_dense", method, func(c replayCase) (replayOutcome[T], error) {
			times := replayList[T](c)
			if c["error"] == "-" {
				times = []T{T(c.num("extra")), T(c.num("t1"))}
			}
			y := optionProblem[T](c["problem"])
			n := len(y)
			size := n * len(times)
			if c["variant"] == "short_y_out" {
				size--
			}
			out := make([]T, size)
			o := replayOptionsFor[T](c)
			s, err := SolveDense(&tab, func(time T, y, dy []T) { optionRHS(c["problem"], time, y, dy) }, T(c.num("t0")), y, times, out, &o, make([]T, WorkLen(tab.Stages(), n)))
			part3Check(t, s.Steps == s.Accepted+s.Rejected, s)
			if err != nil {
				return replayOutcome[T]{}, err
			}
			return replayOutcome[T]{Values: out[:n]}, nil
		})
		want := 306
		if method == "bs23" {
			want = 309
		}
		part3Check(t, r.Rows == want, r)
		t.Logf("SolveDense %s f32=%v: %+v", method, is32[T](), r)
	}
}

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
		columns := make([][]string, len(row))
		for j, v := range row {
			columns[j] = strings.Split(v, ";")
		}
		for run := range columns[3] {
			c := replayCase{}
			for j, key := range table.Columns {
				index := run
				if j < 3 {
					index = 0
				}
				c[key] = columns[j][index]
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
	switch variant {
	case "t0":
		start = T(math.NaN())
	case "t1":
		end = T(math.Inf(1))
	case "empty":
		y = nil
	case "nonfinite":
		y[0] = T(math.NaN())
	case "integral":
		z = nil
	case "rtol":
		o.Rtol = -1
	case "work":
		w = nil
	case "steps":
		o.MaxSteps = 1
	}
	s, e := SolveIntegral(&tab, func(time T, y, dy []T) {
		if c["problem"] == "cubic" {
			dy[0] = T(3*time) * time
		} else {
			optionRHS(c["problem"], time, y, dy)
		}
	}, start, end, y, z, &o, w)
	if variant != "-" {
		name := map[string]string{"empty": "y", "nonfinite": "y"}[variant]
		if name == "" {
			name = variant
		}
		want := "InvalidInput:" + name
		if variant == "steps" {
			want = "TooManySteps"
		}
		part3Check(t, replayError(want, e), c, e)
		return
	}
	part3Check(t, e == nil, c, e)
	checkIntegralValues(t, c, z, &o, s)
}

func checkIntegralValues[T Float](t *testing.T, c replayCase, z []T, o *Options[T], s Stats) {
	values := func(key string) []float64 {
		v, err := fixture.Floats(c[key], ",")
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
	oracle, k, x := values("o"), values("k"), values("x")
	for i, v := range z {
		bound := k[i] * (float64(o.Atol) + float64(o.Rtol)*math.Abs(oracle[i]))
		part3Check(t, math.Abs(float64(v)-oracle[i]) <= bound && math.Abs(float64(v)-x[i]) <= bound+math.Abs(x[i]-oracle[i]), c, v, bound)
	}
	part3Check(t, math.Abs(float64(s.Steps)-c.num("steps")) <= math.Max(3, math.Floor(c.num("steps")/5)), c, s)
}
