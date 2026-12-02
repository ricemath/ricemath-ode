package ode

import (
	"math"
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

// Given generated cases, when replayed in both precisions, then all O, X and P bounds hold.
func TestRosenbrock23Replays(t *testing.T) {
	rosenReplay[float64](t)
	rosenReplay[float32](t)
	for _, c := range [][3]int{{-1, 0, 0}, {0, 0, 0}, {1, 10, 13}, {2, 22, 28}, {maxInt, maxInt, maxInt}, {maxInt / 9, maxInt, maxInt}} {
		part3Check(t, Rosenbrock23WorkLen(c[0]) == c[1] && Rosenbrock23FdWorkLen(c[0]) == c[2], c)
	}
}

func rosenReplay[T Float](t *testing.T) {
	rows, errorRows := 0, 0
	for _, fn := range []string{"rosenbrock23_step", "rosenbrock23"} {
		r := replay(t, fn, "rosenbrock23", func(c replayCase) (replayOutcome[T], error) {
			y, o := optionProblem[T](c["problem"]), replayOptionsFor[T](c)
			n := len(y)
			f := func(time T, y, d []T) { optionRHS(c["problem"], time, y, d) }
			j := func(time T, y, a, b []T) { rosenJac(c["problem"], time, y, a, b) }
			nw, np := Rosenbrock23WorkLen(n), n
			nw -= map[string]int{"short_work": 1}[c["variant"]]
			np -= map[string]int{"short_pivots": 1}[c["variant"]]
			w, p := make([]T, nw), make([]int, np)
			if fn == "rosenbrock23_step" {
				out := make([]T, 2*n)
				e := Rosenbrock23Step(f, j, T(c.num("t0")), T(c.num("t1"))-T(c.num("t0")), y, out, w, p)
				out = out[n*map[string]int{"err": 1}[c["variant"]]:]
				return replayOutcome[T]{Values: out[:n]}, e
			}
			if c["extra"] != "-" {
				o.MaxSteps = uint32(c.num("extra"))
			}
			s, e := Rosenbrock23(f, j, T(c.num("t0")), T(c.num("t1")), y, &o, w, p)
			if e == nil {
				part3Check(t, s.Steps == s.Accepted+s.Rejected && s.Jacobians == s.Steps, s)
			}
			return replayOutcome[T]{Values: y, Steps: &s.Steps}, e
		})
		rows, errorRows = rows+r.Rows, errorRows+r.ErrorRows
		t.Logf("%s f32=%v: %+v", fn, is32[T](), r)
	}
	part3Check(t, rows == map[bool]int{false: 95, true: 86}[is32[T]()] && errorRows == 4, rows, errorRows)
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
	}
}

// Given generated data, when both precisions replay, then derivative and solver bounds hold.
func TestFdJacobianRosenbrock23FdReplays(t *testing.T) { rosenData[float64](t); rosenData[float32](t) }

func rosenData[T Float](t *testing.T) {
	for name, count := range map[string]int{"fd_jacobian": 433, "rosenbrock23_fd": 40} {
		count -= map[bool]int{true: 216}[name == "fd_jacobian" && is32[T]()]
		suffix := map[bool]string{true: "_f32", false: ""}[is32[T]()]
		table, e := fixture.Read("../tests/data/" + name + suffix + ".tsv")
		part3Check(t, e == nil, e)
		report := replayReport{}
		for _, row := range table.Rows {
			c := replayCase{}
			for i, key := range table.Columns {
				c[key] = row[i]
			}
			y := optionProblem[T](c["problem"])
			if name == "fd_jacobian" {
				y = luList[T](strings.ReplaceAll(c["y"], ";", ","))
			}
			n, calls := len(y), 0
			f := func(time T, y, d []T) { calls++; optionRHS(c["problem"], time, y, d) }
			value, bound := T(0), 0.0
			want := c["o"]
			if name == "fd_jacobian" {
				f0, a, b := make([]T, n), make([]T, n*n), make([]T, n)
				if c["route"] == "E" {
					f0, want = nil, "InvalidInput:f0"
				} else {
					f(T(c.num("t")), y, f0)
				}
				calls = 0
				e = FdJacobian(f, T(c.num("t")), y, f0, a, b, make([]T, 2*n))
				if e == nil {
					i, j := int(c.num("i")), int(c.num("j"))
					value = b[i]
					if j != n {
						value = a[i*n+j]
					}
					bound = c.num("k") * math.Sqrt(float64(epsilon[T]())) * math.Max(1, math.Max(math.Abs(c.num("o")), c.num("scale")))
					part3Check(t, calls == n+1, c, calls)
				}
			} else {
				nw, np := Rosenbrock23FdWorkLen(n), n
				nw -= map[string]int{"InvalidInput:work": 1}[want]
				np -= map[string]int{"InvalidInput:pivots": 1}[want]
				o := replayOptionsFor[T](c)
				var stats Stats
				stats, e = Rosenbrock23Fd(f, 0, T(c.num("t1")), y, &o, make([]T, nw), make([]int, np))
				value = y[int(c.num("i"))]
				bound = c.num("k") * (c.num("atol") + c.num("rtol")*c.num("scale"))
				part3Check(t, stats.Steps == stats.Accepted+stats.Rejected && stats.Jacobians == stats.Steps, stats)
			}
			report.Rows++
			if c["route"] == "E" || c["method"] == "E" {
				part3Check(t, replayError(want, e), c, e)
				report.ErrorRows++
			} else {
				part3Check(t, e == nil && math.Abs(float64(value)-c.num("o")) <= bound, c, value, e)
			}
		}
		part3Check(t, report.Rows == count && report.ErrorRows == map[string]int{"fd_jacobian": 1, "rosenbrock23_fd": 4}[name], report)
		t.Logf("%s f32=%v: %+v", name, is32[T](), report)
	}
}

// Given invalid inputs, when differenced, then errors.As identifies the first invalid argument.
func TestFdJacobianValidation(t *testing.T) {
	f := func(_ float64, _, _ []float64) { t.Fatal("unexpected callback") }
	y, w := []float64{1}, make([]float64, 2)
	for name, cases := range map[string][]error{
		"t":    {FdJacobian(f, math.NaN(), nil, nil, nil, nil, nil)},
		"y":    {FdJacobian(f, 0, nil, nil, nil, nil, nil), FdJacobian(f, 0, []float64{math.Inf(1)}, nil, nil, nil, nil)},
		"f0":   {FdJacobian(f, 0, y, nil, nil, nil, nil)},
		"jy":   {FdJacobian(f, 0, y, y, nil, nil, nil)},
		"jt":   {FdJacobian(f, 0, y, y, y, nil, nil)},
		"work": {FdJacobian(f, 0, y, y, y, y, w[:1])},
	} {
		for _, e := range cases {
			part3Check(t, replayError("InvalidInput:"+name, e), name, e)
		}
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
	for _, read := range []func() ([]byte, error){
		func() ([]byte, error) { return os.ReadFile("../src/control.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/dense.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/event.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/fixed.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/hermite.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/linalg.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/step.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/solve.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/rosenbrock23.rs") },
	} {
		data, e := read()
		part3Check(t, e == nil, e)
		text := strings.SplitN(string(data), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(text, -1) {
			found[match[1]] = true
			part3Check(t, ports[match[1]] != nil, match[1])
		}
	}
	part3Check(t, len(found) == 30 && len(found) == len(ports), len(found), len(ports))
}
