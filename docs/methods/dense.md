# Methods: `dense`

Generated sections are written by hand from the code of `src/dense.rs`; the form is in `docs/bibliography/README.md`.

## solve_dense

**What it calculates.** The state at the times `t_out` that the caller chooses.

**Steps in the code.** `t_out` must be nonempty, finite and monotone from `t0`; repeated times are allowed. Leading times equal to `t0` get the initial state exactly; when all equal `t0` no step is taken. Otherwise `solve_with` supplies the accepted steps and `hermite` fills each pending output time that lies in the step. The cubic form has local error `O(h^4)`, also with a fifth-order pair. `y` ends at the last output time.

**Range and errors.** `InvalidInput` for a bad `t_out` or short `y_out` (`y.len() * t_out.len()` values); the errors of `solve_with`.

## solve_integral

**What it calculates.** The state at `t1` and the integral of each component of the state from `t0` to `t1`.

**Steps in the code.** It integrates the cubic Hermite form of each accepted step from `solve_with`, with no extra calls of `f`, and sums the step integrals.

**Range and errors.** The errors of `solve_with`.
