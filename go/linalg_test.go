package ode

import (
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

func luNumbers[T Float](t *testing.T, text string) []T {
	t.Helper()
	v, err := fixture.Floats(text, ",")
	if err != nil {
		t.Fatal(err)
	}
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = T(x)
	}
	return out
}

func luInt(t *testing.T, text string) int {
	t.Helper()
	n, err := strconv.Atoi(text)
	if err != nil {
		t.Fatal(err)
	}
	return n
}

func luOK(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func luWantError(t *testing.T, err error, want string) {
	t.Helper()
	if !replayError(want, err) {
		t.Fatalf("want %s, got %v", want, err)
	}
}

func luBand[T Float](a []T, n, kl, ku int) []T {
	ab := make([]T, BandLen(n, kl, ku))
	for i := range ab {
		ab[i] = T(math.NaN())
	}
	w := 2*kl + ku + 1
	for r := range n {
		for c := max(0, r-kl); c < min(n, r+ku+1); c++ {
			ab[c*w+kl+ku+r-c] = a[r*n+c]
		}
	}
	return ab
}

func luResidual[T Float](t *testing.T, a, x, b []T, transpose bool) {
	t.Helper()
	n := len(x)
	for r := range n {
		sum, size := 0.0, 0.0
		for c := range n {
			index := r*n + c
			if transpose {
				index = c*n + r
			}
			term := float64(a[index]) * float64(x[c])
			sum += term
			size += math.Abs(term)
		}
		if math.Abs(sum-float64(b[r])) > 64*float64(epsilon[T]())*(size+math.Abs(float64(b[r]))) {
			t.Fatalf("residual row %d: %g", r, sum-float64(b[r]))
		}
	}
}

func luCases[T Float](t *testing.T) {
	t.Helper()
	report := replay(t, "lu_solve", "-", func(c replayCase) (replayOutcome[T], error) {
		fields := strings.Split(c["extra"], ";")
		n := luInt(t, fields[0])
		a, b := luNumbers[T](t, fields[1]), luNumbers[T](t, fields[2])
		p := make([]int, n)
		err := LuFactor(a, n, p)
		if err == nil {
			err = LuSolve(a, n, p, b)
		}
		return replayOutcome[T]{Values: b}, err
	})
	t.Logf("cases f32=%t: %+v", is32[T](), report)
	if report.Rows != 17 || report.ErrorRows != 2 {
		t.Fatal(report)
	}
}

func luData[T Float](t *testing.T, name string, rows, errors int) {
	t.Helper()
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	table, err := fixture.Read("../tests/data/" + name + suffix + ".tsv")
	luOK(t, err)
	report, failures := replayReport{}, replayFailures{}
	for _, row := range table.Rows {
		c := replayCase{}
		for i, key := range table.Columns {
			c[key] = row[i]
		}
		c["unit"], c["steps"] = "eps", "-"
        if name != "lu_rcond" { c["x"] = "-" }
		n := luInt(t, c["n"])
		a := luNumbers[T](t, c["A"])
		p := make([]int, n)
		var got T
		if name == "lu_rcond" {
			got = luConditionRow[T](t, c, a, p)
		} else {
			got = luValueRow[T](t, c, a, p)
		}
		report.Rows++
		if c["o"] == "SingularMatrix" || c["o"] == "anorm" || c["o"] == "work" || c["o"] == "pivots" {
			report.ErrorRows++
			continue
		}
		replayValue(&report, c, got, nil, name+" "+c["case"]+c["name"], &failures)
	}
	t.Logf("%s f32=%t: %+v", name, is32[T](), report)
	if report.Rows != rows || report.ErrorRows != errors || len(failures) > 0 {
		t.Fatalf("%+v: %v", report, failures)
	}
}

func luValueRow[T Float](t *testing.T, c replayCase, original []T, p []int) T {
	t.Helper()
	n, kl, ku, i := luInt(t, c["n"]), luInt(t, c["kl"]), luInt(t, c["ku"]), luInt(t, c["i"])
	a, b := slices.Clone(original), luNumbers[T](t, c["b"])
	if c["o"] == "SingularMatrix" {
		var err error
		if c["function"] == "band_lu_solve" {
			err = BandLuFactor(luBand(a, n, kl, ku), n, kl, ku, p)
		} else {
			err = LuSolveTranspose(a, n, p, b)
		}
		luWantError(t, err, "SingularMatrix")
		if err.Error() != (&SingularMatrixError{Column: i}).Error() {
			t.Fatal(err)
		}
		return 0
	}
	luOK(t, LuFactor(a, n, p))
	dense, err := LuDet(a, n, p)
	luOK(t, err)
	switch c["function"] {
	case "lu_det":
		return dense
	case "lu_solve_transpose":
		luOK(t, LuSolveTranspose(a, n, p, b))
		luResidual(t, original, b, luNumbers[T](t, c["b"]), true)
		return b[i]
	default:
		ab := luBand(original, n, kl, ku)
		luOK(t, BandLuFactor(ab, n, kl, ku, p))
		got, err := BandLuDet(ab, n, kl, ku, p)
		luOK(t, err)
		if c["function"] == "band_lu_solve" {
			luOK(t, BandLuSolve(ab, n, kl, ku, p, b))
			luResidual(t, original, b, luNumbers[T](t, c["b"]), false)
			got = b[i]
			a = slices.Clone(original)
			luOK(t, LuFactor(a, n, p))
			y := luNumbers[T](t, c["b"])
			luOK(t, LuSolve(a, n, p, y))
			dense = y[i]
		}
		if math.Abs(float64(got-dense)) > c.num("k")*float64(epsilon[T]())*c.num("scale") {
			t.Fatal("band/dense mismatch")
		}
		return got
	}
}


func luConditionRow[T Float](t *testing.T, c replayCase, a []T, p []int) T {
	t.Helper()
	n := luInt(t, c["n"])
	work := make([]T, 2*n)
	norm := T(c.num("anorm"))
	if c["x"] == "-" {
		if c["o"] == "work" {
			work = nil
		}
		if c["o"] == "pivots" {
			for i := range p {
				p[i] = n
			}
		}
		if c["o"] == "anorm" || c["o"] == "work" || c["o"] == "pivots" {
			_, err := LuRcond1(a, n, p, norm, work)
			luWantError(t, err, "InvalidInput:"+c["o"])
			return 0
		}
	}
	measured, err := MatrixNorm1(a, n)
	luOK(t, err)
	if abs(measured-norm) > 8*epsilon[T]()*norm {
		t.Fatal("matrix norm")
	}
	if slices.ContainsFunc(a, func(v T) bool { return math.Trunc(float64(v)) != float64(v) }) == false && measured != norm { t.Fatal("integer matrix norm") }
 luOK(t, LuFactor(a, n, p))
	got, err := LuRcond1(a, n, p, measured, work)
	luOK(t, err)
	if float64(got)+c.num("k")*float64(epsilon[T]())*c.num("scale") < c.num("x") { t.Fatal("reciprocal bound") }
 c["x"] = "-"
 if strings.HasPrefix(c["case"], "identity") && got != 1 {
		t.Fatal(got)
	}
	return got
}

func TestLuSolveReplays(t *testing.T) {
	luCases[float64](t)
	luCases[float32](t)
	for _, c := range []struct {
		name         string
		rows, errors int
	}{{"band_lu", 414, 2}, {"lu_extras", 84, 2}, {"lu_rcond", 34, 4}} {
		t.Run(c.name, func(t *testing.T) {
			luData[float64](t, c.name, c.rows, c.errors)
			luData[float32](t, c.name, c.rows, c.errors)
		})
	}
}
