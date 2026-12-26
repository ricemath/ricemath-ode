package ode

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// daeRef reads the shared reference file in place: problem, t text, index.
func daeRef(t *testing.T, problem, tt string, index string) float64 {
	t.Helper()
	for _, l := range strings.Split(string(repoFile(t, "tests/data/dae_reference.tab")), "\n") {
		p := strings.Split(l, "\t")
		if len(p) < 6 || strings.HasPrefix(l, "#") || p[2] != problem || p[3] != tt || p[4] != index {
			continue
		}
		return mustFloat(t, p[5])
	}
	t.Fatalf("no row %s %s %s", problem, tt, index)
	return 0
}

func daeOpts(rtol, atol float64) *Options[float64] {
	return bdfOpts(rtol, atol)
}

func daeRobRes(_ float64, y, yp, f []float64) {
	f[0] = yp[0] + 0.04*y[0] - 1e4*y[1]*y[2]
	f[1] = yp[1] - 0.04*y[0] + 1e4*y[1]*y[2] + 3e7*y[1]*y[1]
	f[2] = y[0] + y[1] + y[2] - 1
}

func daeRobJac(_ float64, y, _ []float64, c float64, j []float64) {
	copy(j, []float64{0.04 + c, -1e4 * y[2], -1e4 * y[1], -0.04, 1e4*y[2] + 6e7*y[1] + c, 1e4 * y[1], 1, 1, 1})
}

func daeRel(a, b float64) float64 { return math.Abs(a-b) / math.Abs(b) }

func TestDaeRobertsonAgreesWithTheReference(t *testing.T) {
	for _, tt := range []string{"0.4", "40", "40000"} {
		y, yp := []float64{1, 0, 0}, []float64{-0.04, 0.04, 0}
		if _, e := Dae(daeRobRes, daeRobJac, 0, mustFloat(t, tt), y, yp, daeOpts(1e-8, 1e-12), make([]float64, DaeWorkLen(3)), make([]int, 3)); e != nil {
			t.Fatal(e)
		}
		for k, v := range y {
			if r := daeRef(t, "robertson", tt, string(rune('0'+k))); daeRel(v, r) > 1e-5 {
				t.Errorf("t=%s k=%d: %g against %g", tt, k, v, r)
			}
		}
	}
}

func TestDaeFdObserverAndDifferential(t *testing.T) {
	o := daeOpts(1e-8, 1e-12)
	ref := daeRef(t, "robertson", "40", "0")
	y, yp := []float64{1, 0, 0}, []float64{-0.04, 0.04, 0}
	if _, e := DaeFd(daeRobRes, 0, 40, y, yp, o, make([]float64, DaeFdWorkLen(3)), make([]int, 3)); e != nil {
		t.Fatal(e)
	}
	if daeRel(y[0], ref) > 1e-5 {
		t.Errorf("fd %g against %g", y[0], ref)
	}
	steps := 0
	y, yp = []float64{1, 0, 0}, []float64{-0.04, 0.04, 0}
	obs := func(_, _ float64, _ int, _ []float64) { steps++ }
	if _, e := DaeObserve(daeRobRes, daeRobJac, obs, 0, 40, y, yp, o, make([]float64, DaeWorkLen(3)), make([]int, 3)); e != nil {
		t.Fatal(e)
	}
	if steps <= 10 || daeRel(y[0], ref) > 1e-5 {
		t.Errorf("observer steps %d y %g", steps, y[0])
	}
	y, yp = []float64{1, 0, 0}, []float64{-0.04, 0.04, 0}
	if _, e := DaeDifferential(daeRobRes, daeRobJac, []bool{true, true, false}, 0, 40, y, yp, o, make([]float64, DaeWorkLen(3)), make([]int, 3)); e != nil {
		t.Fatal(e)
	}
	if daeRel(y[0], ref) > 1e-4 {
		t.Errorf("differential %g against %g", y[0], ref)
	}
	_, e := DaeDifferential(daeRobRes, daeRobJac, []bool{true}, 0, 40, y, yp, o, make([]float64, DaeWorkLen(3)), make([]int, 3))
	var ie *InvalidInputError
	if !errors.As(e, &ie) || ie.Name != "differential" {
		t.Errorf("want differential error, got %v", e)
	}
}

func TestDaeKnownSolutionAndProduct(t *testing.T) {
	res := func(t float64, y, yp, f []float64) {
		f[0] = yp[0] + y[0]*y[1] - math.Exp(-t)*(math.Sin(t)-1)
		f[1] = y[0] + y[1] - math.Exp(-t) - math.Sin(t)
	}
	jac := func(_ float64, y, _ []float64, c float64, j []float64) { copy(j, []float64{y[1] + c, y[0], 1, 1}) }
	for _, tt := range []string{"0.5", "1", "2"} {
		y, yp := []float64{1, 0}, []float64{-1, 1}
		if _, e := Dae(res, jac, 0, mustFloat(t, tt), y, yp, daeOpts(1e-9, 1e-12), make([]float64, DaeWorkLen(2)), make([]int, 2)); e != nil {
			t.Fatal(e)
		}
		for k := range 2 {
			if math.Abs(y[k]-daeRef(t, "known", tt, string(rune('0'+k)))) > 1e-6 {
				t.Errorf("known t=%s k=%d: %g", tt, k, y[k])
			}
		}
	}
	for _, tt := range []string{"1", "3"} {
		y, yp := []float64{1}, []float64{0}
		f := func(t float64, y, yp, f []float64) { f[0] = y[0]*yp[0] - t }
		if _, e := DaeFd(f, 0, mustFloat(t, tt), y, yp, daeOpts(1e-9, 1e-12), make([]float64, DaeFdWorkLen(1)), make([]int, 1)); e != nil {
			t.Fatal(e)
		}
		if daeRel(y[0], daeRef(t, "product", tt, "0")) > 1e-6 {
			t.Errorf("product t=%s: %g", tt, y[0])
		}
	}
}

func TestDaeStartIsRepaired(t *testing.T) {
	o := *bdfOpts(1e-6, 1e-9)
	y, yp := []float64{1, 0, 0.5}, []float64{0, 0, 0}
	diff := []bool{true, true, false}
	if _, e := DaeConsistentStart(daeRobRes, daeRobJac, 0, y, yp, diff, &o, make([]float64, DaeConsistentStartWorkLen(3)), make([]int, 3)); e != nil {
		t.Fatal(e)
	}
	if math.Abs(y[2]-daeRef(t, "start", "0", "2")) > 1e-9 || math.Abs(yp[0]-daeRef(t, "start", "0", "0")) > 1e-9 || math.Abs(yp[1]-daeRef(t, "start", "0", "1")) > 1e-9 {
		t.Errorf("repaired start %v %v", y, yp)
	}
	y, yp = []float64{1, 0, 0.5}, []float64{0, 0, 0}
	_, e := Dae(daeRobRes, daeRobJac, 0, 1, y, yp, &o, make([]float64, DaeWorkLen(3)), make([]int, 3))
	var ie *InvalidInputError
	if !errors.As(e, &ie) || !strings.Contains(ie.Reason, "DaeConsistentStart") {
		t.Errorf("want start error, got %v", e)
	}
	y, yp = []float64{1, 0, 0.5}, []float64{0, 0, 0}
	if _, e := DaeConsistentStartFd(daeRobRes, 0, y, yp, diff, &o, make([]float64, DaeConsistentStartFdWorkLen(3)), make([]int, 3)); e != nil {
		t.Fatal(e)
	}
	if math.Abs(y[2]-daeRef(t, "start", "0", "2")) > 1e-6 {
		t.Errorf("fd start %v", y)
	}
}

func TestDaeIndexTwoStartAndIndexThreePendulum(t *testing.T) {
	o := *bdfOpts(1e-6, 1e-9)
	f := func(_ float64, y, yp, f []float64) { f[0] = yp[0] - y[1]; f[1] = y[0] - 3 }
	j := func(_ float64, _, _ []float64, c float64, j []float64) { copy(j, []float64{c, -1, 1, 0}) }
	_, e := DaeConsistentStart(f, j, 0, []float64{1, 2}, []float64{0, 0}, []bool{true, false}, &o, make([]float64, DaeConsistentStartWorkLen(2)), make([]int, 2))
	var ie *InvalidInputError
	if !errors.As(e, &ie) || !strings.Contains(ie.Reason, "index above 1") {
		t.Errorf("want index error, got %v", e)
	}
	pend := func(_ float64, y, yp, f []float64) {
		f[0], f[1] = yp[0]-y[2], yp[1]-y[3]
		f[2], f[3] = yp[2]+y[4]*y[0], yp[3]+y[4]*y[1]+1
		f[4] = y[0]*y[0] + y[1]*y[1] - 1
	}
	_, e = DaeFd(pend, 0, 1, []float64{1, 0, 0, 0, 0}, []float64{0, 0, 0, -1, 0}, daeOpts(1e-6, 1e-8), make([]float64, DaeFdWorkLen(5)), make([]int, 5))
	if e == nil {
		t.Error("an index-3 problem must give an error")
	}
}

func TestDaeBandMatchesFd(t *testing.T) {
	res := func(_ float64, y, yp, f []float64) { f[0] = yp[0] + y[0]; f[1] = yp[1] + 2*y[1] - y[0] }
	o := daeOpts(1e-8, 1e-10)
	y, yp := []float64{1, 1}, []float64{-1, -1}
	jac := func(_ float64, _, _ []float64, c float64, ab []float64) {
		clear(ab)
		ab[1], ab[2], ab[4] = 1+c, -1, 2+c
	}
	if _, e := DaeBand(res, jac, 1, 0, 0, 1, y, yp, o, make([]float64, DaeBandWorkLen(2, 1, 0)), make([]int, 2)); e != nil {
		t.Fatal(e)
	}
	z, zp := []float64{1, 1}, []float64{-1, -1}
	if _, e := DaeFd(res, 0, 1, z, zp, o, make([]float64, DaeFdWorkLen(2)), make([]int, 2)); e != nil {
		t.Fatal(e)
	}
	if math.Abs(y[0]-z[0]) > 1e-6 || math.Abs(y[1]-z[1]) > 1e-6 {
		t.Errorf("band %v dense %v", y, z)
	}
}

func TestDaeInvalidInputsAndLengths(t *testing.T) {
	o := *bdfOpts(1e-6, 1e-9)
	f := func(_ float64, y, yp, f []float64) { f[0] = yp[0] + y[0] }
	j := func(_ float64, _, _ []float64, c float64, j []float64) { j[0] = 1 + c }
	run := func(t0, t1 float64, y, yp []float64, wl, pl int) string {
		_, e := Dae(f, j, t0, t1, y, yp, &o, make([]float64, wl), make([]int, pl))
		var ie *InvalidInputError
		if errors.As(e, &ie) {
			return ie.Name
		}
		if e != nil {
			return "other"
		}
		return "ok"
	}
	wl := DaeWorkLen(1)
	for _, c := range []struct {
		want string
		got  string
	}{
		{"t0", run(math.NaN(), 1, []float64{1}, []float64{-1}, wl, 1)},
		{"t1", run(0, math.Inf(1), []float64{1}, []float64{-1}, wl, 1)},
		{"y", run(0, 1, nil, nil, wl, 1)},
		{"yp", run(0, 1, []float64{1}, []float64{-1, 0}, wl, 1)},
		{"work", run(0, 1, []float64{1}, []float64{-1}, wl-1, 1)},
		{"pivots", run(0, 1, []float64{1}, []float64{-1}, wl, 0)},
		{"ok", run(2, 2, []float64{1}, []float64{-1}, wl, 1)},
	} {
		if c.got != c.want {
			t.Errorf("want %s got %s", c.want, c.got)
		}
	}
	nan := func(_ float64, _, _, f []float64) { f[0] = math.NaN() }
	_, e := Dae(nan, func(_ float64, _, _ []float64, _ float64, _ []float64) {}, 0, 1, []float64{1}, []float64{0}, &o, make([]float64, wl), make([]int, 1))
	var nf *NonFiniteValueError[float64]
	if !errors.As(e, &nf) {
		t.Errorf("want non-finite error, got %v", e)
	}
	_, e = DaeBand(f, j, 1, 0, 0, 1, []float64{1}, []float64{0}, &o, make([]float64, 100), make([]int, 1))
	var ie *InvalidInputError
	if !errors.As(e, &ie) || ie.Name != "kl" {
		t.Errorf("want kl error, got %v", e)
	}
	if DaeWorkLen(3) != 81 || DaeFdWorkLen(3) != 93 || DaeBandWorkLen(4, 1, 1) != 16+96 || DaeConsistentStartWorkLen(3) != 36 || DaeWorkLen(maxInt) != maxInt {
		t.Error("work lengths")
	}
}

func ExampleDae() {
	// y1' = -y1 and 0 = y2 - 2*y1, so y1(1) = exp(-1) and y2(1) = 2*exp(-1).
	y, yp := []float64{1, 2}, []float64{-1, -2}
	o := ode.Options[float64]{Rtol: 1e-9, Atol: 1e-12, MaxStep: math.Inf(1), MaxSteps: 100000}
	res := func(_ float64, y, yp, f []float64) { f[0], f[1] = yp[0]+y[0], y[1]-2*y[0] }
	jac := func(_ float64, _, _ []float64, c float64, j []float64) { copy(j, []float64{1 + c, 0, -2, 1}) }
	_, err := ode.Dae(res, jac, 0, 1, y, yp, &o, make([]float64, ode.DaeWorkLen(2)), make([]int, 2))
	fmt.Printf("y(1) = %.6f %.6f, error: %v\n", y[0], y[1], err)
	// Output: y(1) = 0.367879 0.735759, error: <nil>
}
