package ode

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// radauRows reads the shared reference file in place and returns the rows of one problem as t, index, value.
func radauRows(t *testing.T, problem string) [][3]float64 {
	t.Helper()
	raw, e := os.ReadFile("../tests/data/radau5.tsv")
	if e != nil {
		t.Fatal(e)
	}
	var out [][3]float64
	for _, l := range strings.Split(string(raw), "\n") {
		p := strings.Split(l, "\t")
		if len(p) < 6 || strings.HasPrefix(l, "#") || p[2] != problem {
			continue
		}
		a, _ := strconv.ParseFloat(p[3], 64)
		b, _ := strconv.ParseFloat(p[4], 64)
		c, _ := strconv.ParseFloat(p[5], 64)
		out = append(out, [3]float64{a, b, c})
	}
	if len(out) == 0 {
		t.Fatalf("no rows for %s", problem)
	}
	return out
}

func radauClose(t *testing.T, got, want, rel, abs float64) {
	t.Helper()
	if math.Abs(got-want) > rel*math.Abs(want)+abs {
		t.Fatalf("%g vs %g", got, want)
	}
}

func radauOpts(rtol, atol float64) *Options[float64] {
	return &Options[float64]{Rtol: rtol, Atol: atol, MaxStep: math.Inf(1), MaxSteps: 100000}
}

func radauStiff(_ float64, y, d []float64)  { d[0], d[1] = -1000*y[0]+y[1], y[0]-2*y[1] }
func radauStiffJ(_ float64, _, j []float64) { copy(j, []float64{-1000, 1, 1, -2}) }
func radauRobertson(_ float64, y, d []float64) {
	r1, r2, r3 := 0.04*y[0], 1e4*y[1]*y[2], 3e7*y[1]*y[1]
	d[0], d[1], d[2] = -r1+r2, r1-r2-r3, r3
}

func radauRobertsonJ(_ float64, y, j []float64) {
	copy(j, []float64{-0.04, 1e4 * y[2], 1e4 * y[1], 0.04, -1e4*y[2] - 6e7*y[1], -1e4 * y[1], 0, 6e7 * y[1], 0})
}

// Given the reference nodes and matrix, when Radau5Tableau runs, then they agree within 1e-14.
func TestRadau5TableauMatchesReference(t *testing.T) {
	c, a := Radau5Tableau[float64]()
	for _, r := range radauRows(t, "node") {
		radauClose(t, c[int(r[0]+0.5)], r[2], 1e-15, 0)
	}
	for _, r := range radauRows(t, "matrix") {
		radauClose(t, a[int(r[0]+0.5)][int(r[1])], r[2], 1e-14, 1e-16)
	}
}

// Given the stiff linear reference rows, when Radau5 and Radau5Fd run, then they agree with the matrix exponential.
func TestRadau5ReplaysStiffLinear(t *testing.T) {
	for _, r := range radauRows(t, "stiff_linear") {
		y := []float64{1, 1}
		if _, e := Radau5(radauStiff, radauStiffJ, 0, r[0], y, radauOpts(1e-10, 1e-13), make([]float64, Radau5WorkLen(2)), make([]int, 6)); e != nil {
			t.Fatal(e)
		}
		radauClose(t, y[int(r[1])], r[2], 1e-7, 1e-9)
		y = []float64{1, 1}
		if _, e := Radau5Fd(radauStiff, 0, r[0], y, radauOpts(1e-10, 1e-13), make([]float64, Radau5FdWorkLen(2)), make([]int, 6)); e != nil {
			t.Fatal(e)
		}
		radauClose(t, y[int(r[1])], r[2], 1e-6, 1e-8)
	}
}

// Given the Robertson and Van der Pol reference rows, when Radau5 runs, then the Rust tolerances hold.
func TestRadau5ReplaysRobertsonAndVanDerPol(t *testing.T) {
	for _, r := range radauRows(t, "robertson") {
		y := []float64{1, 0, 0}
		if _, e := Radau5(radauRobertson, radauRobertsonJ, 0, r[0], y, radauOpts(1e-10, 1e-14), make([]float64, Radau5WorkLen(3)), make([]int, 9)); e != nil {
			t.Fatal(e)
		}
		radauClose(t, y[int(r[1])], r[2], 1e-6, 1e-12)
	}
	for _, r := range radauRows(t, "robertson_x") {
		y := []float64{1, 0, 0}
		s, e := Radau5(radauRobertson, radauRobertsonJ, 0, r[0], y, radauOpts(1e-9, 1e-13), make([]float64, Radau5WorkLen(3)), make([]int, 9))
		if e != nil || s.Steps >= 2000 || math.Abs(y[0]+y[1]+y[2]-1) >= 1e-8 {
			t.Fatal(e, s, y)
		}
		radauClose(t, y[int(r[1])], r[2], 1e-5, 1e-11)
	}
	vdp := func(_ float64, y, d []float64) { d[0], d[1] = y[1], 1000*(1-y[0]*y[0])*y[1]-y[0] }
	vj := func(_ float64, y, j []float64) {
		copy(j, []float64{0, 1, -2000*y[0]*y[1] - 1, 1000 * (1 - y[0]*y[0])})
	}
	for _, r := range radauRows(t, "vdp1000_x") {
		y := []float64{2, 0}
		s, e := Radau5(vdp, vj, 0, r[0], y, radauOpts(1e-9, 1e-11), make([]float64, Radau5WorkLen(2)), make([]int, 6))
		if e != nil || s.Jacobians > s.Steps {
			t.Fatal(e, s)
		}
		radauClose(t, y[int(r[1])], r[2], 1e-4, 1e-6)
	}
}

// Given an index 1 problem with a singular mass matrix, when Radau5Mass and Radau5MassFd run, then they match the closed form.
func TestRadau5MassIndexOne(t *testing.T) {
	f := func(_ float64, y, d []float64) { d[0], d[1] = -y[0]+y[1], y[0]+2*y[1] }
	j := func(_ float64, _, j []float64) { copy(j, []float64{-1, 1, 1, 2}) }
	mass := []float64{1, 0, 0, 0}
	for _, r := range radauRows(t, "index1") {
		y := []float64{1, -0.5}
		w := make([]float64, Radau5FdWorkLen(2))
		if _, e := Radau5Mass(f, j, mass, 0, r[0], y, radauOpts(1e-10, 1e-12), w, make([]int, 6)); e != nil {
			t.Fatal(e)
		}
		radauClose(t, y[int(r[1])], r[2], 1e-7, 1e-9)
		y = []float64{1, -0.5}
		if _, e := Radau5MassFd(f, mass, 0, r[0], y, radauOpts(1e-10, 1e-12), w, make([]int, 6)); e != nil {
			t.Fatal(e)
		}
		radauClose(t, y[int(r[1])], r[2], 1e-6, 1e-8)
	}
}

// Given fixed steps on a linear system, when the step is halved, then the measured order is between 4.7 and 5.6.
func TestRadau5MeasuredOrder(t *testing.T) {
	f := func(_ float64, y, d []float64) { d[0], d[1] = -y[0]+y[1], y[0]-3*y[1] }
	j := func(_ float64, _, j []float64) { copy(j, []float64{-1, 1, 1, -3}) }
	exact := radauRows(t, "order_linear")
	errs := make([]float64, 0, 3)
	for _, steps := range []uint32{4, 8, 16} {
		h := 1 / float64(steps)
		o := radauOpts(1e6, 1e6)
		o.FirstStep, o.MaxStep = h, h
		y := []float64{1, 0}
		s, e := Radau5(f, j, 0, 1, y, o, make([]float64, Radau5WorkLen(2)), make([]int, 6))
		if e != nil || s.Accepted != steps {
			t.Fatal(e, s)
		}
		worst := 0.0
		for _, r := range exact {
			worst = math.Max(worst, math.Abs(y[int(r[1])]-r[2]))
		}
		errs = append(errs, worst)
	}
	for i := 0; i < 2; i++ {
		if o := math.Log2(errs[i] / errs[i+1]); o < 4.7 || o > 5.6 {
			t.Fatalf("order %g from %v", o, errs)
		}
	}
}

// Given an observer, when each step is interpolated, then dense output stays within 1e-6 of exp(-t).
func TestRadau5DenseOutput(t *testing.T) {
	worst := 0.0
	obs := func(t0, t1 float64, y0, z []float64) {
		for k := 0; k <= 4; k++ {
			theta := float64(k) / 4
			out := []float64{0}
			if e := Radau5Interp(theta, y0, z, out); e != nil {
				t.Fatal(e)
			}
			worst = math.Max(worst, math.Abs(out[0]-math.Exp(-(t0+theta*(t1-t0)))))
		}
	}
	y := []float64{1}
	_, e := Radau5Observe(func(_ float64, y, d []float64) { d[0] = -y[0] }, func(_ float64, _, j []float64) { j[0] = -1 }, obs, 0, 2, y, radauOpts(1e-8, 1e-10), make([]float64, 22), make([]int, 3))
	if e != nil || worst >= 1e-6 {
		t.Fatal(e, worst)
	}
}

// Given a zero Jacobian on a stiff problem, when Newton fails, then the step is halved and a small max_steps gives TooManyStepsError.
func TestRadau5NewtonFailureIsAnOutcome(t *testing.T) {
	f := func(_ float64, y, d []float64) { d[0] = -1000 * y[0] }
	zero := func(_ float64, _, j []float64) { j[0] = 0 }
	o := radauOpts(1e-6, 1e-9)
	o.FirstStep = 1
	y := []float64{1}
	s, e := Radau5(f, zero, 0, 1, y, o, make([]float64, 22), make([]int, 3))
	if e != nil || s.Rejected == 0 || math.Abs(y[0]) >= 1e-3 {
		t.Fatal(e, s, y)
	}
	o.MaxSteps = 2
	y[0] = 1
	if _, e = Radau5(f, zero, 0, 1, y, o, make([]float64, 22), make([]int, 3)); !errors.Is(e, ErrTooManySteps) {
		t.Fatal(e)
	}
}

// Given invalid arguments, when Radau5 runs, then InvalidInputError names the first bad argument; work lengths follow 6n^2+16n.
func TestRadau5InvalidInputs(t *testing.T) {
	f := func(_ float64, y, d []float64) { d[0] = -y[0] }
	j := func(_ float64, _, j []float64) { j[0] = -1 }
	o := radauOpts(1e-6, 1e-9)
	for _, c := range []struct {
		name   string
		t0, t1 float64
		y      []float64
		w, p   int
	}{{"t0", math.NaN(), 1, []float64{1}, 22, 3}, {"t1", 0, math.Inf(1), []float64{1}, 22, 3}, {"y", 0, 1, nil, 22, 3}, {"work", 0, 1, []float64{1}, 21, 3}, {"pivots", 0, 1, []float64{1}, 22, 2}} {
		_, e := Radau5(f, j, c.t0, c.t1, c.y, o, make([]float64, c.w), make([]int, c.p))
		var in *InvalidInputError
		if !errors.As(e, &in) || in.Name != c.name {
			t.Fatalf("%s: %v", c.name, e)
		}
	}
	if Radau5WorkLen(2) != 56 || Radau5FdWorkLen(2) != 62 || Radau5WorkLen(-1) != 0 || Radau5WorkLen(maxInt) != maxInt {
		t.Fatal("work length")
	}
}
