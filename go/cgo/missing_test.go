//go:build cgo

package odecgo

import (
	"math"
	"reflect"
	"testing"

	ode "github.com/ricemath/ricemath-ode-rust/go"
	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

// Given fresh deterministic inputs, when each added API runs in both precisions,
// then states, scalars, pivots, statistics and error variants agree with pure Go.
func TestAddedFunctions(t *testing.T) {
	addedFunctions[float64](t, 2e-10)
	addedFunctions[float32](t, 3e-4)
}

func addedFunctions[T ode.Float](t *testing.T, tolerance float64) {
	t.Helper()
	points, err := fixture.Read("../../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, fields := range points.Rows {
		c := row{}
		for i, name := range points.Columns {
			c[name] = fields[i]
		}
		if c["function"] != "solve" || c["problem"] != "decay" || c["method"] != "bs23" {
			continue
		}
		count++
		for _, name := range []string{"integral", "event", "richardson", "fd", "rosen", "band_factor", "band_solve", "band_det", "det", "transpose", "norm", "rcond"} {
			for _, bad := range []bool{false, true} {
				a, ea := addedResult[T](name, c, false, bad)
				b, eb := addedResult[T](name, c, true, bad)
				if !sameError(ea, eb) {
					t.Fatalf("%s bad=%t: %v / %v", name, bad, ea, eb)
				}
				if bad && ea == nil {
					t.Fatalf("%s: missing invalid input coverage", name)
				}
				if ea != nil {
					continue
				}
				if len(a) != len(b) {
					t.Fatalf("%s: lengths differ", name)
				}
				for i, x := range a {
					y := b[i]
					if math.IsNaN(float64(y)) || math.Abs(float64(x-y)) > tolerance*math.Max(1, math.Abs(float64(x))) {
						t.Fatalf("%s bad=%t index=%d: %v / %v", name, bad, i, a, b)
					}
				}
			}
		}
	}
	if count == 0 {
		t.Fatal("no fresh decay points")
	}
}

func addedResult[T ode.Float](name string, c row, native, bad bool) ([]T, error) {
	if name == "integral" || name == "event" || name == "richardson" || name == "fd" || name == "rosen" {
		return addedDriver[T](name, c, native, bad)
	}
	return addedMatrix[T](name, T(c.num("in4")), native, bad)
}

func addedDriver[T ode.Float](name string, c row, native, bad bool) ([]T, error) {
	integral, event, richardson := ode.SolveIntegral[T], ode.SolveEventDir[T], ode.SolveFixedRichardson[T]
	fd, rosen := ode.FdJacobian[T], ode.Rosenbrock23Fd[T]
	if native {
		integral, event, richardson, fd, rosen = SolveIntegral[T], SolveEventDir[T], SolveFixedRichardson[T], FdJacobian[T], Rosenbrock23Fd[T]
	}
	tab, o := tableau[T]("bs23"), DefaultOptions[T]()
	y, end := []T{T(c.num("in4"))}, T(c.num("in1"))
	f := func(_ T, y, dy []T) { dy[0] = -y[0] }
	extra, work := make([]T, 1), make([]T, max(RichardsonWorkLen(4, 1), Rosenbrock23FdWorkLen(1)))
	if bad {
		work = nil
	}
	var stats ode.Stats
	var err error
	switch name {
	case "integral":
		stats, err = integral(&tab, f, 0, end, y, extra, &o, work)
	case "event":
		eo := ode.NewEventOptions(&o).WithDirection(-1)
		if bad {
			eo.Direction = 2
		}
		// Capture the initial level before the solver mutates y.
		level := y[0] / 2
		g := func(_ T, state []T) T { return state[0] - level }
		ev, e := event(&tab, f, g, 0, end, y, &eo, work)
		err, stats = e, ev.Stats
		extra = []T{ev.T, pick(ev.Found, T(1), T(0))}
	case "richardson":
		stats, err = richardson(&tab, f, 0, end, 17, y, extra, work)
	case "fd":
		jy, jt := make([]T, 1), make([]T, 1)
		err = fd(f, T(0.375), y, []T{-y[0]}, jy, jt, work)
		extra = []T{jy[0], jt[0]}
	case "rosen":
		stats, err = rosen(f, 0, end, y, &o, work, make([]int, 1))
	}
	out := make([]T, 0, len(y)+len(extra)+5)
	out = append(out, y...)
	out = append(out, extra...)
	return append(out, T(stats.Steps), T(stats.Accepted), T(stats.Rejected), T(stats.Evaluations), T(stats.Jacobians)), err
}

func addedMatrix[T ode.Float](name string, seed T, native, bad bool) ([]T, error) {
	factor, bandFactor, bandSolve, bandDet := ode.LuFactor[T], ode.BandLuFactor[T], ode.BandLuSolve[T], ode.BandLuDet[T]
	det, transpose, norm, rcond := ode.LuDet[T], ode.LuSolveTranspose[T], ode.MatrixNorm1[T], ode.LuRcond1[T]
	if native {
		factor, bandFactor, bandSolve, bandDet = LuFactor[T], BandLuFactor[T], BandLuSolve[T], BandLuDet[T]
		det, transpose, norm, rcond = LuDet[T], LuSolveTranspose[T], MatrixNorm1[T], LuRcond1[T]
	}
	a, p, b := []T{seed / 8, 3, 4, seed + 7}, make([]int, 2), []T{seed - 1, seed + 1}
	ab := []T{0, 0, a[0], a[2], 0, a[1], a[3], 0}
	n := 2
	if bad {
		n = 0
	}
	var err error
	var value T
	switch name {
	case "band_factor":
		err = bandFactor(ab, n, 1, 1, p)
	case "band_solve", "band_det":
		err = bandFactor(ab, 2, 1, 1, p)
		if err == nil {
			if name == "band_solve" {
				err = bandSolve(ab, n, 1, 1, p, b)
			} else {
				value, err = bandDet(ab, n, 1, 1, p)
			}
		}
	case "norm":
		value, err = norm(a, n)
	default:
		anorm, e := norm(a, 2)
		if e != nil {
			return nil, e
		}
		if err = factor(a, 2, p); err == nil {
			switch name {
			case "det":
				value, err = det(a, n, p)
			case "transpose":
				err = transpose(a, n, p, b)
			case "rcond":
				value, err = rcond(a, n, p, anorm, make([]T, 4))
			}
		}
	}
	out := make([]T, 0, len(a)+len(ab)+len(b)+3)
	out = append(out, a...)
	out = append(out, ab...)
	out = append(out, b...)
	return append(out, value, T(p[0]), T(p[1])), err
}

// Given zero, negative and overflowing sizes, when storage helpers run,
// then they saturate or return zero exactly as the pure Go helpers do.
func TestAddedLengths(t *testing.T) {
	limit := int(^uint(0) >> 1)
	for _, n := range []int{-1, 0, 1, 7, limit / 2, limit} {
		check(t, Rosenbrock23FdWorkLen(n) == ode.Rosenbrock23FdWorkLen(n), n)
		for _, k := range []int{-1, 0, 3, limit} {
			check(t, RichardsonWorkLen(k, n) == ode.RichardsonWorkLen(k, n), k, n)
			check(t, BandLen(n, k, k) == ode.BandLen(n, k, k), n, k)
		}
	}
}

// Given singular factors and invalid pivots, when new matrix functions run,
// then the concrete error variants match pure Go.
func TestAddedMatrixErrors(t *testing.T) {
	for _, p := range [][]int{{0, 1}, {-1, 1}, {0}, {0, 2}} {
		a := []float64{0, 0, 0, 0}
		e1 := LuSolveTranspose(a, 2, p, make([]float64, 2))
		e2 := ode.LuSolveTranspose(a, 2, p, make([]float64, 2))
		check(t, sameError(e1, e2), e1, e2)
		_, e1 = LuRcond1(a, 2, p, 1, make([]float64, 4))
		_, e2 = ode.LuRcond1(a, 2, p, 1, make([]float64, 4))
		check(t, reflect.TypeOf(e1) == reflect.TypeOf(e2), e1, e2)
	}
}

// Given truncated derivative buffers, when FdJacobian runs, then it validates
// every length before a callback and leaves the supplied output unchanged.
func TestAddedShortBuffers(t *testing.T) {
	for short := range 4 {
		buffers := [][]float32{{-2}, {7}, {8}, {9, 10}}
		buffers[short] = buffers[short][:0]
		want := make([][]float32, len(buffers))
		for i, b := range buffers {
			want[i] = append([]float32{}, b...)
		}
		calls := 0
		f := func(_ float32, _, _ []float32) { calls++ }
		got := FdJacobianF32(f, 0, []float32{2}, buffers[0], buffers[1], buffers[2], buffers[3])
		expected := ode.FdJacobian(f, 0, []float32{2}, want[0], want[1], want[2], want[3])
		check(t, sameError(got, expected) && got != nil && calls == 0, short, got, expected, calls)
		for i, b := range buffers {
			check(t, reflect.DeepEqual(b, want[i]), short, i, b, want[i])
		}
	}
}

// Given callback failure, when a new finite-difference solver calls C,
// then the original panic resumes after the callback handle is released.
func TestAddedCallbackPanic(t *testing.T) {
	defer func() { check(t, recover() == "finite difference callback") }()
	f := func(_ float32, _, _ []float32) { panic("finite difference callback") }
	err := FdJacobianF32(f, 0, []float32{1}, []float32{-1}, make([]float32, 1), make([]float32, 1), make([]float32, 2))
	t.Fatalf("callback did not panic: %v", err)
}
