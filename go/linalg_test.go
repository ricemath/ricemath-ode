package ode

import (
	"errors"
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
		if name != "lu_rcond" {
			c["x"] = "-"
		}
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
		if c["o"] == "SingularMatrix" || c["o"] == "n" || c["o"] == "anorm" || c["o"] == "work" || c["o"] == "pivots" {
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
		var singular *SingularMatrixError
		if !errors.As(err, &singular) || singular.Column != i {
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
		if c["o"] == "n" || c["o"] == "anorm" || c["o"] == "work" || c["o"] == "pivots" {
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
	if !slices.ContainsFunc(a, func(v T) bool { return math.Trunc(float64(v)) != float64(v) }) && measured != norm {
		t.Fatal("integer matrix norm")
	}
	luOK(t, LuFactor(a, n, p))
	got, err := LuRcond1(a, n, p, measured, work)
	luOK(t, err)
	if float64(got)+c.num("k")*float64(epsilon[T]())*c.num("scale") < c.num("x") {
		t.Fatal("reciprocal bound")
	}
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

func TestLuFactorValidation(t *testing.T) {
	a, p, b := []float64{1, 0, 0, 1}, []int{0, 1}, []float64{1, 1}
	for _, c := range []struct {
		n    int
		a    []float64
		p    []int
		want string
	}{
		{0, a, p, "n"}, {-1, a, p, "n"}, {maxInt, nil, nil, "a"}, {2, nil, p, "a"}, {2, a, nil, "pivots"},
	} {
		luWantError(t, LuFactor(c.a, c.n, c.p), "InvalidInput:"+c.want)
	}
	for _, c := range []struct {
		n    int
		a    []float64
		p    []int
		want string
	}{
		{0, a, p, "n"}, {maxInt, a, p, "a"}, {2, a[:1], p, "a"}, {2, a, p[:1], "pivots"}, {1, a, []int{1}, "pivots"}, {1, a, []int{-1}, "pivots"},
	} {
		luWantError(t, LuSolve(c.a, c.n, c.p, b), "InvalidInput:"+c.want)
		luWantError(t, LuSolveTranspose(c.a, c.n, c.p, b), "InvalidInput:"+c.want)
		_, err := LuDet(c.a, c.n, c.p)
		luWantError(t, err, "InvalidInput:"+c.want)
		_, err = LuRcond1(c.a, c.n, c.p, 1, make([]float64, 4))
		luWantError(t, err, "InvalidInput:"+c.want)
		if c.want == "n" || c.want == "a" {
			_, err = MatrixNorm1(c.a, c.n)
			luWantError(t, err, "InvalidInput:"+c.want)
		}
	}
	luWantError(t, LuSolve(a, 2, p, nil), "InvalidInput:b")
	luWantError(t, LuSolveTranspose(a, 2, p, nil), "InvalidInput:b")
	// Invalid pivots take precedence over the short right-hand side and leave it unchanged.
	luWantError(t, LuSolve(a, 2, []int{2, 1}, b[:1]), "InvalidInput:pivots")
	if !slices.Equal(b, []float64{1, 1}) {
		t.Fatal(b)
	}
	err := LuFactor([]float64{1, 0, 2, 0}, 2, p)
	luWantError(t, err, "SingularMatrix")
	var singular *SingularMatrixError
	if !errors.As(err, &singular) || singular.Column != 1 {
		t.Fatal(err)
	}
}

func TestBandLenAndBandLuValidation(t *testing.T) {
	for _, c := range []struct{ n, kl, ku, want int }{{5, 2, 1, 30}, {0, 2, 1, 0}, {maxInt, 1, 1, maxInt}, {2, maxInt, 0, maxInt}, {0, maxInt, maxInt, 0}, {1, 0, maxInt, maxInt}, {1, -1, 0, maxInt}} {
		if got := BandLen(c.n, c.kl, c.ku); got != c.want {
			t.Fatal(c, got)
		}
	}
	ab, b, p := []float64{1, 1, 1, 1, 1, 1, 1, 1}, []float64{1, 1}, []int{0, 1}
	for _, c := range []struct {
		n, kl, ku int
		a         []float64
		p         []int
		b         []float64
		want      string
	}{
		{0, 1, 1, ab, p, b, "n"}, {2, 1, 1, ab[:7], p, b, "ab"}, {2, maxInt, 0, ab, p, b, "ab"}, {2, 1, 1, ab, p[:1], b, "pivots"},
	} {
		luWantError(t, BandLuFactor(c.a, c.n, c.kl, c.ku, c.p), "InvalidInput:"+c.want)
		luWantError(t, BandLuSolve(c.a, c.n, c.kl, c.ku, c.p, c.b), "InvalidInput:"+c.want)
		_, err := BandLuDet(c.a, c.n, c.kl, c.ku, c.p)
		luWantError(t, err, "InvalidInput:"+c.want)
	}
	for _, c := range []struct {
		kl   int
		p    []int
		b    []float64
		want string
	}{
		{1, []int{0, 0}, b, "pivots"}, {0, []int{1, 1}, b, "pivots"}, {1, []int{-1, 1}, b, "pivots"}, {1, p, b[:1], "b"},
	} {
		luWantError(t, BandLuSolve(ab, 2, c.kl, 1, c.p, c.b), "InvalidInput:"+c.want)
		if c.want == "pivots" {
			_, err := BandLuDet(ab, 2, c.kl, 1, c.p)
			luWantError(t, err, "InvalidInput:pivots")
		}
	}
	if !slices.Equal(b, []float64{1, 1}) {
		t.Fatal(b)
	}
}

func luProperties[T Float](t *testing.T) {
	t.Helper()
	a, b, p := []T{1, 0, 0, 1}, []T{2, -1}, []int{0, 0}
	luOK(t, LuFactor(a, 2, p))
	luOK(t, LuSolve(a, 2, p, b))
	if !slices.Equal(b, []T{2, -1}) {
		t.Fatal(b)
	}
	original, rhs := []T{2, 1, 1, 4, -6, 0, -2, 7, 2}, []T{5, -2, 9}
	a, b, p = slices.Clone(original), slices.Clone(rhs), make([]int, 3)
	luOK(t, LuFactor(a, 3, p))
	luOK(t, LuSolve(a, 3, p, b))
	luResidual(t, original, b, rhs, false)
	if !slices.Equal(p, []int{1, 1, 2}) {
		t.Fatal(p)
	}
	ab, b, p := []T{2, -0.5, 3}, []T{1, 5, 7}, make([]int, 3)
	luOK(t, BandLuFactor(ab, 3, 0, 0, p))
	luOK(t, BandLuSolve(ab, 3, 0, 0, p, b))
	if !slices.Equal(b, []T{T(1) / 2, T(5) / -0.5, T(7) / 3}) || !slices.Equal(p, []int{0, 1, 2}) {
		t.Fatal(b, p)
	}
	ab = make([]T, 56)
	ab[19], ab[45], ab[46] = 2, 1, 3
	b, p = []T{1, 5}, make([]int, 2)
	luOK(t, BandLuFactor(ab, 2, 9, 9, p))
	luOK(t, BandLuSolve(ab, 2, 9, 9, p, b))
	if !slices.Equal(b, []T{1, 1}) {
		t.Fatal(b)
	}
}

func TestLuFactorProperties(t *testing.T) { luProperties[float64](t); luProperties[float32](t) }

func TestLuDetAndLuRcond1TrailingStorage(t *testing.T) {
	a, p, b, work := []float64{2, 99}, []int{0, maxInt}, []float64{4, 99}, []float64{0, 0, 99}
	det, err := LuDet(a, 1, p)
	luOK(t, err)
	band, err := BandLuDet(a, 1, 0, 0, p)
	luOK(t, err)
	norm, err := MatrixNorm1(a, 1)
	luOK(t, err)
	cond, err := LuRcond1(a, 1, p, 2, work)
	luOK(t, err)
	luOK(t, LuSolveTranspose(a, 1, p, b))
	if det != 2 || band != 2 || norm != 2 || cond != 1 || work[2] != 99 || !slices.Equal(b, []float64{2, 99}) {
		t.Fatal(det, band, norm, cond, b, work)
	}
	for _, norm := range []float64{math.NaN(), math.Inf(1), -1} {
		_, err = LuRcond1(a, 1, p, norm, work)
		luWantError(t, err, "InvalidInput:anorm")
	}
	_, err = LuRcond1(a, 1, p, 1, work[:1])
	luWantError(t, err, "InvalidInput:work")
	cond, err = LuRcond1(a, 1, p, 0, work)
	luOK(t, err)
	if cond != 0 {
		t.Fatal(cond)
	}
	_, err = LuRcond1([]float64{0}, 1, p, 1, work)
	luWantError(t, err, "SingularMatrix")
	det, err = LuDet([]float64{0}, 1, p)
	luOK(t, err)
	band, err = BandLuDet([]float64{0}, 1, 0, 0, p)
	luOK(t, err)
	if det != 0 || band != 0 {
		t.Fatal(det, band)
	}
	a, p = []float64{2, 1, 4, 3, 99}, []int{0, 0, maxInt}
	luOK(t, LuFactor(a, 2, p))
	for _, rhs := range [][]float64{{3, 7, 99}, {6, 14, 99}} {
		b = slices.Clone(rhs)
		luOK(t, LuSolve(a, 2, p, b))
		luResidual(t, []float64{2, 1, 4, 3}, b[:2], rhs[:2], false)
		if a[4] != 99 || p[2] != maxInt || b[2] != 99 {
			t.Fatal(a, p, b)
		}
	}
}
