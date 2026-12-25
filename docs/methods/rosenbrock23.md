# Methods: `rosenbrock23`

Generated sections are written by hand from the code of `src/rosenbrock23.rs`; the form is in `docs/bibliography/README.md`.

## rosenbrock23_work_len

**What it calculates.** The length of `work` for `rosenbrock23` and `rosenbrock23_step`.

**Definition** (symbols: `n` the number of state values; lengths count values of the float type).
```text
rosenbrock23_work_len(n) = n^2 + 9 n
```

**Steps in the code.** One expression with saturating multiplication and addition, so an overflow gives `usize::MAX` and not a wrap.

**Range and errors.** No error. The pivots slice needs `n` values.

## rosenbrock23_fd_work_len

**What it calculates.** The length of `work` for `rosenbrock23_fd`.

**Definition** (symbols: `n` the number of state values; lengths count values of the float type).
```text
rosenbrock23_fd_work_len(n) = rosenbrock23_work_len(n) + 3 n
```

**Steps in the code.** One expression with saturating multiplication and addition, so an overflow gives `usize::MAX` and not a wrap.

**Range and errors.** No error.

## fd_jacobian

**What it calculates.** The Jacobian `df/dy` (row-major) and `df/dt` of `f` at `(t, y)` by forward differences.

**Equation.** `h_j = sqrt(eps) max(|y_j|, 1)`, then `h_j = (y_j + h_j) - y_j`; `jy[i][j] = (f_i(t, y + h_j e_j) - f0_i) / h_j`; `h = sqrt(eps) max(|t|, 1)` (also made exact), `dfdt_i = (f_i(t + h, y) - f0_i) / h`.

**Steps in the code.** `f0 = f(t, y)` is given; then one call of `f` for each column and one for time (`n + 1` calls). `work` holds `2 n` values.

**Range and errors.** `InvalidInput` for short slices.

## rosenbrock23_step

**What it calculates.** One step of the Rosenbrock 2(3) method with an order-3 error estimate.

**Equation.** The Newton matrix is `W = I - h J / (2 + sqrt 2)`, `J = df/dy`.

**Steps in the code.** `jac` writes `df/dy` and `df/dt`; `W` is factored with `lu_factor`; the stages are solved with `lu_solve`; `out` holds the new state, then the error, each of length `y.len()`. `work` needs `rosenbrock23_work_len(n)` values and `pivots` `n`.

**Range and errors.** `InvalidInput`, `SingularMatrix`.

## rosenbrock23

**What it calculates.** `y(t1)` for a stiff system with Rosenbrock 2(3), a Jacobian given by the caller.

**Steps in the code.** Each attempt takes the step of `rosenbrock23_step` and accepts it when the RMS scaled error is at most 1; the step size rule is that of `solve_with` with `q = 2`. Each attempt factors one Jacobian; the derivative at an accepted end point is reused.

**Range and errors.** The errors of `solve_with`, and `SingularMatrix`.

## rosenbrock23_fd

**What it calculates.** The same as `rosenbrock23`, with the Jacobian from `fd_jacobian`.

**Steps in the code.** Each attempt calls `f(t, y)` and `fd_jacobian`; `Stats.evaluations` counts those `n + 1` calls for each attempt. `work` needs `rosenbrock23_fd_work_len(n)` values.

**Range and errors.** The errors of `rosenbrock23`.
