# Factor and solve a linear system with LU

Solve a square linear system `Ax = b` with Doolittle LU factorization and partial pivoting using `lu_factor` and `lu_solve`, in units set by the equations.
Factor once, then reuse the factors for different right-hand sides.

## Factor a row-major matrix and solve for x

This dimensionless example is the [LU rustdoc example](../../src/linalg.rs), using root re-exports.
The zero first entry requires a row swap. The assertion checks this example only.

```rust
use ricemath_ode::{lu_factor, lu_solve};
let mut a = [0.0_f64, 1.0, 2.0, 3.0]; // Rows [0, 1] and [2, 3].
let mut pivots = [0; 2];
let mut b = [1.0, 5.0];
lu_factor(&mut a, 2, &mut pivots).unwrap();
lu_solve(&a, 2, &pivots, &mut b).unwrap();
println!("solution x = {b:?}");
assert_eq!(pivots, [1, 1]);
assert!(b.iter().all(|x| (*x - 1.0).abs() < 1e-14));
```
## Supply matrix dimensions and consistent units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `n` | Count | Positive; `n*n` representable as `usize` | `InvalidInput` |
| `a` for `lu_factor` | Equation coefficients | At least `n*n` row-major values; use finite coefficients | Short buffer gives `InvalidInput`; nonfinite coefficients are not validated |
| `a` for `lu_solve` | Packed factors | Unchanged output of a successful `lu_factor` with the same `n` | Short buffer gives `InvalidInput`; raw matrices are not valid factors |
| `pivots` | Row indices | At least `n` entries; reuse the factorization's swaps | `InvalidInput` for short buffer or solve indices outside `0..n` |
| `b` | Right-hand-side units | At least `n` values; use finite values | Short buffer gives `InvalidInput`; nonfinite values are not validated |

For uniform matrix unit `U_A` and right-hand-side unit `U_b`, the solution has unit `U_b/U_A`.
L is unit-diagonal and dimensionless; U has unit `U_A`. Mixed-unit systems must follow each equation's units.
`lu_factor` overwrites `a` with the strict lower triangle of L and the upper triangle of U.
`lu_solve` overwrites the first `n` entries of `b` with `x`; it preserves factors and pivots.

## Handle singular matrices and invalid buffers

Match `Error::InvalidInput { name, reason }` to correct the named dimension or buffer, with a fallback arm.
`lu_factor` returns `SingularMatrix { column }` at a zero pivot. Do not pass partially written factors to `lu_solve` after an error.
`lu_solve` requires nonzero diagonal factors from a successful factorization; it does not independently diagnose singularity.
Keep the original matrix and right-hand side if you need a residual check `Ax - b` after the solve.

## Assess accuracy and avoid storage mistakes

The [validation report](../validation-report.json) lists 17 `lu_solve` rows per type, including 2 expected-error rows each and 15 numpy comparisons each.
Normalized route O `worst` is 0.3611 for f64 and 0.1894 for f32.
The bound uses epsilon-scaled `abs(A^-1) * (abs(A)*abs(x) + abs(b))`, not a fixed absolute tolerance ([spec](../../spec/linalg.yaml)).
Route O uses mpmath; route S uses Cramer's rule; route P checks the residual and singular inputs.
Partial pivoting selects the first largest absolute pivot, without row scaling. Ill-conditioned matrices and different row scales can lose accuracy, especially with `f32` ([rustdoc](../../src/linalg.rs)).
Do not pass column-major storage or treat pivot entries as a final permutation vector; they record sequential row swaps.

## Related

See [stiff Rosenbrock integration](solve-stiff-odes-with-rosenbrock23.md), which uses LU internally, and the [guide index](index.md).
The [API index](../../README.md#find-a-function) lists the root functions and their outputs.
