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
	file := "cases.tsv"
	if is32[T]() {
		file = "cases_f32.tsv"
	}
	table, e := fixture.Read("../tests/fixtures/" + file)
	if e != nil {
		t.Fatal(e)
	}
	for _, method := range []string{"bs23", "dopri5"} {
		tab := testTableau[T](method)
		r := replay(t, "solve_dense", method, func(c replayCase) (replayOutcome[T], error) {
			times := replayList[T](c)
			position := 0
			if c["error"] == "-" {
				times = nil
				for _, row := range table.Rows {
					same := true
					for _, key := range []string{"function", "method", "problem", "rtol", "atol"} {
						if row[table.Col(key)] != c[key] {
							same = false
						}
					}
					if same && row[table.Col("error")] == "-" {
						v, _, err := fixture.Float(row[table.Col("extra")])
						if err != nil {
							t.Fatal(err)
						}
						times = append(times, T(v))
					}
				}
				for j, v := range times {
					if v == T(c.num("extra")) {
						position = j
						break
					}
				}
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
			return replayOutcome[T]{Values: out[position*n : (position+1)*n]}, nil
		})
		want := 306
		if method == "bs23" {
			want = 309
		}
		part3Check(t, r.Rows == want, r)
		t.Logf("SolveDense %s f32=%v: %+v", method, is32[T](), r)
	}
}

func TestSolveDenseSamplesAndEndpoints(t *testing.T) { sampling[float64](t); sampling[float32](t) }
func sampling[T Float](t *testing.T) {
	for _, method := range []string{"bs23", "dopri5"} {
		for _, sign := range []T{1, -1} {
			tab := testTableau[T](method)
			y, end := []T{1, 2}, []T{1, 2}
			times := []T{0, 0, sign / 2, sign, sign}
			out := make([]T, 12)
			o := Options[T]{Rtol: 1e-5, Atol: 1e-7, MaxStep: T(math.Inf(1)), MaxSteps: 100000}
			w := make([]T, WorkLen(tab.Stages(), 2))
			s, e := SolveDense(&tab, optionDecay[T], 0, y, times, out, &o, w)
			direct, err := Solve(&tab, optionDecay[T], 0, sign, end, &o, w)
			part3Check(t, e == nil && err == nil && s == direct && y[0] == end[0] && y[1] == end[1], s, direct, e, err)
			for j, time := range times {
				for i, start := range []T{1, 2} {
					value := out[j*2+i]
					part3Check(t, abs(value-T(start*exp(-time))) < 1e-3, value)
					if time == 0 {
						part3Check(t, value == start, value)
					}
					if time == sign {
						part3Check(t, value == end[i], value, end[i])
					}
				}
			}
			part3Check(t, out[10] == 0 && out[11] == 0, out)
		}
	}
}

func TestSolveDenseOnlyStartTimesAndInputValidation(t *testing.T) {
	tab := testTableau[float64]("bs23")
	o := Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
	out, y := make([]float64, 4), []float64{math.Copysign(0, -1), 2}
	s, e := SolveDense(&tab, func(_ float64, _, _ []float64) { t.Fatal("unexpected RHS") }, 1, y, []float64{1, 1}, out, &o, nil)
	part3Check(t, e == nil && s == (Stats{}) && math.Signbit(out[0]) && math.Signbit(out[2]) && out[1] == 2 && out[3] == 2, s, e, out)
	for _, times := range [][]float64{nil, {0.5, 0.25}, {-0.5, -0.25}, {0.5, 0}, {math.NaN()}, {math.Inf(1)}} {
		_, err := SolveDense(&tab, optionDecay[float64], 0, []float64{1}, times, make([]float64, 2), &o, nil)
		part3Check(t, replayError("InvalidInput:t_out", err), times, err)
	}
	for _, c := range []struct {
		start    float64
		y, times []float64
		size     int
		name     string
	}{
		{math.NaN(), nil, nil, 0, "t0"},
		{0, nil, nil, 0, "y"},
		{0, []float64{math.NaN()}, nil, 0, "y"},
		{0, []float64{1}, []float64{1}, 0, "y_out"},
		{0, []float64{1}, []float64{1}, 1, "work"},
	} {
		_, err := SolveDense(&tab, optionDecay[float64], c.start, c.y, c.times, make([]float64, c.size), &o, nil)
		part3Check(t, replayError("InvalidInput:"+c.name, err), c.name, err)
	}
}

// Given generated integral runs, when integrated, then value, error and step bounds hold.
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

// Given cubic solutions, when integrated forward, backward or at zero duration, then integrals and counters agree.
func TestSolveIntegralCubicAndStats(t *testing.T) {
	tab := testTableau[float64]("bs23")
	o := Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
	for _, end := range []float64{0.5, 2, -1, 0} {
		y, z, integral := []float64{0}, []float64{0}, []float64{99, 17}
		var calls uint32
		f := func(time float64, _, dy []float64) { calls++; dy[0] = 3 * time * time }
		w := make([]float64, WorkLen(4, 1))
		s, e := SolveIntegral(&tab, f, 0, end, y, integral, &o, w)
		part3Check(t, e == nil && calls == s.Evaluations && integral[1] == 17, s, e, integral)
		direct, err := Solve(&tab, f, 0, end, z, &o, w)
		exact := end * end * end * end / 4
		part3Check(t, err == nil && s == direct && y[0] == z[0] && math.Abs(integral[0]-exact) < 1e-12, s, direct, integral)
	}
	integral := []float64{99}
	s, e := SolveIntegral(&tab, func(_ float64, _, _ []float64) { t.Fatal("zero duration RHS") }, 1, 1, []float64{1}, integral, &Options[float64]{}, nil)
	part3Check(t, e == nil && s == (Stats{}) && integral[0] == 0, s, e, integral)
}
