package ode

// EventOptions pairs solve tolerances with dimensionless Direction (-1 falling, 0 either, 1 rising); SolveEventDir validates it.
type EventOptions[T Float] struct {
	Solve     *Options[T] // Solve supplies state tolerances and time step limits.
	Direction int8        // Direction is -1 falling, 0 either, or 1 rising, in integration order.
}

// NewEventOptions keeps solve and sets Direction=0 (either crossing); no errors or unit conversions.
func NewEventOptions[T Float](solve *Options[T]) EventOptions[T] {
	return EventOptions[T]{Solve: solve}
}

// WithDirection stores dimensionless direction -1, 0 or 1; SolveEventDir rejects other values.
func (o EventOptions[T]) WithDirection(direction int8) EventOptions[T] {
	o.Direction = direction
	return o
}

func eventInStep[T Float](s *Accepted[T], g func(T, []T) T, start, end T, state []T) (T, bool) {
	if start*end > 0 || start == 0 {
		return 0, false
	}
	if end == 0 {
		copy(state, s.Y1)
		return s.T1, true
	}
	left, right, value := s.T0, s.T1, start
	for range 200 {
		mid := left + (right-left)/2
		if mid == left || mid == right {
			break
		}
		Hermite(s, mid, state)
		atMid := g(mid, state)
		if (atMid < 0) == (value < 0) {
			left = mid
			value = atMid
		} else {
			right = mid
		}
	}
	Hermite(s, left, state)
	return left, true
}

// SolveEvent integrates y′=f(t,y) to a sign change on (t0,t1] by cubic Hermite bisection; t has time units, y state units.
// InvalidInputError checks t0, t1, y, options and WorkLen+n work; SolveWith errors propagate. A starting zero is ignored.
func SolveEvent[T Float](tab *Tableau[T], f func(T, []T, []T), g func(T, []T) T, t0, t1 T, y []T, o *Options[T], work []T) (Event[T], error) {
	return SolveEventDir(tab, f, g, t0, t1, y, &EventOptions[T]{Solve: o}, work)
}

// SolveEventDir applies direction 1: ga<0<=gb, -1: ga>0>=gb, 0: either,
// in integration order. Units/errors match SolveEvent; invalid direction precedes all checks and callbacks.
func SolveEventDir[T Float](tab *Tableau[T], f func(T, []T, []T), g func(T, []T) T, t0, t1 T, y []T, eo *EventOptions[T], work []T) (Event[T], error) {
	direction := eo.Direction
	if direction < -1 || direction > 1 {
		return Event[T]{}, &InvalidInputError{Name: "direction", Reason: "must be -1, 0 or 1"}
	}
	n, required := len(y), WorkLen(tab.Stages(), len(y))
	required += min(n, int(^uint(0)>>1)-required)
	if e := firstError(checkFinite("t0", t0), checkFinite("t1", t1), checkState(y), eo.Solve.Validate(), checkLen("work", work, required)); e != nil {
		return Event[T]{}, e
	}
	previous, bufferAt := g(t0, y), len(work)-n
	buffer := work[bufferAt:]
	found, at := false, t1
	stats, e := SolveWith(tab, f, t0, t1, y, eo.Solve, work[:bufferAt], func(s *Accepted[T]) bool {
		end, start := g(s.T1, s.Y1), previous
		previous = end
		crossing := direction == 0 || direction == 1 && start < 0 && end >= 0 || direction == -1 && start > 0 && end <= 0
		if crossing {
			at, found = eventInStep(s, g, start, end, buffer)
		} else {
			found = false
		}
		return found
	})
	if e != nil {
		return Event[T]{}, e
	}
	if found {
		copy(y, buffer)
	} else {
		at = t1
	}
	return NewEvent(found, at, stats), nil
}
