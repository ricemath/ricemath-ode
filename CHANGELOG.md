# Changelog

## Unreleased

- Python package `python/ricemath_ode` over the C library with `ctypes`, fixture replay with equal bits, thread test and `docs/python.md` with a checked example (not published).

- Private WebAssembly module and JavaScript wrapper for f64 and f32, with build documentation and a gate-checked Node example.

- C library `capi/` (static, shared and no_std static library, generated header `capi/include/ricemath_ode.h`, error details, every solver in f64 and f32 with C callbacks, not published).

## 0.1.0 (not yet published)

- Allocation-free solvers for `f32` and `f64`, with `no_std` support, `libm` as the only dependency,
  and no unsafe code. Publication remains disabled until the owner performs the first publish.
- Shared API: `Float`, `Error`, `Options`, `Stats`, `Accepted`, `Event`, `Tableau`, `VERSION`,
  `work_len` and `rosenbrock23_work_len`.
- Explicit pairs `BS23`, `DOPRI5`, `RKF45` and `CASH_KARP`; generic `step`, adaptive `solve` and
  `solve_with`, `error_norm` and `initial_step`.
- Classical `RK4` and generic `solve_fixed`; cubic `hermite`, `solve_dense` and `solve_event`.
- Stiff `rosenbrock23_step` and `rosenbrock23`, with a caller-supplied Jacobian;
  `lu_factor` and `lu_solve` with partial pivoting.
- Root re-exports of every solver, tableau and linear algebra item. Oracle replay and property tests
  for both float types; fixture, spec and lint standard v1 checks in `tools/gate.sh`.
- Committed [validation report](docs/validation-report.json): 44 measured function/method/type groups,
  reproduced and compared by `tests/validation_report.rs`.
- README item table and dense-output example; [owner release checklist](docs/release-checklist-0.1.md)
  with package contents, open validation points and the scope decisions for 0.1.
