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
 if err := good.Validate(); err != nil { t.Fatal(err) }
 if err := (Options[float32]{Rtol: 1e-3, Atol: 1e-6, MaxStep: float32(math.Inf(1)), MaxSteps: 100000}).Validate(); err != nil { t.Fatal(err) }
 for _, tc := range []struct { name, reason string; change func(*Options[float64]) }{
 {"rtol", "must be finite and at least 0", func(o *Options[float64]) { o.Rtol = -1; o.Atol = math.NaN() }},
 {"atol", "must be finite and at least 0", func(o *Options[float64]) { o.Atol = math.NaN() }},
 {"atol", "rtol + atol must be greater than 0", func(o *Options[float64]) { o.Rtol = 0; o.Atol = 0 }},
 {"first_step", "must be finite and at least 0", func(o *Options[float64]) { o.FirstStep = math.Inf(1); o.MaxStep = 0 }},
 {"max_step", "must be greater than 0", func(o *Options[float64]) { o.MaxStep = 0; o.MaxSteps = 0 }},
 {"max_steps", "must be at least 1", func(o *Options[float64]) { o.MaxSteps = 0 }},
 } {
 o := good; tc.change(&o)
 var got *InvalidInputError
 if err := o.Validate(); !errors.As(err, &got) || got.Name != tc.name || got.Reason != tc.reason || !errors.Is(err, ErrInvalidInput) { t.Fatalf("%s: %v", tc.name, err) }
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
 if err != nil { t.Fatal(err) }
 counts := map[string]int{}
 for _, row := range table.Rows {
 get := func(name string) string { return row[table.Col(name)] }
 tab, ok := map[string]tableau{"cash_karp": cashKarp, "dopri5": dopri5, "rkf45": rkf45}[get("method")]
 if !ok || get("function") != "step" { continue }
 num := func(name string) float64 { v, present, e := fixture.Float(get(name)); if e != nil || !present { t.Fatalf("%s: %v", name, e) }; return v }
 start, h := fromF64[T](num("t0")), fromF64[T](num("t1")) - fromF64[T](num("t0"))
 y := optionProblem[T](get("problem"))
 out, estimate := optionStep(tab, get("problem"), start, h, y)
 values := out; if get("variant") == "err" { values = estimate }
 got := float64(values[int(num("index"))]); oracle := num("o")
 bound := num("k") * float64(epsilon[T]()) * num("scale")
 if math.IsNaN(got) || math.Abs(got-oracle) > bound { t.Fatalf("%s %s %s: got %g want %g bound %g", file, get("method"), get("problem"), got, oracle, bound) }
 if x, present, e := fixture.Float(get("x")); e != nil || (present && math.Abs(got-x) > bound+math.Abs(x-oracle)) { t.Fatalf("route X: %v", e) }
 counts[get("method")]++
 }
 for _, method := range []string{"cash_karp", "dopri5", "rkf45"} { if counts[method] != 88 { t.Fatalf("%s rows: %d", method, counts[method]) } }
 t.Logf("%s replay: %v, routes O/X", file, counts)
}
