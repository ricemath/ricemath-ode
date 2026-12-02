package ode

import (
	"errors"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

// Given generated cases, when replayed in both precisions, then all O, X and P bounds hold.
func TestRosenbrock23Replays(t *testing.T) { rosenReplay[float64](t); rosenReplay[float32](t) }

func rosenReplay[T Float](t *testing.T) {
	for _, fn := range []string{"rosenbrock23_step", "rosenbrock23"} {
		r := replay(t, fn, "rosenbrock23", func(c replayCase) (replayOutcome[T], error) {
			y := optionProblem[T](c["problem"])
			n := len(y)
			f := func(time T, y, d []T) { optionRHS(c["problem"], time, y, d) }
			j := func(time T, y, a, b []T) { rosenJac(c["problem"], time, y, a, b) }
			nw, np := Rosenbrock23WorkLen(n), n
			if c["variant"] == "short_work" {
				nw--
			}
			if c["variant"] == "short_pivots" {
				np--
			}
			w, p := make([]T, nw), make([]int, np)
			if fn == "rosenbrock23_step" {
				out := make([]T, 2*n)
				e := Rosenbrock23Step(f, j, T(c.num("t0")), T(c.num("t1"))-T(c.num("t0")), y, out, w, p)
				if c["variant"] == "err" {
					out = out[n:]
				}
				return replayOutcome[T]{Values: out[:n]}, e
			}
			o := replayOptionsFor[T](c)
			if c["extra"] != "-" {
				o.MaxSteps = uint32(c.num("extra"))
			}
			s, e := Rosenbrock23(f, j, T(c.num("t0")), T(c.num("t1")), y, &o, w, p)
			if e == nil {
				part3Check(t, s.Steps == s.Accepted+s.Rejected && s.Jacobians == s.Steps, s)
			}
			return replayOutcome[T]{Values: y, Steps: &s.Steps}, e
		})
		count, errs := 64, 0
		if fn == "rosenbrock23" {
			count, errs = 31, 4
			if is32[T]() {
				count = 22
			}
		}
		part3Check(t, r.Rows == count && r.ErrorRows == errs, r)
		t.Logf("%s f32=%v: %+v", fn, is32[T](), r)
	}
}

func rosenJac[T Float](p string, time T, y, a, b []T) {
	clear(a)
	clear(b)
	switch p {
	case "decay":
		a[0] = -1
	case "oscillator":
		a[1], a[2] = 1, -1
	case "logistic":
		a[0] = 1 - T(2*y[0])
	case "gaussian":
		a[0], b[0] = -2*time, -2*y[0]
	case "stiff_linear":
		copy(a, []T{-501, 500, 500, -501})
	case "prothero_robinson":
		a[0], b[0] = -10000, T(10000*cos(time))-sin(time)
	case "kepler":
		r2 := T(y[0]*y[0]) + T(y[1]*y[1])
		r3 := r2 * sqrt(r2)
		r5 := r3 * r2
		a[2], a[7] = 1, 1
		a[8], a[9] = -1/r3+T(T(3*y[0])*y[0])/r5, T(T(3*y[0])*y[1])/r5
		a[12], a[13] = a[9], -1/r3+T(T(3*y[1])*y[1])/r5
	}
}

func rosenTable[T Float](t *testing.T, name string) []replayCase {
	t.Helper()
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	table, e := fixture.Read("../tests/data/" + name + suffix + ".tsv")
	if e != nil {
		t.Fatal(e)
	}
	rows := make([]replayCase, len(table.Rows))
	for i, row := range table.Rows {
		rows[i] = replayCase{}
		for j, key := range table.Columns {
			rows[i][key] = row[j]
		}
	}
	return rows
}

// Given generated Jacobian rows, when differenced, then bounds and n+1 callback counts hold.
func TestFdJacobianReplays(t *testing.T) { fdReplay[float64](t); fdReplay[float32](t) }

func fdReplay[T Float](t *testing.T) {
	rows := rosenTable[T](t, "fd_jacobian")
	r := replayReport{}
	for _, c := range rows {
		vals, e := fixture.Floats(c["y"], ";")
		part3Check(t, e == nil, e)
		y := make([]T, len(vals))
		for i, v := range vals {
			y[i] = T(v)
		}
		n := len(y)
		f0, a, b, w := make([]T, n), make([]T, n*n), make([]T, n), make([]T, 2*n)
		calls := 0
		f := func(time T, y, d []T) { calls++; optionRHS(c["problem"], time, y, d) }
		r.Rows++
		if c["route"] == "E" {
			e = FdJacobian(f, T(c.num("t")), y, nil, a, b, w)
			part3Check(t, replayError("InvalidInput:f0", e) && calls == 0, c, e)
			r.ErrorRows++
			continue
		}
		f(T(c.num("t")), y, f0)
		calls = 0
		e = FdJacobian(f, T(c.num("t")), y, f0, a, b, w)
		part3Check(t, e == nil && calls == n+1, c, e, calls)
		i, j := int(c.num("i")), int(c.num("j"))
		value := b[i]
		if j != n {
			value = a[i*n+j]
		}
		bound := c.num("k") * math.Sqrt(float64(epsilon[T]())) * math.Max(1, math.Max(math.Abs(c.num("o")), c.num("scale")))
		part3Check(t, math.Abs(float64(value)-c.num("o")) <= bound, c, value, bound)
	}
	count := 433
	if is32[T]() {
		count = 217
	}
	part3Check(t, r.Rows == count && r.ErrorRows == 1, r)
	t.Logf("fd_jacobian f32=%v: %+v", is32[T](), r)
}

// Given FD solver rows, when integrated, then oracle and input-error bounds hold.
func TestRosenbrock23FdReplays(t *testing.T) { rosenFdReplay[float64](t); rosenFdReplay[float32](t) }

func rosenFdReplay[T Float](t *testing.T) {
	r := replayReport{}
	for _, c := range rosenTable[T](t, "rosenbrock23_fd") {
		y := optionProblem[T](c["problem"])
		n := len(y)
		nw, np := Rosenbrock23FdWorkLen(n), n
		if c["o"] == "InvalidInput:work" {
			nw--
		}
		if c["o"] == "InvalidInput:pivots" {
			np--
		}
		o := replayOptionsFor[T](c)
		s, e := Rosenbrock23Fd(func(time T, y, d []T) { optionRHS(c["problem"], time, y, d) }, 0, T(c.num("t1")), y, &o, make([]T, nw), make([]int, np))
		r.Rows++
		if c["method"] == "E" {
			part3Check(t, replayError(c["o"], e), c, e)
			r.ErrorRows++
			continue
		}
		part3Check(t, e == nil, c, e)
		bound := c.num("k") * (c.num("atol") + c.num("rtol")*c.num("scale"))
		part3Check(t, math.Abs(float64(y[int(c.num("i"))])-c.num("o")) <= bound, c, y, bound)
		part3Check(t, s.Steps == s.Accepted+s.Rejected && s.Jacobians == s.Steps, s)
	}
	part3Check(t, r.Rows == 40 && r.ErrorRows == 4, r)
	t.Logf("rosenbrock23_fd f32=%v: %+v", is32[T](), r)
}

// Given invalid arguments, when FdJacobian runs, then errors.As names the first invalid input.
func TestFdJacobianValidation(t *testing.T) {
	for _, name := range []string{"t", "y", "nonfinite_y", "f0", "jy", "jt", "work"} {
		time := 0.0
		y, f0, a, b, w := []float64{1}, []float64{1}, []float64{0}, []float64{0}, make([]float64, 2)
		switch name {
		case "t":
			time = math.NaN()
			y = nil
		case "y":
			y = nil
			f0 = nil
		case "nonfinite_y":
			y[0] = math.Inf(1)
		case "f0":
			f0 = nil
			a = nil
		case "jy":
			a = nil
			b = nil
		case "jt":
			b = nil
			w = nil
		case "work":
			w = w[:1]
		}
		e := FdJacobian(func(_ float64, _, _ []float64) { t.Fatal("unexpected callback") }, time, y, f0, a, b, w)
		want := name
		if name == "nonfinite_y" {
			want = "y"
		}
		var got *InvalidInputError
		part3Check(t, errors.As(e, &got) && got.Name == want, e)
	}
}

// Given dimensions, when work lengths are calculated, then counts saturate without overflow.
func TestRosenbrock23WorkLen(t *testing.T) {
	for _, c := range [][3]int{{-1, 0, 0}, {0, 0, 0}, {1, 10, 13}, {2, 22, 28}, {maxInt, maxInt, maxInt}, {maxInt / 9, maxInt, maxInt}} {
		part3Check(t, Rosenbrock23WorkLen(c[0]) == c[1] && Rosenbrock23FdWorkLen(c[0]) == c[2], c)
	}
}

// Given the public Rust modules, when scanned, then their function set equals the Go port map.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"error_norm": ErrorNorm[float64], "initial_step": InitialStep[float64], "hermite": Hermite[float64],
		"work_len": WorkLen, "step": Step[float64], "solve": Solve[float64], "solve_with": SolveWith[float64],
		"solve_event_dir": SolveEventDir[float64], "solve_integral": SolveIntegral[float64], "richardson_work_len": RichardsonWorkLen, "solve_fixed_richardson": SolveFixedRichardson[float64],
		"solve_fixed": SolveFixed[float64], "solve_dense": SolveDense[float64], "solve_event": SolveEvent[float64],
		"lu_factor": LuFactor[float64], "lu_solve": LuSolve[float64], "lu_solve_transpose": LuSolveTranspose[float64],
		"lu_det": LuDet[float64], "matrix_norm1": MatrixNorm1[float64], "lu_rcond1": LuRcond1[float64],
		"band_len": BandLen, "band_lu_factor": BandLuFactor[float64], "band_lu_solve": BandLuSolve[float64], "band_lu_det": BandLuDet[float64],
		"rosenbrock23_work_len": Rosenbrock23WorkLen, "fd_jacobian": FdJacobian[float64], "rosenbrock23_step": Rosenbrock23Step[float64],
		"rosenbrock23": Rosenbrock23[float64], "rosenbrock23_fd_work_len": Rosenbrock23FdWorkLen, "rosenbrock23_fd": Rosenbrock23Fd[float64],
	}
	found := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub (?:const )?fn ([a-z0-9_]+)`)
	for _, module := range strings.Fields("control dense event fixed hermite linalg step solve rosenbrock23") {
		data, e := os.ReadFile("../src/" + module + ".rs")
		if e != nil {
			t.Fatal(e)
		}
		text := strings.SplitN(string(data), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(text, -1) {
			found[match[1]] = true
			part3Check(t, ports[match[1]] != nil, match[1])
		}
	}
	part3Check(t, len(found) == 30 && len(found) == len(ports), len(found), len(ports))
	for name := range ports {
		part3Check(t, found[name], name)
	}
}

