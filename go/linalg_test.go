package ode

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

func TestLuSolveReplays(t *testing.T) { luReplay[float64](t); luReplay[float32](t) }
func luReplay[T Float](t *testing.T) {
	r := replay(t, "lu_solve", "-", func(c replayCase) (replayOutcome[T], error) {
		fields := strings.Split(c["extra"], ";")
		c["n"], c["A"], c["b"] = fields[0], fields[1], fields[2]
		return luRow[T](t, c)
	})
	part3Check(t, r.Rows == 17 && r.ErrorRows == 2, r)
	t.Logf("cases f32=%v: %+v", is32[T](), r)
	for name, count := range map[string]int{"band_lu": 414, "lu_extras": 84, "lu_rcond": 34} {
		suffix := ""
		if is32[T]() {
			suffix = "_f32"
		}
		table, e := fixture.Read("../tests/data/" + name + suffix + ".tsv")
		part3Check(t, e == nil, e)
		report, failures := replayReport{}, replayFailures{}
		for _, row := range table.Rows {
			c := replayCase{"i": "0"}
			for i, key := range table.Columns {
				c[key] = row[i]
			}
			out, e := luRow[T](t, c)
			report.Rows++
			if e != nil {
				want := "InvalidInput:" + c["o"]
				if c["o"] == "SingularMatrix" {
					want = c["o"]
				}
				part3Check(t, replayError(want, e), c, e)
				report.ErrorRows++
				continue
			}
			if name == "lu_rcond" {
				part3Check(t, float64(out.Values[0])+c.num("k")*float64(epsilon[T]())*c.num("scale") >= c.num("x"), c, out)
			}
			c["unit"], c["steps"], c["x"] = "eps", "-", "-"
			replayValue(&report, c, out.Values[int(c.num("i"))], nil, name+" "+c["case"]+c["name"], &failures)
		}
		part3Check(t, report.Rows == count && report.ErrorRows == map[string]int{"band_lu": 2, "lu_extras": 2, "lu_rcond": 4}[name] && len(failures) == 0, report, failures)
		t.Logf("%s f32=%v: %+v", name, is32[T](), report)
	}
}

func luList[T Float](s string) []T { return replayList[T](replayCase{"extra": s}) }
func luRow[T Float](t *testing.T, c replayCase) (replayOutcome[T], error) {
	n := int(c.num("n"))
	a, b, p := luList[T](c["A"]), luList[T](c["b"]), make([]int, n)
	f := c["function"]
	if f == "lu_rcond1" {
		v, e := luCondition(t, c, a, p)
		return replayOutcome[T]{Values: []T{v}}, e
	}
	factor := func() error { return LuFactor(a, n, p) }
	solve := func() error { return LuSolve(a, n, p, b) }
	det := func() (T, error) { return LuDet(a, n, p) }
	if f == "lu_solve_transpose" {
		solve = func() error { return LuSolveTranspose(a, n, p, b) }
	}
	if strings.HasPrefix(f, "band_") {
		kl, ku := int(c.num("kl")), int(c.num("ku"))
		w, d, original := 2*kl+ku+1, kl+ku, a
		a = make([]T, BandLen(n, kl, ku))
		for i := range a {
			a[i] = T(math.NaN())
		}
		for r := range n {
			for col := max(0, r-kl); col < min(n, r+ku+1); col++ {
				a[col*w+d+r-col] = original[r*n+col]
			}
		}
		factor = func() error { return BandLuFactor(a, n, kl, ku, p) }
		solve = func() error { return BandLuSolve(a, n, kl, ku, p, b) }
		det = func() (T, error) { return BandLuDet(a, n, kl, ku, p) }
	}
	var err error
	if c["o"] != "SingularMatrix" || f != "lu_solve_transpose" {
		err = factor()
	}
	if err == nil {
		if strings.HasSuffix(f, "_det") {
			v, e := det()
			return replayOutcome[T]{Values: []T{v}}, e
		}
		err = solve()
	}
	return replayOutcome[T]{Values: b}, err
}

// Given invalid dimensions or storage, LuFactor reports the first invalid input through errors.As.
func TestLuFactorValidation(t *testing.T) {
	for _, c := range []struct {
		err  error
		want string
	}{
		{LuFactor[float64](nil, 0, nil), "n"},
		{LuFactor[float64](nil, -1, nil), "n"},
		{LuFactor[float64](nil, maxInt, nil), "a"},
		{LuFactor[float64](nil, 2, nil), "a"},
		{LuFactor([]float64{1}, 1, nil), "pivots"},
	} {
		part3Check(t, replayError("InvalidInput:"+c.want, c.err), c)
	}
}

func luCondition[T Float](t *testing.T, c replayCase, a []T, p []int) (T, error) {
	n, work := len(p), make([]T, 2*len(p))
	if c["o"] == "work" {
		work = nil
	}
	if c["o"] == "pivots" {
		p[0] = n
	}
	if c["x"] != "-" {
		norm, e := MatrixNorm1(a, n)
		part3Check(t, e == nil && abs(norm-T(c.num("anorm"))) <= 8*epsilon[T]()*norm, c, e)
		part3Check(t, LuFactor(a, n, p) == nil, c)
	}
	return LuRcond1(a, n, p, T(c.num("anorm")), work)
}
