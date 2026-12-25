package ode

import (
	"errors"
	"math"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/ode/internal/fixture"
)

func dopDecay(_ float64, y, dy []float64) { dy[0] = -y[0] }
func dopOsc(_ float64, y, dy []float64)   { dy[0], dy[1] = y[1], -y[0] }

func dopTight() *Options[float64] {
	return &Options[float64]{Rtol: 1e-13, Atol: 1e-15, MaxStep: math.Inf(1), MaxSteps: 100000}
}

func dopRows(t *testing.T) (rows []struct {
	problem string
	t       float64
	index   int
	value   float64
},
) {
	table, e := fixture.ReadFS(repoDir(t, "tests/data"), "dop853.tsv")
	if e != nil {
		t.Fatal(e)
	}
	for _, r := range table.Rows {
		tv, e := strconv.ParseFloat(r[3], 64)
		if e != nil {
			t.Fatal(e)
		}
		ix, e := strconv.Atoi(r[4])
		if e != nil {
			t.Fatal(e)
		}
		v, e := strconv.ParseFloat(r[5], 64)
		if e != nil {
			t.Fatal(e)
		}
		rows = append(rows, struct {
			problem string
			t       float64
			index   int
			value   float64
		}{r[2], tv, ix, v})
	}
	return rows
}

func TestDop853SolveReplay(t *testing.T) {
	rows := dopRows(t)
	if len(rows) != 18 {
		t.Fatalf("rows %d", len(rows))
	}
	for _, r := range rows {
		y, f := []float64{1, 0}, dopOsc
		if r.problem == "decay" {
			y, f = []float64{1}, dopDecay
		}
		if _, e := Dop853Solve(f, 0, r.t, y, dopTight(), make([]float64, Dop853WorkLen(len(y)))); e != nil {
			t.Fatal(e)
		}
		if math.Abs(y[r.index]-r.value) >= 1e-11 {
			t.Errorf("%s t=%v: %v vs %v", r.problem, r.t, y[r.index], r.value)
		}
	}
}

func TestDop853DenseReplay(t *testing.T) {
	tOut, want := []float64{0}, []float64{}
	for _, r := range dopRows(t) {
		if r.problem == "oscillator" && r.index == 0 {
			tOut, want = append(tOut, r.t), append(want, r.value)
		}
	}
	o := dopTight()
	o.Rtol = 1e-12
	y, out := []float64{1, 0}, make([]float64, 2*len(tOut))
	if _, e := Dop853SolveDense(dopOsc, 0, y, tOut, out, o, make([]float64, Dop853WorkLen(2))); e != nil {
		t.Fatal(e)
	}
	if out[0] != 1 || out[1] != 0 {
		t.Fatalf("start %v", out[:2])
	}
	for i, w := range want {
		if math.Abs(out[2*(i+1)]-w) >= 1e-9 {
			t.Errorf("t=%v: %v vs %v", tOut[i+1], out[2*(i+1)], w)
		}
	}
}

func TestDop853StepAndDenseOrder(t *testing.T) {
	fixed := func(steps int) float64 {
		h := 4 / float64(steps)
		y, k, yn := []float64{1, 0}, make([]float64, 26), make([]float64, 2)
		e5, e3 := make([]float64, 2), make([]float64, 2)
		for i := range steps {
			dopOsc(0, y, k[:2])
			if e := Dop853Step(dopOsc, float64(i)*h, h, y, k, yn, e5, e3); e != nil {
				t.Fatal(e)
			}
			copy(y, yn)
		}
		return math.Max(math.Abs(y[0]-math.Cos(4)), math.Abs(y[1]+math.Sin(4)))
	}
	if order := math.Log2(fixed(8) / fixed(16)); order < 7.5 || order > 8.8 {
		t.Errorf("step order %v", order)
	}
	dense := func(h float64) float64 {
		y, k, yn, rc := []float64{1}, make([]float64, 16), make([]float64, 1), make([]float64, 7)
		k[0] = -1
		if e := Dop853Step(dopDecay, 0, h, y, k, yn, make([]float64, 1), make([]float64, 1)); e != nil {
			t.Fatal(e)
		}
		if e := Dop853DensePrepare(dopDecay, 0, h, y, yn, k, rc); e != nil {
			t.Fatal(e)
		}
		worst := 0.0
		for i := 1; i < 20; i++ {
			tt, out := h*float64(i)/20, []float64{0}
			Dop853DenseEval(0, h, y, rc, tt, out)
			worst = math.Max(worst, math.Abs(out[0]-math.Exp(-tt)))
		}
		return worst
	}
	e1, e2 := dense(1), dense(0.5)
	if order := math.Log2(e1 / e2); order < 7 || order > 9.5 || e2 >= 1e-7 {
		t.Errorf("dense order %v error %v", order, e2)
	}
}

func TestDop853ErrorNormAndEvent(t *testing.T) {
	a, b := 3e-9, 4e-9
	sc := 2e-6
	e5, e3 := a/sc*(a/sc), b/sc*(b/sc)
	want := e5 / math.Sqrt(e5+0.01*e3)
	if got := Dop853ErrorNorm([]float64{a}, []float64{b}, []float64{1}, []float64{0.5}, 1e-6, 1e-6); math.Abs(got-want) > 1e-15*want {
		t.Errorf("norm %v vs %v", got, want)
	}
	if Dop853ErrorNorm([]float64{0}, []float64{0}, []float64{1}, []float64{1}, 1e-6, 1e-6) != 0 || Dop853ErrorNorm[float64](nil, nil, nil, nil, 1, 1) != 0 {
		t.Error("zero norm")
	}
	y, work := []float64{1, 0}, make([]float64, Dop853WorkLen(3))
	g := func(_ float64, y []float64) float64 { return y[0] }
	ev, e := Dop853SolveEvent(dopOsc, g, 0, 3, y, dopTight(), work)
	if e != nil || !ev.Found || math.Abs(ev.T-math.Pi/2) > 1e-9 || math.Abs(y[0]) > 1e-9 || math.Abs(y[1]+1) > 1e-9 {
		t.Errorf("event %+v %v %v", ev, y, e)
	}
	y = []float64{1, 0}
	if ev, e = Dop853SolveEvent(dopOsc, g, 0, 1, y, dopTight(), work); e != nil || ev.Found || ev.T != 1 {
		t.Errorf("no event %+v %v", ev, e)
	}
}

func TestDop853InvalidInputs(t *testing.T) {
	nan := math.NaN()
	k, yn, e5, e3, y := make([]float64, 13), make([]float64, 1), make([]float64, 1), make([]float64, 1), []float64{1}
	name := func(e error) string {
		var in *InvalidInputError
		if errors.As(e, &in) {
			return in.Name
		}
		return "other"
	}
	for _, c := range []struct {
		want string
		err  error
	}{
		{"t", Dop853Step(dopDecay, nan, 0.1, y, k, yn, e5, e3)},
		{"h", Dop853Step(dopDecay, 0, nan, y, k, yn, e5, e3)},
		{"y", Dop853Step(dopDecay, 0, 0.1, nil, k, yn, e5, e3)},
		{"k", Dop853Step(dopDecay, 0, 0.1, y, k[:12], yn, e5, e3)},
		{"y_new", Dop853Step(dopDecay, 0, 0.1, y, k, nil, e5, e3)},
		{"err5", Dop853Step(dopDecay, 0, 0.1, y, k, yn, nil, e3)},
		{"err3", Dop853Step(dopDecay, 0, 0.1, y, k, yn, e5, nil)},
		{"k", Dop853DensePrepare(dopDecay, 0, 0.1, y, yn, k, make([]float64, 7))},
		{"rc", Dop853DensePrepare(dopDecay, 0, 0.1, y, yn, make([]float64, 16), make([]float64, 6))},
	} {
		if name(c.err) != c.want {
			t.Errorf("want %s got %v", c.want, c.err)
		}
	}
	_, e := Dop853Solve(dopDecay, 0, 1, y, dopTight(), make([]float64, 25))
	if name(e) != "work" || !errors.Is(e, ErrInvalidInput) {
		t.Errorf("work: %v", e)
	}
	_, e = Dop853SolveDense(dopDecay, 0, y, nil, nil, dopTight(), nil)
	if name(e) != "t_out" {
		t.Errorf("t_out: %v", e)
	}
}

// Given docs/go.md, when read, then it holds the example of Dop853Solve and its output.
func TestDocsGoHoldsDop853Example(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	src := readGoDoc(t, func() ([]byte, error) { return os.ReadFile("dop853_example_test.go") })
	part := strings.Split(src, "// docs:start\n")[1]
	code, rest, _ := strings.Cut(part, "// docs:end")
	code = strings.ReplaceAll(strings.TrimSpace(code), "\n\t", "\n")
	if !slices.Contains(docBlocks(t, doc, "go"), code) {
		t.Errorf("document missing Go block:\n%s", code)
	}
	_, want, _ := strings.Cut(rest, "// Output:\n\t// ")
	want, _, _ = strings.Cut(want, "\n")
	_, shown, ok := strings.Cut(doc, "<!-- expected output of ExampleDop853Solve -->\n")
	if !ok || !strings.Contains(shown, "```output\n"+want+"\n```") {
		t.Errorf("document missing output %q", want)
	}
}
