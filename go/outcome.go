package ode

// Stats counts steps = accepted + rejected and function/Jacobian calls; units are counts, with no errors.
type (
	Stats struct{ Steps, Accepted, Rejected, Evaluations, Jacobians uint32 }
	// Accepted holds Hermite endpoints: T0/T1 in time, Y0/Y1 in state, F0/F1 in state/time units. No errors.
	Accepted[T Float] struct {
		T0, T1         T
		Y0, Y1, F0, F1 []T
	}
)

// Event records a sign change, its time T (or the final time) and counters; no validation errors.
type Event[T Float] struct {
	Found bool
	T     T
	Stats Stats
}

// NewEvent stores found, t and stats unchanged; t has time units. It returns no errors.
func NewEvent[T Float](found bool, t T, stats Stats) Event[T] { return Event[T]{found, t, stats} }
