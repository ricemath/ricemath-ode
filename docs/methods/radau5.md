# Methods: `radau5`

Generated sections are written by hand from the code of `src/radau5.rs`; the form is in `docs/bibliography/README.md`.

## radau5_work_len

**What it calculates.** The length of `work` for the Radau IIA solvers with a given Jacobian.

**Definition** (symbols: `n` the number of state values; lengths count values of the float type).
```text
radau5_work_len(n) = 6 n^2 + 16 n
```

**Steps in the code.** One expression with saturating multiplication and addition, so an overflow gives `usize::MAX` and not a wrap.

**Range and errors.** No error. The pivots slice needs `3 n` values.

## radau5_fd_work_len

**What it calculates.** The length of `work` for the Radau IIA solvers without a Jacobian.

**Definition** (symbols: `n` the number of state values; lengths count values of the float type).
```text
radau5_fd_work_len(n) = radau5_work_len(n) + 3 n
```

**Steps in the code.** One expression with saturating multiplication and addition, so an overflow gives `usize::MAX` and not a wrap.

**Range and errors.** No error.

## radau5_tableau

**What it calculates.** The nodes `c` and the matrix `A` of the Radau IIA method with 3 stages.

**Equation.** `c = ((4 - sqrt 6) / 10, (4 + sqrt 6) / 10, 1)`; `A[i][j] = integral from 0 to c_i of L_j(x) dx` with `L_j` the Lagrange basis on `c`. The last row of `A` is the weight vector.

**Steps in the code.** The nodes and the integrals of the basis polynomials are evaluated in the float type.

**Derivation.** The Radau IIA method has the nodes that are the zeros of the right Radau polynomial of degree 3, with `c_3 = 1`; the stage matrix of a collocation method is `A[i][j] = integral_0^{c_i} L_j`, from the collocation condition that the polynomial of the stage values has derivative `f` at the nodes. The `3 x 3` integrals of the quadratics `L_j` are the entries of `A`. Because `c_3 = 1`, the last row is the weights `b` (stiffly accurate).

## radau5_interp

**What it calculates.** The collocation polynomial of one accepted Radau IIA step at the time `t`.

**Equation.** `theta = (t - t0) / h`, `out = y0 + sum_j L_j(theta) z_j`, `z_j` the three stage increments (`3 n` values, stage after stage), `L_j` the Lagrange basis on the nodes `0, c1, c2, c3`.

**Steps in the code.** The three weights are formed from `theta` and the nodes, then summed for each component.

**Derivation.** The collocation polynomial `u` of degree 3 has `u(t0) = y0` and `u(t0 + c_j h) = y0 + z_j`. Its Lagrange form on the four nodes `0, c1, c2, c3` with the values `0, z1, z2, z3` for the increment `u - y0` is the sum above, since the basis `L_0` multiplies a zero increment. The error is of order 3 inside the step.

**Range and errors.** `InvalidInput` for short slices.

## radau5

**What it calculates.** `y(t1)` for a stiff system with the Radau IIA method of order 5, 3 stages, and a Jacobian given by the caller.

**Steps in the code.** A simplified Newton iteration on the three stages; an embedded error estimate of order 3; step factor `0.9 err^(-1/4)` limited to `[0.2, 8]`; a Newton failure halves the step; the Jacobian is reused while Newton needs at most 3 iterations. `jac(t, y, j)` writes `df/dy` row-major. `work` needs `radau5_work_len(n)` values and `pivots` `3 n`.

**Range and errors.** `InvalidInput`, `SingularMatrix`, `TooManySteps`, `StepSizeTooSmall`.

**Source.** The method is named in the module docs; no source text was read for it.

## radau5_observe

**What it calculates.** The same as `radau5`, and `obs(t0, t1, y0, z)` is called for each accepted step; use `radau5_interp` for dense output.

**Steps in the code.** The steps of `radau5`, plus the call of `obs`.

**Range and errors.** The errors of `radau5`.

## radau5_mass

**What it calculates.** The solution of `M y' = f(t, y)` with a mass matrix `M` (row-major, may be singular; zero rows are algebraic constraints of index 1).

**Steps in the code.** The steps of `radau5` with `M` in the Newton matrix; the start values must satisfy the constraints.

**Range and errors.** The errors of `radau5`.

## radau5_fd

**What it calculates.** The same as `radau5` with a forward-difference Jacobian from `fd_jacobian`.

**Steps in the code.** The steps of `radau5`; `Stats.evaluations` counts the `n + 1` calls of `f` for each Jacobian. `work` needs `radau5_fd_work_len(n)` values.

**Range and errors.** The errors of `radau5`.

## radau5_mass_fd

**What it calculates.** The same as `radau5_mass` with a forward-difference Jacobian.

**Steps in the code.** The steps of `radau5_mass` with the Jacobian of `fd_jacobian`.

**Range and errors.** The errors of `radau5_mass`.
