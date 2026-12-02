package ode

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

type replayReport struct {
	Rows, ErrorRows, XRows, StepRows int
	Worst                            float64
}
type replayOutcome[T Float] struct {
	Values []T
	Steps  *uint32
}
type replayFailures []string

func (d *replayFailures) check(ok bool, at string) {
	if !ok {
		*d = append(*d, at)
	}
}

type replayCase map[string]string

func (c replayCase) num(key string) float64 {
	token := c[key]
	if token == "-" {
		token = "NaN"
	}
	v, e := strconv.ParseFloat(token, 64)
	if e != nil {
		panic(e)
	}
	return v
}

func replayOptionsFor[T Float](c replayCase) Options[T] {
	o := Options[T]{Rtol: T(c.num("rtol")), Atol: T(c.num("atol")), MaxStep: T(math.Inf(1)), MaxSteps: 100000}
	if c["function"] == "solve" {
		if n, e := strconv.ParseUint(c["extra"], 10, 32); e == nil {
			o.MaxSteps = uint32(n)
		}
	}
	return o
}

func replayList[T Float](c replayCase) []T {
	v, e := fixture.Floats(c["extra"], ",")
	if e != nil {
		return nil
	}
	out := make([]T, len(v))
	for i := range v {
		out[i] = T(v[i])
	}
	return out
}

func replayError(want string, e error) bool {
	var input *InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(e, &input) && input.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return errors.Is(e, map[string]error{"TooManySteps": ErrTooManySteps, "SingularMatrix": ErrSingularMatrix, "StepSizeTooSmall": ErrStepSizeTooSmall, "NonFiniteValue": ErrNonFiniteValue}[want]) && e != nil
}

// replay applies the Rust route O, X and P bounds without rounding oracle values.
// Failures are collected into one diagnostic beginning with "failed rows"; absent functions fail.
func replay[T Float](t interface {
	Helper()
	Errorf(string, ...any)
}, function, method string, f func(replayCase) (replayOutcome[T], error),
) replayReport {
	t.Helper()
	file := "cases.tsv"
	if is32[T]() {
		file = "cases_f32.tsv"
	}
	table, e := fixture.Read("../tests/fixtures/" + file)
	if e != nil {
		t.Errorf("failed rows: %v", e)
		return replayReport{}
	}
	report := replayReport{}
	failures := replayFailures{}
	for _, row := range table.Rows {
		c := replayCase{}
		for i, key := range table.Columns {
			c[key] = row[i]
		}
		if c["function"] != function || c["method"] != method {
			continue
		}
		report.Rows++
		floor := 1.
		if c["unit"] == "eps" {
			floor = 16
		}
		valid := c.num("k") >= floor && c.num("scale") >= 0 && isFinite(c.num("o"))
		if c["error"] != "-" {
			valid = math.IsNaN(c.num("o")) && math.IsNaN(c.num("k")) && c["x"] == "-"
		}
		failures.check(valid, fmt.Sprint("invalid fixture row: ", row))
		at := fmt.Sprintf("%s %s %s %s %s t0=%s t1=%s rtol=%s atol=%s extra=%s index=%s", file, function, method, c["problem"], c["variant"], c["t0"], c["t1"], c["rtol"], c["atol"], c["extra"], c["index"])
		out, err := f(c)
		if c["error"] != "-" {
			report.ErrorRows++
			failures.check(replayError(c["error"], err), fmt.Sprintf("%s: expected %s got %v", at, c["error"], err))
			continue
		}
		index, parse := strconv.Atoi(c["index"])
		if err != nil || parse != nil || index < 0 || index >= len(out.Values) {
			failures = append(failures, fmt.Sprintf("%s: missing value or error %v", at, err))
			continue
		}
		y, o, u := float64(out.Values[index]), c.num("o"), 1.0
		if c["unit"] == "eps" {
			u = float64(epsilon[T]())
		}
		scale, k := c.num("scale"), c.num("k")
		bound := k * u * scale
		if u*scale > 0 {
			report.Worst = math.Max(report.Worst, math.Abs(y-o)/(u*scale))
		}
		failures.check(!math.IsNaN(y) && math.Abs(y-o) <= bound, fmt.Sprintf("%s: route O got %g oracle %g bound %g", at, y, o, bound))
		if c["x"] != "-" {
			report.XRows++
			x := c.num("x")
			failures.check(math.Abs(y-x) <= bound+math.Abs(x-o), at+": route X")
		}
		if c["steps"] != "-" && out.Steps != nil {
			report.StepRows++
			want := c.num("steps")
			failures.check(math.Abs(float64(*out.Steps)-want) <= math.Max(3, math.Floor(want/5)), at+": route P")
		}
	}
	failures.check(report.Rows > 0, "no rows of "+function+" "+method)
	if len(failures) > 0 {
		t.Errorf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return report
}

func replayNorm[T Float](t *testing.T, f func([]T, []T, []T, T, T) T) replayReport {
	return replay(t, "error_norm", "-", func(c replayCase) (replayOutcome[T], error) {
		v := replayList[T](c)
		o := replayOptionsFor[T](c)
		if len(v) != 6 {
			return replayOutcome[T]{}, &InvalidInputError{Name: "extra", Reason: "an error_norm row holds 6 numbers"}
		}
		return replayOutcome[T]{Values: []T{f(v[:2], v[2:4], v[4:], o.Atol, o.Rtol)}}, nil
	})
}

func replayStart[T Float](t *testing.T, f func(func(T, []T, []T), T, T, []T, []T, uint32, *Options[T], []T) (T, error)) replayReport {
	return replay(t, "initial_step", "-", func(c replayCase) (replayOutcome[T], error) {
		y := optionProblem[T](c["problem"])
		f0 := make([]T, len(y))
		rhs := func(time T, y, dy []T) { optionRHS(c["problem"], time, y, dy) }
		rhs(T(c.num("t0")), y, f0)
		n := 2 * len(y)
		q, e := strconv.ParseUint(c["variant"], 10, 32)
		if c["variant"] == "short_work" {
			n--
			q = 2
		} else if e != nil {
			return replayOutcome[T]{}, e
		}
		o := replayOptionsFor[T](c)
		h, err := f(rhs, T(c.num("t0")), T(c.num("t1")), y, f0, uint32(q), &o, make([]T, n))
		return replayOutcome[T]{Values: []T{h}}, err
	})
}

func replayHermite[T Float](t *testing.T, f func(*Accepted[T], T, []T)) replayReport {
	return replay(t, "hermite", "-", func(c replayCase) (replayOutcome[T], error) {
		v := replayList[T](c)
		if len(v) != 5 {
			return replayOutcome[T]{}, &InvalidInputError{Name: "extra", Reason: "a hermite row holds 5 numbers"}
		}
		s := Accepted[T]{T(c.num("t0")), T(c.num("t1")), v[:1], v[1:2], v[2:3], v[3:4]}
		out := make([]T, 1)
		f(&s, v[4], out)
		return replayOutcome[T]{Values: out}, nil
	})
}
