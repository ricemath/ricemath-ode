package ode

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// bdfRows reads the shared reference file in place; it returns t, index, value for one problem.
func mustFloat(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func bdfRefRows(t *testing.T, problem string) [][3]float64 {
	t.Helper()
	raw := repoFile(t, "tests/data/bdf_reference.tab")
	var out [][3]float64
	for _, l := range strings.Split(string(raw), "\n") {
		p := strings.Split(l, "\t")
		if len(p) < 6 || strings.HasPrefix(l, "#") || p[2] != problem {
			continue
		}
		a, b, c := mustFloat(t, p[3]), mustFloat(t, p[4]), mustFloat(t, p[5])
		out = append(out, [3]float64{a, b, c})
	}
	if len(out) == 0 {
		t.Fatalf("no rows for %s", problem)
	}
	return out
}

func bdfValue(t *testing.T, problem string, time float64, index int) float64 {
	t.Helper()
	for _, r := range bdfRefRows(t, problem) {
		if math.Abs(r[0]-time) < 1e-9 && int(r[1]) == index {
			return r[2]
		}
	}
	t.Fatalf("no row %s %g %d", problem, time, index)
	return 0
}

func bdfOpts(rtol, atol float64) *Options[float64] {
	return &Options[float64]{Rtol: rtol, Atol: atol, MaxStep: math.Inf(1), MaxSteps: 100000}
}

func bdfLin(_ float64, y, d []float64)  { d[0], d[1] = -y[0]+y[1], 0.5*y[0]-2*y[1] }
func bdfLinJ(_ float64, _, j []float64) { copy(j, []float64{-1, 1, 0.5, -2}) }
func bdfRob(_ float64, y, d []float64)  { radauRobertson(0, y, d) }
func bdfRobJ(_ float64, y, j []float64) { radauRobertsonJ(0, y, j) }
func bdfRun(f, j func(float64, []float64, []float64), t1 float64, y []float64, o *Options[float64]) (Stats, error) {
	n := len(y)
	return Bdf(f, j, 0, t1, y, o, make([]float64, BdfWorkLen(n)), make([]int, n))
}

// Given the Robertson reference rows, when Bdf runs, then short and long runs agree and the Jacobian is reused.
func TestBdfReplaysRobertson(t *testing.T) {
	y := []float64{1, 0, 0}
	if _, e := bdfRun(bdfRob, bdfRobJ, 0.4, y, bdfOpts(1e-8, 1e-12)); e != nil {
		t.Fatal(e)
	}
	for i, v := range y {
		r := bdfValue(t, "robertson", 0.4, i)
		if math.Abs(v-r) > 1e-5*math.Abs(r)+1e-10 {
			t.Fatalf("short %d: %g %g", i, v, r)
		}
	}
	y = []float64{1, 0, 0}
	s, e := bdfRun(bdfRob, bdfRobJ, 40, y, bdfOpts(1e-8, 1e-12))
	if e != nil || s.Jacobians >= s.Steps || math.Abs(y[0]+y[1]+y[2]-1) >= 1e-8 {
		t.Fatal(e, s, y)
	}
	for i, v := range y {
		r := bdfValue(t, "robertson_x", 40, i)
		if math.Abs(v-r) > 1e-4*math.Abs(r)+1e-9 {
			t.Fatalf("long %d: %g %g", i, v, r)
		}
	}
}

// Given the Van der Pol reference at t=500, when Bdf runs with mu=1000, then it agrees within 1e-3 relative.
func TestBdfReplaysVanDerPol(t *testing.T) {
	f := func(_ float64, y, d []float64) { d[0], d[1] = y[1], 1000*(1-y[0]*y[0])*y[1]-y[0] }
	j := func(_ float64, y, j []float64) {
		copy(j, []float64{0, 1, -2000*y[0]*y[1] - 1, 1000 * (1 - y[0]*y[0])})
	}
	y := []float64{2, 0}
	if _, e := bdfRun(f, j, 500, y, bdfOpts(1e-9, 1e-10)); e != nil {
		t.Fatal(e)
	}
	for i, v := range y {
		r := bdfValue(t, "vdp1000_x", 500, i)
		if math.Abs(v-r) > 1e-3*math.Max(math.Abs(r), 1e-2) {
			t.Fatalf("%d: %g %g", i, v, r)
		}
	}
}

func bdfFixedError(t *testing.T, order, perUnit uint32) float64 {
	h := 1 / float64(perUnit)
	var hist []float64
	for i := uint32(0); i <= order; i++ {
		g := float64(i*32/perUnit) / 32
		for p := range 2 {
			hist = append(hist, bdfValue(t, "linear", g, p))
		}
	}
	y := make([]float64, 2)
	if e := BdfFixed(int(order), perUnit-order, bdfLin, bdfLinJ, 0, h, hist, y, make([]float64, BdfWorkLen(2)), make([]int, 2)); e != nil {
		t.Fatal(e)
	}
	return math.Max(math.Abs(y[0]-bdfValue(t, "linear", 1, 0)), math.Abs(y[1]-bdfValue(t, "linear", 1, 1)))
}

// Given fixed steps of order 1 to 5, when the step is halved, then the measured order is within -0.45 and +0.7 of the order.
func TestBdfFixedMeasuredOrder(t *testing.T) {
	for order := uint32(1); order <= 5; order++ {
		e2, e3 := bdfFixedError(t, order, 16), bdfFixedError(t, order, 32)
		if p := math.Log2(e2 / e3); !(p > float64(order)-0.45 && p < float64(order)+0.7) {
			t.Fatalf("order %d: %g", order, p)
		}
	}
}

// Given the heat equation with a tridiagonal Jacobian, when BdfBand and Bdf run, then both match the closed form and each other.
const bdfHeatN = 20

func bdfHeat() (f, jb, jd func(float64, []float64, []float64), dx float64) {
	dx = 1.0 / (bdfHeatN + 1)
	c := 1 / (dx * dx)
	f = func(_ float64, y, d []float64) {
		for i := range bdfHeatN {
			var l, r float64
			if i > 0 {
				l = y[i-1]
			}
			if i+1 < bdfHeatN {
				r = y[i+1]
			}
			d[i] = c * (l - 2*y[i] + r)
		}
	}
	jb = func(_ float64, _, ab []float64) {
		for j := range bdfHeatN {
			ab[2+4*j] = -2 * c
			if j > 0 {
				ab[1+4*j] = c
			}
			if j+1 < bdfHeatN {
				ab[3+4*j] = c
			}
		}
	}
	jd = func(_ float64, _, m []float64) {
		clear(m)
		for i := range bdfHeatN {
			m[i*bdfHeatN+i] = -2 * c
			if i > 0 {
				m[i*bdfHeatN+i-1] = c
			}
			if i+1 < bdfHeatN {
				m[i*bdfHeatN+i+1] = c
			}
		}
	}
	return f, jb, jd, dx
}

func TestBdfBandMatchesDenseAndReference(t *testing.T) {
	const n = bdfHeatN
	f, jb, jd, dx := bdfHeat()
	y0 := make([]float64, n)
	for i := range y0 {
		y0[i] = math.Sin(math.Pi * float64(i+1) * dx)
	}
	o := bdfOpts(1e-8, 1e-10)
	yb := append([]float64(nil), y0...)
	sb, e := BdfBand(f, jb, 1, 1, 0, 0.1, yb, o, make([]float64, BdfBandWorkLen(n, 1, 1)), make([]int, n))
	if e != nil {
		t.Fatal(e)
	}
	yd := append([]float64(nil), y0...)
	sd, e := bdfRun(f, jd, 0.1, yd, o)
	if e != nil || sb.Steps != sd.Steps {
		t.Fatal(e, sb, sd)
	}
	for i := range n {
		r := bdfValue(t, "heat", 0.1, i)
		if math.Abs(yb[i]-r) >= 1e-6 || math.Abs(yb[i]-yd[i]) >= 1e-9 {
			t.Fatalf("%d: %g %g %g", i, yb[i], yd[i], r)
		}
	}
}

// Given a stiff linear problem, when BdfFd runs without a Jacobian, then it agrees with BdfObserve dense output and the analytic run.
func TestBdfFdAndObserve(t *testing.T) {
	ya, yf := []float64{1, 0}, []float64{1, 0}
	if _, e := bdfRun(bdfLin, bdfLinJ, 1, ya, bdfOpts(1e-9, 1e-12)); e != nil {
		t.Fatal(e)
	}
	if _, e := BdfFd(bdfLin, 0, 1, yf, bdfOpts(1e-9, 1e-12), make([]float64, BdfFdWorkLen(2)), make([]int, 2)); e != nil {
		t.Fatal(e)
	}
	for i := range ya {
		if math.Abs(ya[i]-yf[i]) > 1e-6 {
			t.Fatalf("%d: %g %g", i, ya[i], yf[i])
		}
	}
	last := make([]float64, 2)
	obs := func(_, _ float64, order int, d []float64) {
		if e := BdfInterp(0, order, d, last); e != nil {
			t.Fatal(e)
		}
	}
	y := []float64{1, 0}
	if _, e := BdfObserve(bdfLin, bdfLinJ, obs, 0, 1, y, bdfOpts(1e-9, 1e-12), make([]float64, BdfWorkLen(2)), make([]int, 2)); e != nil {
		t.Fatal(e)
	}
	for i := range y {
		if math.Abs(last[i]-y[i]) > 1e-12 {
			t.Fatalf("dense output at s=0 differs: %v %v", last, y)
		}
	}
}

// Given a callback that returns infinity, when Bdf runs, then NonFiniteValueError comes back; a small max_steps gives TooManyStepsError.
func TestBdfRuntimeErrors(t *testing.T) {
	bad := func(_ float64, _, d []float64) { d[0] = math.Inf(1) }
	y := []float64{1}
	if _, e := bdfRun(bad, func(_ float64, _, j []float64) { j[0] = 0 }, 1, y, bdfOpts(1e-6, 1e-9)); !errors.Is(e, ErrNonFiniteValue) {
		t.Fatal(e)
	}
	o := bdfOpts(1e-10, 1e-12)
	o.MaxSteps = 3
	y = []float64{1, 0, 0}
	if _, e := bdfRun(bdfRob, bdfRobJ, 40, y, o); !errors.Is(e, ErrTooManySteps) {
		t.Fatal(e)
	}
}

// Given invalid arguments, when Bdf, BdfBand, BdfFixed and BdfInterp run, then InvalidInputError names the argument; work lengths follow 2n^2+23n.
func TestBdfInvalidInputs(t *testing.T) {
	f := func(_ float64, y, d []float64) { d[0] = -y[0] }
	j := func(_ float64, _, j []float64) { j[0] = -1 }
	o := bdfOpts(1e-6, 1e-9)
	name := func(e error) string {
		var in *InvalidInputError
		if errors.As(e, &in) {
			return in.Name
		}
		return "other"
	}
	cases := []struct {
		want   string
		t0, t1 float64
		y      []float64
		w, p   int
	}{{"t0", math.NaN(), 1, []float64{1}, 25, 1}, {"t1", 0, math.Inf(1), []float64{1}, 25, 1}, {"y", 0, 1, nil, 25, 1}, {"work", 0, 1, []float64{1}, 24, 1}, {"pivots", 0, 1, []float64{1}, 25, 0}}
	for _, c := range cases {
		_, e := Bdf(f, j, c.t0, c.t1, c.y, o, make([]float64, c.w), make([]int, c.p))
		if name(e) != c.want {
			t.Fatalf("%s: %v", c.want, e)
		}
	}
	_, e := BdfBand(f, j, 1, 0, 0, 1, []float64{1}, o, make([]float64, 100), make([]int, 1))
	if name(e) != "kl" {
		t.Fatal(e)
	}
	if name(BdfFixed(0, 1, f, j, 0, 0.1, nil, []float64{1}, nil, nil)) != "order" || name(BdfInterp(0, 6, nil, []float64{1})) != "order" {
		t.Fatal("order")
	}
	if BdfWorkLen(2) != 54 || BdfFdWorkLen(2) != 60 || BdfBandWorkLen(3, 1, 1) != 2*12+69 || BdfWorkLen(-1) != 0 || BdfWorkLen(maxInt) != maxInt {
		t.Fatal("work length")
	}
}
