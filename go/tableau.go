package ode

// Tableau holds dimensionless explicit Runge-Kutta coefficients A, B, E = B-Bhat, C,
// solution/error orders and the FSAL flag. Construction performs no validation.
// Coefficients remain float64, as in Rust, and are rounded to T when used.
type Tableau[T Float] struct {
	Name              string
	A                 [][]float64
	B, E, C           []float64
	Order, ErrorOrder uint32
	Fsal              bool
}

// NewTableau stores coefficients and orders without checks or errors; all are dimensionless.
func NewTableau[T Float](name string, a [][]float64, b, e, c []float64, order, errorOrder uint32, fsal bool) Tableau[T] {
	return Tableau[T]{name, a, b, e, c, order, errorOrder, fsal}
}

// Stages returns the count len(B), in stages; it returns no errors.
func (t Tableau[T]) Stages() int { return len(t.B) }

// StepOrder returns min(Order, ErrorOrder), dimensionless; zero means no estimate. No errors.
func (t Tableau[T]) StepOrder() uint32 { return min(t.Order, t.ErrorOrder) }
