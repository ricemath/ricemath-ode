package ode

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

// Given default options, when validated, then both precisions accept them.
func TestOptionsValidate(t *testing.T) {
	good := Options[float64]{Rtol: 1e-3, Atol: 1e-6, MaxStep: math.Inf(1), MaxSteps: 100000}
	if err := good.Validate(); err != nil {
		t.Fatal(err)
	}
	if err := (Options[float32]{Rtol: 1e-3, Atol: 1e-6, MaxStep: float32(math.Inf(1)), MaxSteps: 100000}).Validate(); err != nil {
		t.Fatal(err)
	}
	for _, tc := range []struct {
		name, reason string
		change       func(*Options[float64])
	}{
		{"rtol", "must be finite and at least 0", func(o *Options[float64]) { o.Rtol = -1; o.Atol = math.NaN() }},
		{"atol", "must be finite and at least 0", func(o *Options[float64]) { o.Atol = math.NaN() }},
		{"atol", "rtol + atol must be greater than 0", func(o *Options[float64]) { o.Rtol = 0; o.Atol = 0 }},
		{"first_step", "must be finite and at least 0", func(o *Options[float64]) { o.FirstStep = math.Inf(1); o.MaxStep = 0 }},
		{"max_step", "must be greater than 0", func(o *Options[float64]) { o.MaxStep = 0; o.MaxSteps = 0 }},
		{"max_steps", "must be at least 1", func(o *Options[float64]) { o.MaxSteps = 0 }},
	} {
		o := good
		tc.change(&o)
		var got *InvalidInputError
		if err := o.Validate(); !errors.As(err, &got) || got.Name != tc.name || got.Reason != tc.reason || !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("%s: %v", tc.name, err)
		}
	}
}

// Given the generated tables, when the pairs take one step, then O and X bounds hold.
func TestOptionsReplay(t *testing.T) {
	replayOptions[float64](t, "cases.tsv")
	replayOptions[float32](t, "cases_f32.tsv")
}

func replayOptions[T Float](t *testing.T, file string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	counts := map[string]int{}
	for _, row := range table.Rows {
		get := func(name string) string { return row[table.Col(name)] }
		tab, ok := map[string]tableau{"cash_karp": cashKarp, "dopri5": dopri5, "rkf45": rkf45}[get("method")]
		if !ok || get("function") != "step" {
			continue
		}
		num := func(name string) float64 {
			v, present, e := fixture.Float(get(name))
			if e != nil || !present {
				t.Fatalf("%s: %v", name, e)
			}
			return v
		}
		start, h := fromF64[T](num("t0")), fromF64[T](num("t1"))-fromF64[T](num("t0"))
		y := optionProblem[T](get("problem"))
		out, estimate := optionStep(tab, get("problem"), start, h, y)
		values := out
		if get("variant") == "err" {
			values = estimate
		}
		got := float64(values[int(num("index"))])
		oracle := num("o")
		bound := num("k") * float64(epsilon[T]()) * num("scale")
		if math.IsNaN(got) || math.Abs(got-oracle) > bound {
			t.Fatalf("%s %s %s: got %g want %g bound %g", file, get("method"), get("problem"), got, oracle, bound)
		}
		if x, present, e := fixture.Float(get("x")); e != nil || (present && math.Abs(got-x) > bound+math.Abs(x-oracle)) {
			t.Fatalf("route X: %v", e)
		}
		counts[get("method")]++
	}
	for _, method := range []string{"cash_karp", "dopri5", "rkf45"} {
		if counts[method] != 88 {
			t.Fatalf("%s rows: %d", method, counts[method])
		}
	}
	t.Logf("%s replay: %v, routes O/X", file, counts)
}

func optionProblem[T Float](name string) []T {
	switch name {
	case "decay", "gaussian":
		return []T{1}
	case "oscillator":
		return []T{1, 0}
	case "logistic":
		return []T{fromF64[T](0.1)}
	case "kepler":
		return []T{0.5, 0, 0, fromF64[T](math.Sqrt(3))}
	case "stiff_linear":
		return []T{2, 0}
	default:
		return []T{0}
	}
}

func optionRHS[T Float](name string, time T, y, dy []T) {
	switch name {
	case "decay":
		dy[0] = -y[0]
	case "oscillator":
		dy[0], dy[1] = y[1], -y[0]
	case "logistic":
		dy[0] = y[0] * (1 - y[0])
	case "gaussian":
		dy[0] = -(2 * time) * y[0]
	case "kepler":
		r2 := T(y[0]*y[0]) + T(y[1]*y[1])
		r3 := r2 * sqrt(r2)
		dy[0], dy[1], dy[2], dy[3] = y[2], y[3], -y[0]/r3, -y[1]/r3
	case "stiff_linear":
		dy[0], dy[1] = T(-501*y[0])+T(500*y[1]), T(500*y[0])+T(-501*y[1])
	case "prothero_robinson":
		dy[0] = T(-10000*(y[0]-sin(time))) + cos(time)
	}
}

func optionStep[T Float](tab tableau, problem string, time, h T, y []T) ([]T, []T) {
	n := len(y)
	k := make([]T, tab.stages*n)
	out, estimate := make([]T, n), make([]T, n)
	optionRHS(problem, time, y, k[:n])
	combine := func(weights []float64, stages int, dst []T) {
		clear(dst)
		for j, w := range weights[:stages] {
			for m := range dst {
				dst[m] = T(fromF64[T](w)*k[j*n+m]) + dst[m]
			}
		}
	}
	for i := 1; i < tab.stages; i++ {
		combine(tab.a[i][:], i, out)
		for m := range out {
			out[m] = T(h*out[m]) + y[m]
		}
		optionRHS(problem, T(fromF64[T](tab.c[i])*h)+time, out, k[i*n:(i+1)*n])
	}
	combine(tab.b[:], tab.stages, out)
	combine(tab.e[:], tab.stages, estimate)
	for m := range out {
		out[m] = T(h*out[m]) + y[m]
		estimate[m] = h * estimate[m]
	}
	return out, estimate
}

// Given IEEE edge cases, when helpers run, then Rust comparison and check rules hold.
func TestOptionsFloatHelpers(t *testing.T) {
	type real32 float32
	if !is32[real32]() || is32[float64]() || epsilon[real32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("precision")
	}
	if fromF64[real32](0.1) != real32(0.1) || fromU32[real32](16777217) != 16777216 || toF64(real32(0.5)) != 0.5 || fromLen[float64](7) != 7 {
		t.Fatal("conversion")
	}
	nan, negzero := math.NaN(), math.Copysign(0, -1)
	if fmin(nan, 1) != 1 || fmax(nan, 1) != 1 || !isNaN(fmin(1, nan)) || !isNaN(fmax(1, nan)) || !math.Signbit(fmin(0, negzero)) || !math.Signbit(fmax(0, negzero)) {
		t.Fatal("comparison")
	}
	if math.Signbit(abs(negzero)) || abs(float32(-2.5)) != 2.5 || sqrt(float32(9)) != 3 || powf(2.0, 10) != 1024 || exp(float32(0)) != 1 || sin(0.0) != 0 || cos(float32(0)) != 1 {
		t.Fatal("math wrappers")
	}
	for _, err := range []error{checkFinite("t1", nan), checkState([]float32{}), checkState([]float64{1, math.Inf(1)}), checkLen("work", []int{0}, 2)} {
		if !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
	}
	if checkFinite("t", 1.0) != nil || checkState([]float64{1, 2}) != nil || checkLen("work", []int{1}, 1) != nil {
		t.Fatal("valid checks")
	}
}

// Given each tableau, when its weights are summed, then consistency and local orders hold.
func TestOptionsTableaux(t *testing.T) {
	for _, tab := range []tableau{cashKarp, dopri5, rkf45} {
		if tab.order != 5 || tab.errorOrder != 4 || tab.fsal != (tab.stages == 7) {
			t.Fatal("metadata")
		}
		var b, e float64
		for i := range tab.stages {
			var sum float64
			for j, a := range tab.a[i] {
				sum += a
				if j >= i && a != 0 {
					t.Fatal("not explicit")
				}
			}
			if math.Abs(sum-tab.c[i]) > 1e-15 {
				t.Fatal("stage node")
			}
			b += tab.b[i]
			e += tab.e[i]
		}
		if math.Abs(b-1) > 1e-15 || math.Abs(e) > 1e-15 || (tab.fsal && tab.a[6] != tab.b) {
			t.Fatal("weights")
		}
		y1, e1 := optionStep(tab, "decay", 0.0, 0.1, []float64{1})
		y2, e2 := optionStep(tab, "decay", 0.0, 0.05, []float64{1})
		if math.Abs(math.Log2(math.Abs((y1[0]-math.Exp(-0.1))/(y2[0]-math.Exp(-0.05))))-6) > 0.3 || math.Abs(math.Log2(math.Abs(e1[0]/e2[0]))-5) > 0.3 {
			t.Fatal("local order")
		}
	}
}
