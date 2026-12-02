//go:build cgo

package odecgo

import (
	"testing"

	ode "github.com/ricemath/ricemath-ode-rust/go"
)

// Given the C work-length entry point, when called, then it agrees with Go.
func TestWorkLen(t *testing.T) {
	if Rosenbrock23WorkLen(2) != ode.Rosenbrock23WorkLen(2) {
		t.Fatal("work length")
	}
}
