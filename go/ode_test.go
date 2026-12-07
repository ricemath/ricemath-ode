package ode

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ode-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
}

func checkError[E error](t *testing.T, value E, sentinel error, text string) {
	t.Helper()
	wrapped := fmt.Errorf("wrapped: %w", value)
	for _, target := range []error{ErrInvalidInput, ErrStepSizeTooSmall, ErrTooManySteps, ErrNonFiniteValue, ErrSingularMatrix, errors.New("unrelated")} {
		if errors.Is(wrapped, target) != errors.Is(target, sentinel) {
			t.Fatalf("Is(%v, %v)", wrapped, target)
		}
	}
	var got E
	if !errors.As(wrapped, &got) || !reflect.DeepEqual(got, value) {
		t.Fatalf("As lost fields: %v", wrapped)
	}
	if value.Error() != text {
		t.Fatalf("got %q, want %q", value.Error(), text)
	}
}

func TestErrors(t *testing.T) {
	checkError(t, &InvalidInputError{Name: "t1", Reason: "x"}, ErrInvalidInput, "invalid input t1: x")
	checkError(t, &StepSizeTooSmallError[float64]{T: 1, H: 0.5}, ErrStepSizeTooSmall, "step size 0.5 too small at t = 1")
	checkError(t, &TooManyStepsError[float64]{T: 2}, ErrTooManySteps, "too many steps, stopped at t = 2")
	checkError(t, &NonFiniteValueError[float32]{T: 0}, ErrNonFiniteValue, "non-finite value of f at t = 0")
	checkError(t, &SingularMatrixError{Column: 3}, ErrSingularMatrix, "singular matrix at column 3")
	checkError(t, &StepSizeTooSmallError[float32]{T: 1.1, H: 0.1}, ErrStepSizeTooSmall, "step size 0.1 too small at t = 1.1")
	checkError(t, &TooManyStepsError[float32]{T: 1.1}, ErrTooManySteps, "too many steps, stopped at t = 1.1")
	checkError(t, &NonFiniteValueError[float64]{T: 1e-8}, ErrNonFiniteValue, "non-finite value of f at t = 0.00000001")
}

func TestNumberText(t *testing.T) {
	type real32 float32
	for _, tc := range []struct {
		value float64
		text  string
	}{
		{math.Inf(1), "inf"}, {math.Inf(-1), "-inf"}, {math.NaN(), "NaN"}, {math.Copysign(0, -1), "-0"},
	} {
		for _, got := range []string{(&NonFiniteValueError[float64]{T: tc.value}).Error(), (&NonFiniteValueError[real32]{T: real32(tc.value)}).Error()} {
			if got != "non-finite value of f at t = "+tc.text {
				t.Fatal(got)
			}
		}
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Fields("function method problem variant t0 t1 rtol atol extra index error o o_dec unit scale k x steps")
	for name, count := range map[string]int{"cases.tsv": 1559, "cases_f32.tsv": 1503} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != count || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("bad table %s", name)
		}
		for i, name := range columns {
			if table.Col(name) != i {
				t.Fatal(name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

func TestFixtureMalformed(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("accepted wrong field count")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"nan", "inf", "-inf", "1.25", "-"} {
		value, ok, err := fixture.Float(field)
		if err != nil || ok != (field != "-") {
			t.Fatalf("Float(%q): %v", field, err)
		}
		if field == "nan" && !math.IsNaN(value) {
			t.Fatal("not NaN")
		}
		if strings.Contains(field, "inf") && !math.IsInf(value, map[string]int{"inf": 1, "-inf": -1}[field]) {
			t.Fatal("not infinity")
		}
		if field == "1.25" && value != 1.25 {
			t.Fatal(value)
		}
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("accepted bad float")
	}
	values, err := fixture.Floats("1.25;-2", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2}) {
		t.Fatalf("list: %v %v", values, err)
	}
	if values, err := fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	if _, err := fixture.Floats("bad", ","); err == nil {
		t.Fatal("accepted bad list")
	}
}

func TestFixtureSyntax(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	if err := os.WriteFile(path, []byte("# comment\r\na\tb\r\n# middle\r\nx\t"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(table.Columns, []string{"a", "b"}) || !reflect.DeepEqual(table.Rows, [][]string{{"x", ""}}) {
		t.Fatal(table)
	}
}
