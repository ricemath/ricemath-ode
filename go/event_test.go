package ode

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"testing"

	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

func eventValue[T Float](problem string, _ T, y []T) T {
	switch problem {
	case "decay", "logistic":
		return y[0] - T(0.5)
	case "kepler":
		return y[1]
	default:
		return y[0]
	}
}

func eventCase[T Float](c replayCase, directed bool) (replayOutcome[T], error) {
	tab, y, o := testTableau[T](c["method"]), optionProblem[T](c["problem"]), replayOptionsFor[T](c)
	work := make([]T, WorkLen(tab.Stages(), len(y))+len(y))
	f := func(time T, y, dy []T) { optionRHS(c["problem"], time, y, dy) }
	g := func(time T, y []T) T {
		if !directed && c["problem"] == "kepler" {
			return y[0]
		}
		return eventValue(c["problem"], time, y)
	}
	var ev Event[T]
	var e error
	if directed {
		direction, parse := strconv.ParseInt(c["direction"], 10, 8)
		if parse != nil {
			return replayOutcome[T]{}, parse
		}
		eo := NewEventOptions(&o).WithDirection(int8(direction))
		ev, e = SolveEventDir(&tab, f, g, T(c.num("t0")), T(c.num("t1")), y, &eo, work)
	} else {
		ev, e = SolveEvent(&tab, f, g, T(c.num("t0")), T(c.num("t1")), y, &o, work)
	}
	switch c["variant"] {
	case "found":
		y = []T{0}
		if ev.Found {
			y[0] = 1
		}
	case "t":
		y = []T{ev.T}
	}
	return replayOutcome[T]{Values: y}, e
}

func TestSolveEventReplay(t *testing.T) { eventReplay[float64](t); eventReplay[float32](t) }
func eventReplay[T Float](t *testing.T) {
	for _, method := range []string{"bs23", "dopri5"} {
		r := replay(t, "solve_event", method, func(c replayCase) (replayOutcome[T], error) { return eventCase[T](c, false) })
		part3Check(t, r.Rows == 38 && r.ErrorRows == 0, r)
		t.Logf("SolveEvent %s f32=%v: %+v", method, is32[T](), r)
	}
	file := "event_dir.tsv"
	if is32[T]() {
		file = "event_dir_f32.tsv"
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
		out, e := eventCase[T](c, true)
		if c["variant"] == "error" {
			part3Check(t, replayError("InvalidInput:direction", e), c, e)
			continue
		}
		part3Check(t, e == nil, c, e)
		i, parse := strconv.Atoi(c["index"])
		part3Check(t, parse == nil, parse)
		value, oracle := float64(out.Values[i]), c.num("o")
		bound := c.num("k") * c.num("scale") * (c.num("atol") + c.num("rtol")*math.Abs(oracle))
		part3Check(t, math.Abs(value-oracle) <= bound, c, value, bound)
		part3Check(t, math.Abs(c.num("x")-oracle) <= 100*bound, c, "route X")
		if c["variant"] == "found" {
			part3Check(t, value == oracle, c, value)
		}
	}
	part3Check(t, len(table.Rows) == 316, len(table.Rows))
	t.Logf("SolveEventDir %s: %d rows", file, len(table.Rows))
}

func TestEventOptionsSolveEventDirCompatibility(t *testing.T) {
	for _, problem := range []string{"decay", "oscillator", "kepler"} {
		tab, o := testTableau[float64]("dopri5"), Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
		y := optionProblem[float64](problem)
		z := append([]float64(nil), y...)
		w := make([]float64, WorkLen(tab.Stages(), len(y))+len(y))
		f := func(time float64, y, dy []float64) { optionRHS(problem, time, y, dy) }
		g := func(time float64, y []float64) float64 { return eventValue(problem, time, y) }
		a, e := SolveEvent(&tab, f, g, 0, 7, y, &o, w)
		part3Check(t, e == nil, e)
		eo := NewEventOptions(&o)
		part3Check(t, eo.Solve == &o && eo.Direction == 0, eo)
		b, e := SolveEventDir(&tab, f, g, 0, 7, z, &eo, w)
		part3Check(t, e == nil && a == b && reflect.DeepEqual(y, z), a, b, e, y, z)
	}
}

func TestSolveEventDecayAndZeroStart(t *testing.T) {
	for _, method := range []string{"bs23", "dopri5"} {
		for _, c := range []struct {
			initial, end float64
			found        bool
		}{{1, 2, true}, {1, 0.5, false}, {0.5, 1, false}} {
			tab, o := testTableau[float64](method), Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
			o.Rtol = 1e-8
			o.Atol = 1e-10
			y := []float64{c.initial}
			w := make([]float64, WorkLen(tab.Stages(), 1)+1)
			ev, e := SolveEvent(&tab, func(_ float64, y, dy []float64) { dy[0] = -y[0] }, func(_ float64, y []float64) float64 { return y[0] - 0.5 }, 0, c.end, y, &o, w)
			part3Check(t, e == nil && ev.Found == c.found, ev, e)
			wantTime, wantY := c.end, c.initial*math.Exp(-c.end)
			if c.found {
				wantTime = math.Log(2)
				wantY = 0.5
			}
			part3Check(t, math.Abs(ev.T-wantTime) < 1e-6 && math.Abs(y[0]-wantY) < 1e-6, ev, y)
		}
	}
	tab, o := testTableau[float64]("bs23"), Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
	o.Rtol = 1e-8
	o.Atol = 1e-10
	o.MaxStep = 0.5
	y := []float64{0, 1}
	w := make([]float64, WorkLen(4, 2)+2)
	ev, e := SolveEvent(&tab, func(_ float64, y, dy []float64) { dy[0] = y[1]; dy[1] = -y[0] }, func(_ float64, y []float64) float64 { return y[0] }, 0, 4, y, &o, w)
	part3Check(t, e == nil && ev.Found && math.Abs(ev.T-math.Pi) < 1e-5 && math.Abs(y[0]) < 1e-4 && math.Abs(y[1]+1) < 1e-4, ev, e, y)
}

func TestSolveEventDirEndpoints(t *testing.T) {
	for _, c := range []struct {
		start, end, initial float64
		direction           int8
		found               bool
	}{{0, 1, -1, 1, true}, {0, 1, -1, -1, false}, {1, 0, 1, -1, true}, {1, 0, 1, 1, false}, {0, 1, 0, 1, false}, {1, 0, 0, -1, false}} {
		tab, o := testTableau[float64]("bs23"), Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
		o.FirstStep = 1
		eo := NewEventOptions(&o).WithDirection(c.direction)
		y := []float64{c.initial}
		ev, e := SolveEventDir(&tab, func(_ float64, _, dy []float64) { dy[0] = 1 }, func(_ float64, y []float64) float64 { return y[0] }, c.start, c.end, y, &eo, make([]float64, 7))
		part3Check(t, e == nil && ev.Found == c.found && ev.T == c.end && y[0] == c.initial+c.end-c.start, c, ev, e, y)
	}
}

func TestSolveEventInputOrder(t *testing.T) {
	tab := testTableau[float64]("bs23")
	for _, name := range []string{"direction", "t0", "t1", "y", "rtol", "work", "tableau"} {
		o := Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
		eo := NewEventOptions(&o)
		start, end := 0.0, 1.0
		y := []float64{1}
		w := make([]float64, 7)
		bad := tab
		start, end, y, w = eventInvalidInputs(name, &eo, &bad, start, end, y, w)
		calls := 0
		_, e := SolveEventDir(&bad, func(_ float64, _, _ []float64) { t.Fatal("unexpected f") }, func(_ float64, _ []float64) float64 { calls++; return 1 }, start, end, y, &eo, w)
		var input *InvalidInputError
		part3Check(t, errors.As(e, &input) && input.Name == name, name, e)
		want := 0
		if name == "tableau" {
			want = 1
		}
		part3Check(t, calls == want, name, calls)
	}
}

func eventInvalidInputs(name string, eo *EventOptions[float64], bad *Tableau[float64], start, end float64, y, w []float64) (float64, float64, []float64, []float64) {
	switch name {
	case "direction":
		eo.Direction = 2
		start = math.NaN()
		end = math.NaN()
		y = nil
		w = nil
	case "t0":
		start = math.NaN()
		end = math.NaN()
		y = nil
		w = nil
	case "t1":
		end = math.NaN()
		y = nil
		w = nil
	case "y":
		y = nil
		eo.Solve.Rtol = -1
		w = nil
	case "rtol":
		eo.Solve.Rtol = -1
		w = nil
	case "work":
		w = w[:6]
		bad.ErrorOrder = 0
	case "tableau":
		bad.ErrorOrder = 0
	}
	return start, end, y, w
}

// Given invalid event inputs, when SolveEvent runs, then errors.As identifies the Rust argument before callbacks.
func TestSolveEventErrorsAs(t *testing.T) {
	for _, c := range []struct {
		name   string
		change func(*Options[float64], []float64)
	}{
		{"y", func(_ *Options[float64], y []float64) { y[0] = math.NaN() }},
		{"rtol", func(o *Options[float64], _ []float64) { o.Rtol = -1 }},
		{"atol", func(o *Options[float64], _ []float64) { o.Atol = math.NaN() }},
		{"first_step", func(o *Options[float64], _ []float64) { o.FirstStep = -1 }},
		{"max_step", func(o *Options[float64], _ []float64) { o.MaxStep = 0 }},
		{"max_steps", func(o *Options[float64], _ []float64) { o.MaxSteps = 0 }},
		{"work", func(_ *Options[float64], _ []float64) {}},
	} {
		tab := testTableau[float64]("bs23")
		o := Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
		y, w := []float64{1}, make([]float64, 6)
		c.change(&o, y)
		_, e := SolveEvent(&tab, func(_ float64, _, _ []float64) { t.Fatal("unexpected f") }, func(_ float64, _ []float64) float64 { t.Fatal("unexpected g"); return 0 }, 0, 1, y, &o, w)
		var input *InvalidInputError
		part3Check(t, errors.As(e, &input) && input.Name == c.name, c.name, e)
	}
}
