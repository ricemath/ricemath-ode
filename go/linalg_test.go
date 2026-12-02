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
	var value T
	var err error
	switch {
	case f == "lu_rcond1":
		value, err = luCondition(t, c, a, p)
	case strings.HasPrefix(f, "band_"):
		kl, ku := int(c.num("kl")), int(c.num("ku"))
		w, d := 2*kl+ku+1, kl+ku
		ab := make([]T, BandLen(n, kl, ku))
		for i := range ab {
			ab[i] = T(math.NaN())
		}
		for r := range n {
			for col := max(0, r-kl); col < min(n, r+ku+1); col++ {
				ab[col*w+d+r-col] = a[r*n+col]
			}
		}
		err = BandLuFactor(ab, n, kl, ku, p)
		if err == nil && f == "band_lu_det" {
			value, err = BandLuDet(ab, n, kl, ku, p)
		}
		if err == nil && f == "band_lu_solve" {
			err = BandLuSolve(ab, n, kl, ku, p, b)
		}
	default:
		if c["o"] != "SingularMatrix" || f == "lu_solve" {
			err = LuFactor(a, n, p)
		}
		if err == nil {
			switch f {
			case "lu_det":
				value, err = LuDet(a, n, p)
			case "lu_solve_transpose":
				err = LuSolveTranspose(a, n, p, b)
			default:
				err = LuSolve(a, n, p, b)
			}
		}
	}
	if f == "lu_det" || f == "band_lu_det" || f == "lu_rcond1" {
		b = []T{value}
	}
	return replayOutcome[T]{Values: b}, err
}

// Given invalid dimensions or storage, LuFactor reports the first invalid input through errors.As.
func TestLuFactorValidation(t *testing.T) {
	for _, c := range []struct {
		n    int
		a    []float64
		p    []int
		want string
	}{
		{0, nil, nil, "n"}, {-1, nil, nil, "n"}, {maxInt, nil, nil, "a"}, {2, nil, nil, "a"}, {1, []float64{1}, nil, "pivots"},
	} {
		part3Check(t, replayError("InvalidInput:"+c.want, LuFactor(c.a, c.n, c.p)), c)
	}
}

func luCondition[T Float](t *testing.T, c replayCase, a []T, p []int) (T, error) {
	n := len(p)
	var value T
	var err error
	work := make([]T, 2*n)
	if set := map[string]func(){"work": func() { work = nil }, "pivots": func() {
		for i := range p {
			p[i] = n
		}
	}}[c["o"]]; set != nil {
		set()
	}
	if c["x"] != "-" {
		norm, e := MatrixNorm1(a, n)
		part3Check(t, e == nil && abs(norm-T(c.num("anorm"))) <= 8*epsilon[T]()*norm, c, e)
		err = LuFactor(a, n, p)
	}
	if err == nil {
		value, err = LuRcond1(a, n, p, T(c.num("anorm")), work)
	}
	if err == nil {
		part3Check(t, float64(value)+c.num("k")*float64(epsilon[T]())*c.num("scale") >= c.num("x"), c, value)
	}
	return value, err
}
