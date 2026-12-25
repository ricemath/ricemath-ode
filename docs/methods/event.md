# Methods: `event`

Generated sections are written by hand from the code of `src/event.rs`; the form is in `docs/bibliography/README.md`.

## EventOptions::new

**What it calculates.** Builds the options of `solve_event_dir` from the solver `Options`.

**Definition.** `EventOptions::new(o) = { solve: &o, direction: 0 }`; direction 0 means a crossing in either direction.

**Steps in the code.** A `const` struct build; it checks nothing.

**Range and errors.** None; `solve_event_dir` checks the `Options`.

## EventOptions::with_direction

**What it calculates.** Sets the crossing direction of an `EventOptions`.

**Definition.** `with_direction(d)` returns the value with `direction = d`. `1` accepts `ga < 0 <= gb`, `-1` accepts `ga > 0 >= gb`, `0` accepts both (see `solve_event_dir`).

**Steps in the code.** It stores `d` and returns the value; it checks nothing here.

**Range and errors.** None here; the direction is validated when solving.

## solve_event

**What it calculates.** The first time in `(t0, t1]` at which `g(t, y)` changes sign, and the state there.

**Steps in the code.** `solve_with` supplies accepted steps; `ga` is `g` at the start of the step (for the first step `g(t0, y0)`) and `gb` at its end. There is no event when `ga * gb > 0` or `ga == 0` (a zero at `t0` is no event). When `gb == 0` the event is the end of the step. Else bisection of `g(t, hermite(t))` on the step: at most 200 rounds of `mid = lo + (hi - lo) / 2`, stop when `mid` equals `lo` or `hi`; the test `(gm < 0) == (glo < 0)` moves `lo` to `mid`, else `hi` moves. The time is the left end; the state is the cubic `hermite` value there. With no event `y` is `y(t1)`.

**Range and errors.** `work` needs `work_len(S, n) + n` values; the errors of `solve_with`.

## solve_event_dir

**What it calculates.** The same as `solve_event`, for crossings in one direction only.

**Steps in the code.** Direction `1` needs `ga < 0 <= gb`, `-1` needs `ga > 0 >= gb`, `0` is `solve_event`. The direction follows the order of integration, also for a backward run. Bisection, state and work memory are as in `solve_event`.

**Range and errors.** The direction is validated when solving; the errors of `solve_event`.
