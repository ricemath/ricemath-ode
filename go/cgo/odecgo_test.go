//go:build cgo && ricemath_capi

package odecgo

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	ode "ricemath.com/ode"
	"ricemath.com/ode/internal/fixture"
)

type row map[string]string

func (c row) num(key string) float64 {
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

func list[T ode.Float](s string) []T {
	v, e := fixture.Floats(s, ",")
	if e != nil {
		return nil
	}
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = T(x)
	}
	return out
}

func optionProblem[T ode.Float](name string) []T {
	return map[string][]T{"decay": {1}, "gaussian": {1}, "oscillator": {1, 0}, "logistic": {T(0.1)}, "kepler": {0.5, 0, 0, T(math.Sqrt(3))}, "stiff_linear": {2, 0}, "prothero_robinson": {0}}[name]
}

func optionRHS[T ode.Float](name string, time T, y, dy []T) {
	map[string]func(){
		"decay": func() { dy[0] = -y[0] }, "oscillator": func() { dy[0], dy[1] = y[1], -y[0] }, "logistic": func() { dy[0] = y[0] * (1 - y[0]) }, "gaussian": func() { dy[0] = -(2 * time) * y[0] },
		"kepler": func() {
			r2 := T(y[0]*y[0]) + T(y[1]*y[1])
			r3 := r2 * T(math.Sqrt(float64(r2)))
			dy[0], dy[1], dy[2], dy[3] = y[2], y[3], -y[0]/r3, -y[1]/r3
		},
		"stiff_linear":      func() { dy[0], dy[1] = T(-501*y[0])+T(500*y[1]), T(500*y[0])+T(-501*y[1]) },
		"prothero_robinson": func() { dy[0] = T(-10000*(y[0]-T(math.Sin(float64(time))))) + T(math.Cos(float64(time))) },
	}[name]()
}

func rosenJac[T ode.Float](p string, time T, y, a, b []T) {
	clear(a)
	clear(b)
	copy(a, map[string][]T{
		"decay": {-1}, "oscillator": {0, 1, -1, 0}, "stiff_linear": {-501, 500, 500, -501},
		"logistic": {1 - T(2*y[0])}, "gaussian": {-2 * time}, "prothero_robinson": {-10000},
	}[p])
	b[0] = map[string]T{"gaussian": -2 * y[0], "prothero_robinson": T(10000*T(math.Cos(float64(time)))) - T(math.Sin(float64(time)))}[p]
}

func tableau[T ode.Float](name string) ode.Tableau[T] {
	switch name {
	case "bs23":
		return ode.NewTableau[T](name, [][]float64{{0, 0, 0, 0}, {0.5, 0, 0, 0}, {0, 0.75, 0, 0}, {2. / 9, 1. / 3, 4. / 9, 0}}, []float64{2. / 9, 1. / 3, 4. / 9, 0}, []float64{-5. / 72, 1. / 12, 1. / 9, -1. / 8}, []float64{0, 0.5, 0.75, 1}, 3, 2, true)
	case "rk4":
		return ode.NewTableau[T](name, [][]float64{{0, 0, 0, 0}, {0.5, 0, 0, 0}, {0, 0.5, 0, 0}, {0, 0, 1, 0}}, []float64{1. / 6, 1. / 3, 1. / 3, 1. / 6}, []float64{0, 0, 0, 0}, []float64{0, 0.5, 0.5, 1}, 4, 0, false)
	case "dopri5":
		return ode.NewTableau[T](name, [][]float64{{0, 0, 0, 0, 0, 0, 0}, {1.0 / 5, 0, 0, 0, 0, 0, 0}, {3.0 / 40, 9.0 / 40, 0, 0, 0, 0, 0}, {44.0 / 45, -56.0 / 15, 32.0 / 9, 0, 0, 0, 0}, {19372.0 / 6561, -25360.0 / 2187, 64448.0 / 6561, -212.0 / 729, 0, 0, 0}, {9017.0 / 3168, -355.0 / 33, 46732.0 / 5247, 49.0 / 176, -5103.0 / 18656, 0, 0}, {35.0 / 384, 0, 500.0 / 1113, 125.0 / 192, -2187.0 / 6784, 11.0 / 84, 0}}, []float64{35.0 / 384, 0, 500.0 / 1113, 125.0 / 192, -2187.0 / 6784, 11.0 / 84, 0}, []float64{71.0 / 57600, 0, -71.0 / 16695, 71.0 / 1920, -17253.0 / 339200, 22.0 / 525, -1.0 / 40}, []float64{0, 1.0 / 5, 3.0 / 10, 4.0 / 5, 8.0 / 9, 1, 1}, 5, 4, true)
	case "rkf45":
		return ode.NewTableau[T](name, [][]float64{{0, 0, 0, 0, 0, 0}, {1.0 / 4, 0, 0, 0, 0, 0}, {3.0 / 32, 9.0 / 32, 0, 0, 0, 0}, {1932.0 / 2197, -7200.0 / 2197, 7296.0 / 2197, 0, 0, 0}, {439.0 / 216, -8, 3680.0 / 513, -845.0 / 4104, 0, 0}, {-8.0 / 27, 2, -3544.0 / 2565, 1859.0 / 4104, -11.0 / 40, 0}}, []float64{16.0 / 135, 0, 6656.0 / 12825, 28561.0 / 56430, -9.0 / 50, 2.0 / 55}, []float64{1.0 / 360, 0, -128.0 / 4275, -2197.0 / 75240, 1.0 / 50, 2.0 / 55}, []float64{0, 1.0 / 4, 3.0 / 8, 12.0 / 13, 1, 1.0 / 2}, 5, 4, false)
	case "cash_karp":
		return ode.NewTableau[T](name, [][]float64{{0, 0, 0, 0, 0, 0}, {1.0 / 5, 0, 0, 0, 0, 0}, {3.0 / 40, 9.0 / 40, 0, 0, 0, 0}, {3.0 / 10, -9.0 / 10, 6.0 / 5, 0, 0, 0}, {-11.0 / 54, 5.0 / 2, -70.0 / 27, 35.0 / 27, 0, 0}, {1631.0 / 55296, 175.0 / 512, 575.0 / 13824, 44275.0 / 110592, 253.0 / 4096, 0}}, []float64{37.0 / 378, 0, 250.0 / 621, 125.0 / 594, 0, 512.0 / 1771}, []float64{-277.0 / 64512, 0, 6925.0 / 370944, -6925.0 / 202752, -277.0 / 14336, 277.0 / 7084}, []float64{0, 1.0 / 5, 3.0 / 10, 3.0 / 5, 1, 7.0 / 8}, 5, 4, false)
	}
	panic(name)
}

func evaluate[T ode.Float](c row, native bool) ([]T, error) {
	norm, hermite, factor, solveLU := ode.ErrorNorm[T], ode.Hermite[T], ode.LuFactor[T], ode.LuSolve[T]
	if native {
		norm, hermite, factor, solveLU = ErrorNorm[T], Hermite[T], LuFactor[T], LuSolve[T]
	}
	fName := c["function"]
	v := list[T](c["extra"])
	if fName == "error_norm" {
		return []T{norm(v[:2], v[2:4], v[4:], T(c.num("atol")), T(c.num("rtol")))}, nil
	}
	t0, t1 := T(c.num("t0")), T(c.num("t1"))
	if fName == "hermite" {
		out := make([]T, 1)
		hermite(&ode.Accepted[T]{T0: t0, T1: t1, Y0: v[:1], Y1: v[1:2], F0: v[2:3], F1: v[3:4]}, v[4], out)
		return out, nil
	}
	if fName == "lu_solve" {
		parts := strings.Split(c["extra"], ";")
		n, err := strconv.Atoi(parts[0])
		if err != nil {
			return nil, err
		}
		a, b, p := list[T](parts[1]), list[T](parts[2]), make([]int, n)
		e := factor(a, n, p)
		if e == nil {
			e = solveLU(a, n, p, b)
		}
		return b, e
	}
	return drivers[T](c, native, t0, t1)
}

func drivers[T ode.Float](c row, native bool, t0, t1 T) ([]T, error) {
	step, solve, with, fixed, dense, event, rs, rosen := ode.Step[T], ode.Solve[T], ode.SolveWith[T], ode.SolveFixed[T], ode.SolveDense[T], ode.SolveEvent[T], ode.Rosenbrock23Step[T], ode.Rosenbrock23[T]
	if native {
		step, solve, with, fixed, dense, event, rs, rosen = Step[T], Solve[T], SolveWith[T], SolveFixed[T], SolveDense[T], SolveEvent[T], Rosenbrock23Step[T], Rosenbrock23[T]
	}
	start := ode.InitialStep[T]
	if native {
		start = InitialStep[T]
	}
	fName := c["function"]
	y := optionProblem[T](c["problem"])
	y = pick(c["variant"] == "empty_y", nil, y)
	n := len(y)
	f := func(t T, y, d []T) { optionRHS(c["problem"], t, y, d) }
	jac := func(t T, y, a, b []T) { rosenJac(c["problem"], t, y, a, b) }
	o := ode.Options[T]{Rtol: T(c.num("rtol")), Atol: T(c.num("atol")), MaxStep: T(math.Inf(1)), MaxSteps: 100000}
	if fName == "initial_step" || fName == "rosenbrock23" || fName == "rosenbrock23_step" {
		return stiff(c, t0, t1, y, &o, f, jac, start, rs, rosen)
	}
	tab := tableau[T](c["method"])
	size := ode.WorkLen(tab.Stages(), n) + map[string]int{"solve_event": n}[fName] - map[string]int{"short_work": 1}[c["variant"]]
	w := make([]T, size)
	return explicit(c, &tab, f, t0, t1, y, &o, w, step, fixed, dense, event, solve, with)
}

func explicit[T ode.Float](c row, tab *ode.Tableau[T], f func(T, []T, []T), t0, t1 T, y []T, o *ode.Options[T], w []T, step func(*ode.Tableau[T], func(T, []T, []T), T, T, []T, []T, []T, []T) error, fixed func(*ode.Tableau[T], func(T, []T, []T), T, T, uint32, []T, []T) (ode.Stats, error), dense func(*ode.Tableau[T], func(T, []T, []T), T, []T, []T, []T, *ode.Options[T], []T) (ode.Stats, error), event func(*ode.Tableau[T], func(T, []T, []T), func(T, []T) T, T, T, []T, *ode.Options[T], []T) (ode.Event[T], error), solve func(*ode.Tableau[T], func(T, []T, []T), T, T, []T, *ode.Options[T], []T) (ode.Stats, error), with func(*ode.Tableau[T], func(T, []T, []T), T, T, []T, *ode.Options[T], []T, func(*ode.Accepted[T]) bool) (ode.Stats, error)) ([]T, error) {
	n := len(y)
	fName := c["function"]
	switch fName {
	case "step":
		out, err := make([]T, n), make([]T, n)
		f(t0, y, w[:n])
		e := step(tab, f, t0, t1-t0, y, w, out, err)
		out = pick(c["variant"] == "err", err, out)
		return out, e
	case "solve_fixed":
		_, e := fixed(tab, f, t0, t1, uint32(c.num("extra")), y, w)
		return y, e
	case "solve_dense":
		times := list[T](c["extra"])
		if c["error"] == "-" {
			times = []T{T(c.num("extra")), t1}
		}
		size := n*len(times) - map[string]int{"short_y_out": 1}[c["variant"]]
		out := make([]T, size)
		_, e := dense(tab, f, t0, y, times, out, o, w)
		return out[:min(n, len(out))], e
	case "solve_event":
		g := func(_ T, y []T) T { return y[0] - T(map[string]float64{"decay": 0.5, "logistic": 0.5}[c["problem"]]) }
		ev, e := event(tab, f, g, t0, t1, y, o, w)
		y = pick(c["variant"] == "t", []T{ev.T}, y)
		y = pick(c["variant"] == "found", []T{pick(ev.Found, T(1), T(0))}, y)
		return y, e
	default:
		o.MaxSteps = pick(c["extra"] == "-", uint32(100000), uint32(c.num("extra")))
		var e error
		if fName == "solve" {
			_, e = solve(tab, f, t0, t1, y, o, w)
		} else {
			_, e = with(tab, f, t0, t1, y, o, w, func(*ode.Accepted[T]) bool { return false })
		}
		return y, e
	}
}

func stiff[T ode.Float](c row, t0, t1 T, y []T, o *ode.Options[T], f func(T, []T, []T), jac func(T, []T, []T, []T), start func(func(T, []T, []T), T, T, []T, []T, uint32, *ode.Options[T], []T) (T, error), rs func(func(T, []T, []T), func(T, []T, []T, []T), T, T, []T, []T, []T, []int) error, rosen func(func(T, []T, []T), func(T, []T, []T, []T), T, T, []T, *ode.Options[T], []T, []int) (ode.Stats, error)) ([]T, error) {
	fName, n := c["function"], len(y)
	if fName == "initial_step" {
		f0 := make([]T, n)
		f(t0, y, f0)
		size := 2*n - map[string]int{"short_work": 1}[c["variant"]]
		q := uint64(2)
		if parsed, err := strconv.ParseUint(c["variant"], 10, 32); err == nil {
			q = max(parsed, 2)
		}
		h, e := start(f, t0, t1, y, f0, uint32(q), o, make([]T, size))
		return []T{h}, e
	}
	nw, np := ode.Rosenbrock23WorkLen(n)-map[string]int{"short_work": 1}[c["variant"]], n-map[string]int{"short_pivots": 1}[c["variant"]]
	w, p := make([]T, nw), make([]int, np)
	if fName == "rosenbrock23_step" {
		out := make([]T, 2*n)
		e := rs(f, jac, t0, t1-t0, y, out, w, p)
		out = out[n*map[string]int{"err": 1}[c["variant"]]:]
		return out, e
	}
	o.MaxSteps = pick(c["extra"] == "-", uint32(100000), uint32(c.num("extra")))
	_, e := rosen(f, jac, t0, t1, y, o, w, p)
	return y, e
}

func sameError(a, b error) bool {
	var x, y *ode.InvalidInputError
	return reflect.TypeOf(a) == reflect.TypeOf(b) && (!errors.As(a, &x) || errors.As(b, &y) && x.Name == y.Name)
}

// Given every C-covered fixture row, when both implementations run, then both meet the oracle bound and agree.
func TestAgreement(t *testing.T) {
	agreement[float64](t, "cases.tsv", 0x1p-52)
	agreement[float32](t, "cases_f32.tsv", 0x1p-23)
}

func agreement[T ode.Float](t *testing.T, file string, eps float64) {
	equal, count := 0, 0
	for _, c := range fixtureRows(t, file) {
		count++
		a, ea := evaluate[T](c, false)
		b, eb := evaluate[T](c, true)
		check(t, sameError(ea, eb), file, c, ea, eb)
		if ea != nil {
			continue
		}
		i := int(c.num("index"))
		x, y, o := float64(a[i]), float64(b[i]), c.num("o")
		unit := pick(c["unit"] == "eps", eps, 1.)
		bound := c.num("k") * unit * c.num("scale")
		check(t, !math.IsNaN(x) && !math.IsNaN(y) && math.Abs(x-o) <= bound && math.Abs(y-o) <= bound && math.Abs(x-y) <= 2*bound, file, c, x, y, o, bound)
		if math.Float64bits(x) == math.Float64bits(y) {
			equal++
		}
	}
	t.Logf("%s: %d rows; %d equal bits", file, count, equal)
}

// Given eight simultaneous calls with distinct inputs, when they run, then each receives its own value and error details.
func TestConcurrent(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 20 {
				n := i + 1
				check(t, Rosenbrock23WorkLen(n) == ode.Rosenbrock23WorkLen(n), n)
				o := DefaultOptions[float64]()
				fields := []*float64{&o.Rtol, &o.Atol, &o.FirstStep, &o.MaxStep}
				*fields[i%4] = -float64(n)
				e := ValidateOptions(&o)
				var bad *ode.InvalidInputError
				if !errors.As(e, &bad) || bad.Name != []string{"rtol", "atol", "first_step", "max_step"}[i%4] {
					t.Error(e)
				}
				x := float64(n)
				check(t, ErrorNorm([]float64{x}, []float64{0}, []float64{0}, 1., 0.) == x, n)
			}
		}()
	}
	wg.Wait()
}

func fixtureRows(t testing.TB, file string) []row {
	t.Helper()
	return fixtureRowsFS(t, os.DirFS("../testdata/fixtures"), file)
}

func fixtureRowsFS(t testing.TB, files fs.FS, file string) []row {
	t.Helper()
	table, e := fixture.ReadFS(files, file)
	if e != nil {
		t.Fatal(e)
	}
	rows := make([]row, len(table.Rows))
	for i, r := range table.Rows {
		rows[i] = row{}
		for j, k := range table.Columns {
			rows[i][k] = r[j]
		}
	}
	return rows
}

func firstRow(b *testing.B, function string) row {
	b.Helper()
	for _, c := range fixtureRows(b, "cases.tsv") {
		if c["function"] == function && c["error"] == "-" {
			return c
		}
	}
	b.Fatal("missing fixture")
	return nil
}

func BenchmarkRosenbrock23WorkLenGo(b *testing.B)  { benchLen(b, ode.Rosenbrock23WorkLen) }
func BenchmarkRosenbrock23WorkLenCgo(b *testing.B) { benchLen(b, Rosenbrock23WorkLen) }
func benchLen(b *testing.B, f func(int) int) {
	n := len(optionProblem[float64](firstRow(b, "rosenbrock23")["problem"]))
	bench(b, func() { f(n) })
}

func bench(b *testing.B, f func()) {
	b.ResetTimer()
	for b.Loop() {
		f()
	}
}

func BenchmarkErrorNormGo(b *testing.B)  { benchNorm(b, ode.ErrorNorm[float64]) }
func BenchmarkErrorNormCgo(b *testing.B) { benchNorm(b, ErrorNorm[float64]) }
func benchNorm(b *testing.B, f func([]float64, []float64, []float64, float64, float64) float64) {
	c := firstRow(b, "error_norm")
	v, a, r := list[float64](c["extra"]), c.num("atol"), c.num("rtol")
	bench(b, func() { f(v[:2], v[2:4], v[4:], a, r) })
}

func check(t testing.TB, ok bool, details ...any) {
	t.Helper()
	if !ok {
		t.Error(details...)
	}
}

func pick[T any](yes bool, a, b T) T {
	if yes {
		return a
	}
	return b
}

// Given a callback panic, when C returns, then Go resumes with its original payload.
func TestCallbackPanic(t *testing.T) {
	defer func() { check(t, recover() == "callback") }()
	tab, o := tableau[float64]("bs23"), DefaultOptions[float64]()
	_, err := Solve(&tab, func(_ float64, _, _ []float64) { panic("callback") }, 0, 1, []float64{1}, &o, make([]float64, 6))
	t.Fatalf("callback did not panic: %v", err)
}
