package ode

import (
	"errors"
	"math"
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

// Given generated fixtures, when both precisions run, then O/X/P bounds and input errors hold.
func TestSolveEventSolveFixedReplay(t *testing.T) {
	eventFixedReplay[float64](t)
	eventFixedReplay[float32](t)
}

func eventFixedReplay[T Float](t *testing.T) {
	for _, function := range []string{"solve_event", "solve_fixed"} {
		methods, rows, errors := []string{"bs23", "dopri5"}, 38, 0
		if function == "solve_fixed" {
			methods, rows, errors = []string{"bs23", "rk4"}, 30, 3
		}
		for _, method := range methods {
			r := replay(t, function, method, func(c replayCase) (replayOutcome[T], error) {
				if function == "solve_event" {
					return eventCase[T](c, false)
				}
				return fixedCase[T](t, c)
			})
			part3Check(t, r.Rows == rows && r.ErrorRows == errors, r)
			t.Logf("%s %s f32=%v: %+v", function, method, is32[T](), r)
		}
	}
	for _, name := range []string{"event_dir", "fixed_richardson"} {
		file := name + ".tsv"
		if is32[T]() {
			file = name + "_f32.tsv"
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
			out, e := replayOutcome[T]{}, error(nil)
			if name == "event_dir" {
				out, e = eventCase[T](c, true)
			} else {
				out, e = fixedCase[T](t, c)
			}
			if c["variant"] == "error" || c["kind"] == "error" {
				want := "direction"
				if name == "fixed_richardson" {
					want = c["o"]
				}
				part3Check(t, replayError("InvalidInput:"+want, e), c, e)
				continue
			}
			if e != nil {
				t.Fatal(c, e)
			}
			index := "index"
			if name == "fixed_richardson" {
				index = "i"
			}
			i, parse := strconv.Atoi(c[index])
			part3Check(t, parse == nil, c, parse)
			value, oracle := float64(out.Values[i]), c.num("o")
			bound := c.num("k") * c.num("scale") * float64(epsilon[T]())
			if name == "event_dir" {
				bound = c.num("k") * c.num("scale") * (c.num("atol") + c.num("rtol")*math.Abs(oracle))
			}
			part3Check(t, math.Abs(value-oracle) <= bound, c, value, bound)
			if name == "event_dir" {
				part3Check(t, math.Abs(c.num("x")-oracle) <= 100*bound, c, "route X")
			}
			if c["variant"] == "found" {
				part3Check(t, value == oracle, c, value)
			}
			if c["kind"] == "y" {
				part3Check(t, math.Abs(math.Abs(value-c.num("x"))-math.Abs(oracle-c.num("x"))) <= bound+1e-15, c, "route X")
			}
		}
		want := 316
		if name == "fixed_richardson" {
			want = 124
		}
		part3Check(t, len(table.Rows) == want, file, len(table.Rows))
		t.Logf("%s: %d rows", file, len(table.Rows))
	}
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

// Given invalid event inputs, when either entry point runs, then errors.As identifies the first argument before callbacks.
func TestEventOptionsSolveEventErrorsAs(t *testing.T) {
	tab := testTableau[float64]("bs23")
	for _, name := range []string{"direction", "t0", "t1", "y", "rtol", "atol", "first_step", "max_step", "max_steps", "work", "tableau"} {
		o := Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
		eo := NewEventOptions(&o)
		y, w, start, end, bad := []float64{1}, make([]float64, 7), 0.0, 1.0, tab
		map[string]func(){
			"direction": func() { eo.Direction = 2; start = math.NaN(); y = nil; w = nil },
			"t0":        func() { start = math.NaN(); end = math.NaN(); y = nil; w = nil },
			"t1":        func() { end = math.NaN(); y = nil; w = nil }, "y": func() { y = nil; o.Rtol = -1; w = nil },
			"rtol": func() { o.Rtol = -1; w = nil }, "atol": func() { o.Atol = math.NaN(); w = nil },
			"first_step": func() { o.FirstStep = -1; w = nil }, "max_step": func() { o.MaxStep = 0; w = nil },
			"max_steps": func() { o.MaxSteps = 0; w = nil }, "work": func() { w = nil; bad.ErrorOrder = 0 },
			"tableau": func() { bad.ErrorOrder = 0 },
		}[name]()
		calls := 0
		f := func(_ float64, _, _ []float64) { t.Fatal("unexpected f") }
		g := func(_ float64, _ []float64) float64 { calls++; return 1 }
		_, e := SolveEventDir(&bad, f, g, start, end, y, &eo, w)
		var input *InvalidInputError
		part3Check(t, errors.As(e, &input) && input.Name == name, name, e)
		want := 0
		if name == "tableau" {
			want = 1
		}
		part3Check(t, calls == want, name, calls)
		if name != "direction" {
			_, e = SolveEvent(&bad, f, g, start, end, y, &o, w)
			part3Check(t, errors.As(e, &input) && input.Name == name && calls == 2*want, name, e, calls)
		}
	}
}
