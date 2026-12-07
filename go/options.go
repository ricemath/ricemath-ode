package ode

// Options controls RMS(err_i/(Atol+Rtol*max(abs(y0_i),abs(y1_i)))).
// Validate returns InvalidInputError; set tolerances and limits explicitly.
type Options[T Float] struct {
	// Rtol is a dimensionless relative tolerance, finite and nonnegative.
	Rtol T
	// Atol has state units, is finite and nonnegative; Rtol+Atol must be positive.
	Atol T
	// FirstStep has time units; finite and nonnegative, with zero selecting automatic sizing.
	FirstStep T
	// MaxStep has time units and must be positive; positive infinity is allowed.
	MaxStep T
	// MaxSteps bounds accepted plus rejected steps and must be at least one.
	MaxSteps uint32
}

// Validate checks Rtol, Atol, their sum, FirstStep, MaxStep, then MaxSteps.
// It returns an InvalidInputError naming the first invalid field; a zero sum names atol.
// Atol has state units, Rtol is dimensionless, and step limits have time units.
func (o Options[T]) Validate() error {
	for _, field := range []struct {
		name  string
		value T
	}{{"rtol", o.Rtol}, {"atol", o.Atol}} {
		if !isFinite(field.value) || field.value < 0 {
			return &InvalidInputError{Name: field.name, Reason: "must be finite and at least 0"}
		}
	}
	if o.Rtol+o.Atol <= 0 {
		return &InvalidInputError{Name: "atol", Reason: "rtol + atol must be greater than 0"}
	}
	if !isFinite(o.FirstStep) || o.FirstStep < 0 {
		return &InvalidInputError{Name: "first_step", Reason: "must be finite and at least 0"}
	}
	if isNaN(o.MaxStep) || o.MaxStep <= 0 {
		return &InvalidInputError{Name: "max_step", Reason: "must be greater than 0"}
	}
	if o.MaxSteps == 0 {
		return &InvalidInputError{Name: "max_steps", Reason: "must be at least 1"}
	}
	return nil
}
