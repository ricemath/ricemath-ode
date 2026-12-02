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

	}
}

// Given generated data, when both precisions replay, then derivative and solver bounds hold.
func TestFdJacobianRosenbrock23FdReplays(t *testing.T) { rosenData[float64](t); rosenData[float32](t) }

func rosenData[T Float](t *testing.T) {
	for name, count := range map[string]int{"fd_jacobian": 433, "rosenbrock23_fd": 40} {
		if name == "fd_jacobian" && is32[T]() {
			count = 217
		}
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
				if want == "InvalidInput:work" {
					nw--
				}
				if want == "InvalidInput:pivots" {
					np--
				}
				o := replayOptionsFor[T](c)
				var stats Stats
				stats, e = Rosenbrock23Fd(f, 0, T(c.num("t1")), y, &o, make([]T, nw), make([]int, np))
				value = y[int(c.num("i"))]
				if e == nil {
					bound = c.num("k") * (c.num("atol") + c.num("rtol")*c.num("scale"))
					part3Check(t, stats.Steps == stats.Accepted+stats.Rejected && stats.Jacobians == stats.Steps, stats)
				}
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
	for _, c := range []struct {
		name           string
		time           float64
		y, f0, a, b, w []float64
	}{
		{"t", math.NaN(), nil, nil, nil, nil, nil},
		{"y", 0, nil, nil, nil, nil, nil},
		{"y", 0, []float64{math.Inf(1)}, nil, nil, nil, nil},
		{"f0", 0, y, nil, nil, nil, nil},
		{"jy", 0, y, y, nil, nil, nil},
		{"jt", 0, y, y, y, nil, nil},
		{"work", 0, y, y, y, y, w[:1]},
	} {
		var got *InvalidInputError
		e := FdJacobian(f, c.time, c.y, c.f0, c.a, c.b, c.w)
		part3Check(t, errors.As(e, &got) && got.Name == c.name, c.name, e)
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
