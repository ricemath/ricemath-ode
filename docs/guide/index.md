# Choose an ODE solver and find a how-to guide

Find Rust ODE solver guides for initial value problems, Runge-Kutta integration, stiff Rosenbrock methods, dense output, events and LU linear systems in caller-defined units.
Each page gives a runnable example, input units and ranges, errors, and validation limits.

## What you can compute

These tasks follow the groups in the [README](../../README.md#what-you-can-compute).

- [Integrate an initial value problem with adaptive Runge-Kutta](initial-value-problems-with-runge-kutta.md): Choose Bogacki-Shampine, Dormand-Prince, Fehlberg or Cash-Karp and integrate with local error control.
- [Integrate with fixed-step Runge-Kutta and classical RK4](fixed-step-runge-kutta.md): Choose a step count and compute the final state with an explicit tableau.
- [Sample an ODE solution at output times](sample-ode-solutions-with-dense-output.md): Evaluate cubic Hermite dense output at requested times.
- [Locate an ODE event](locate-ode-events.md): Stop at a detected sign change and return the crossing time and state.
- [Solve a stiff ODE with Rosenbrock 2(3)](solve-stiff-odes-with-rosenbrock23.md): Supply a Jacobian for the Shampine-Reichelt method used by MATLAB ode23s.
- [Factor and solve a linear system with LU](solve-linear-systems-with-lu.md): Use Doolittle elimination with partial pivoting and reuse factors for new right-hand sides.
- [Control ODE error and choose a starting step](control-ode-error-and-step-size.md): Evaluate scaled RMS local error and estimate a first step magnitude.

## Which function do I need?

| Question or search term | Function or method | Guide |
|---|---|---|
| How do I solve an initial value problem (IVP), integrate an ODE, or use adaptive RK45? | `solve`; `BS23`, `DOPRI5`, `RKF45`, `CASH_KARP` | [Adaptive Runge-Kutta](initial-value-problems-with-runge-kutta.md) |
| How do I observe accepted steps or stop my own integration loop early? | `solve_with` | [Adaptive Runge-Kutta](initial-value-problems-with-runge-kutta.md#related) |
| How do I take one explicit Runge-Kutta step? | `step` | [Adaptive Runge-Kutta](initial-value-problems-with-runge-kutta.md#related) |
| How do I use classical RK4, fourth-order Runge-Kutta, or a fixed step count? | `solve_fixed`, `RK4` | [Fixed steps](fixed-step-runge-kutta.md) |
| How do I resample a trajectory, get dense output, or interpolate between accepted times? | `solve_dense`, `hermite` | [Output times and cubic Hermite interpolation](sample-ode-solutions-with-dense-output.md) |
| How do I find a threshold crossing, zero crossing, event time, or stopping condition? | `solve_event` | [Event location](locate-ode-events.md) |
| How do I solve stiff equations with ode23s or a Rosenbrock method and a Jacobian? | `rosenbrock23`, `rosenbrock23_step`, `rosenbrock23_work_len` | [Stiff ODEs](solve-stiff-odes-with-rosenbrock23.md) |
| How do I solve Ax = b, use Gaussian elimination, or reuse a pivoted LU decomposition? | `lu_factor`, `lu_solve` | [Linear systems](solve-linear-systems-with-lu.md) |
| How do I choose rtol and atol, a tolerance, local error scaling, or an initial step size? | `Options`, `error_norm`, `initial_step` | [Error and step control](control-ode-error-and-step-size.md) |
| How much scratch memory do explicit solvers need? | `work_len` | [Adaptive solver inputs](initial-value-problems-with-runge-kutta.md#supply-inputs-in-consistent-units) |

For installation, all root functions, error variants and validation routes, see the [README API index](../../README.md#find-a-function).
The [validation report](../validation-report.json) records fixture checks; it does not promise a global error bound for arbitrary equations.
