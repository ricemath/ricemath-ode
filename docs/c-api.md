# C library

`capi/` is a thin C layer over the Rust crate, with no formulas of its own.
For the same inputs and callbacks, each numeric result has the bits of the Rust result,
for both f64 and f32. There is no library state and no allocation: the caller supplies
all state, output, work and pivot buffers. The library is not published.

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-ode-capi
```

On Linux, compile a C99 program against the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_ode_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run against the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_ode_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For firmware, with the target installed:

```sh
cargo rustc --release -p ricemath-ode-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The no_std static library contains a panic handler; firmware must link only one Rust
static library. Regenerate `capi/include/ricemath_ode.h` with:

```sh
python3 -I tools/gen_capi.py
```

## Names, methods and memory

Include `ricemath_ode.h`. A Rust function `name` maps to `rm_ode_name` for f64
(`double`) and `rm_ode_name_f32` for f32 (`float`). The work-length helpers and
`rm_ode_method_stages` are shared by both precisions. C arguments follow the Rust
order, replacing a tableau by `method`, adding `ctx` after the callbacks, and
representing slices by pointers and lengths; returned values use `out`.
Every fallible function returns `int32_t` status and takes optional `detail` last.
The generated header gives the authoritative types and argument order.

| Method macro suffix (`RM_ODE_METHOD_`) | Code | Stages S | Use |
|---|---|---|---|
| `BS23` | 0 | 4 | Embedded 3(2) |
| `DOPRI5` | 1 | 7 | Embedded 5(4) |
| `RKF45` | 2 | 6 | Embedded 4(5) |
| `CASH_KARP` | 3 | 6 | Embedded 5(4) |
| `RK4` | 4 | 4 | Fixed steps; no error estimate |

`rm_ode_method_stages(method, out, detail)` writes S. Lengths are element counts,
not bytes. `rm_ode_work_len(S, n, out, detail)` writes `(S + 2) * n`, the work
length for `solve`, `solve_with`, `solve_fixed` and `solve_dense`.
`solve_event` needs that length plus `n`. `step` needs `S * n` entries in `k`
and `n` each in `y_new` and `err`; fill the first `n` entries of `k` with `f(t,y)`.
`initial_step` needs `2 * n` work entries and the supplied `f0 = f(t0,y)`.
`rm_ode_rosenbrock23_work_len(n, out, detail)` writes `n * n + 9 * n` for
both Rosenbrock functions; additionally provide `n` pivots of type `size_t`.
`rosenbrock23_step` writes `2 * n` entries: state followed by error estimate.
Work-length arithmetic saturates on overflow; callers must choose representable sizes.

All pointers must be correctly aligned and valid for the declared lengths, whose
byte sizes must fit `isize`. Writable buffers must be exclusive and disjoint from
other arguments, including readable input buffers. The library checks nulls but
cannot check storage validity, lifetime, alignment or overlap. Non-null pointers
are required even for empty slices; `ctx` and `detail` may be null.

## Structs and callbacks

`rm_ode_options` contains `double` fields `rtol` (relative tolerance), `atol`
(absolute tolerance), `first_step` (initial magnitude; zero selects automatic),
`max_step` (maximum magnitude), and `uint32_t max_steps` (attempt limit).
Defaults are `1e-3`, `1e-6`, `0`, positive infinity and `100000`, respectively.
`rm_ode_default_options(out, detail)` writes them; `rm_ode_validate_options(options,
detail)` validates them. Tolerances must be finite, nonnegative and have positive
sum; `first_step` finite and nonnegative; `max_step` positive; `max_steps` nonzero.
The `_f32` struct and functions use `float` numeric fields.

`rm_ode_stats` has five `uint32_t` fields: `steps` (attempts), `accepted`,
`rejected`, `evaluations` (RHS calls), and `jacobians` (Jacobian calls).
`steps = accepted + rejected`.
`rm_ode_event` contains `double t` (event time or endpoint), `int32_t found`
(nonzero if found), and `rm_ode_stats stats`; `_f32` uses `float t`.
`rm_ode_accepted` contains `double t0, t1`, pointers `const double *y0, *y1,
*f0, *f1` (endpoint states and derivatives, each length `n`), and `size_t n`.
The `_f32` form uses `float` times and pointed-to elements.

All callbacks receive `void *ctx` unchanged, including null. They must not unwind,
throw exceptions across C, or retain any borrowed pointer. Inputs are borrowed only
for the callback; fill all requested outputs before returning. The f32 callback
types have suffix `_f32` and replace every `double` by `float`:

| Type | Signature and behavior |
|---|---|
| `rm_ode_rhs` | `void (double t, const double *y, double *dy, size_t n, void *ctx)`; write n derivatives. |
| `rm_ode_jac` | `void (double t, const double *y, double *dfdy, double *dfdt, size_t n, void *ctx)`; write row-major `dfdy[i*n+j]` and n partial time derivatives. |
| `rm_ode_event_fn` | `double (double t, const double *y, size_t n, void *ctx)`; return g(t,y). |
| `rm_ode_observer` | `int32_t (const rm_ode_accepted *step, void *ctx)`; zero continues, nonzero stops after this accepted step. |

## Function arguments

These are the 15 core functions and their C argument lists. Every row appends
`rm_ode_error_detail *detail`; all except the two work-length helpers also have
an `_f32` C function with the same argument names. `n` is the state dimension
(or matrix dimension for LU), `out` is caller-owned output. See the header for types.

| Rust function | C function | Arguments before detail |
|---|---|---|
| `solve` | `rm_ode_solve` | method, f, ctx, t0, t1, y, n, options, work, work_len, out |
| `solve_with` | `rm_ode_solve_with` | method, f, observe, ctx, t0, t1, y, n, options, work, work_len, out |
| `work_len` | `rm_ode_work_len` | stages, n, out |
| `step` | `rm_ode_step` | method, f, ctx, t, h, y, n, k, k_len, y_new, err |
| `error_norm` | `rm_ode_error_norm` | err, y0, y1, n, atol, rtol, out |
| `initial_step` | `rm_ode_initial_step` | f, ctx, t0, t1, y, f0, n, q, options, work, work_len, out |
| `solve_fixed` | `rm_ode_solve_fixed` | method, f, ctx, t0, t1, steps, y, n, work, work_len, out |
| `hermite` | `rm_ode_hermite` | step, t, out, out_len |
| `solve_dense` | `rm_ode_solve_dense` | method, f, ctx, t0, y, n, t_out, t_out_len, y_out, y_out_len, options, work, work_len, out |
| `solve_event` | `rm_ode_solve_event` | method, f, g, ctx, t0, t1, y, n, options, work, work_len, out |
| `lu_factor` | `rm_ode_lu_factor` | a, a_len, n, pivots, pivots_len |
| `lu_solve` | `rm_ode_lu_solve` | a, a_len, n, pivots, pivots_len, b, b_len |
| `rosenbrock23_work_len` | `rm_ode_rosenbrock23_work_len` | n, out |
| `rosenbrock23_step` | `rm_ode_rosenbrock23_step` | f, jac, ctx, t, h, y, n, out, out_len, work, work_len, pivots, pivots_len |
| `rosenbrock23` | `rm_ode_rosenbrock23` | f, jac, ctx, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out |

Solvers overwrite `y`. Dense output takes monotone times (repeats allowed), writes
states grouped by time into `y_out` (`n * t_out_len` entries), and uses cubic
Hermite interpolation. Events locate the first detected sign change of g by
bisection on that interpolant; an initial zero does not count. LU uses row-major
`n * n` storage and `n` pivots, replacing `a` by packed factors and `b` by the solution.
`hermite` reads an accepted step and interpolates into `out`; supply matching
n-element arrays and sufficient output space. `error_norm` writes the scaled RMS
error. Times, states, derivatives and tolerances use the caller's consistent units.

Additional exports append to the original set in source order: `rm_ode_solve_integral`
adds `integral, integral_len` after `n` in `solve`; `rm_ode_solve_event_dir` adds
`direction` after `options` in `solve_event` (-1 falling, 0 any, 1 rising in integration order).
`rm_ode_solve_fixed_richardson` adds `err, err_len` after `n` in `solve_fixed`.
Each has an `_f32` twin. `rm_ode_richardson_work_len(stages, n, out, detail)` is shared
and writes the saturating `(stages + 4) * n` work length. Integral storage needs at least
`n` entries; Richardson error storage needs at least `n` entries.

## Status and error details

Zero means success. Otherwise the code is a kind alone, or
`kind + 256 * (k + 1)` when zero-based C argument k is at fault.
`rm_ode_error_kind(code)` extracts the low byte; `code / 256 - 1` gives k
only when the code includes an argument. For example, invalid options in `solve`
give 2049 (argument 7), while adaptive RK4 gives 257 (argument 0, `method`).
Codes and argument positions are stable for .NET, Java, Perl and Ada bindings.
`rm_ode_error_kind_name(code)` returns a static NUL-terminated name:

| Kind | Name |
|---|---|
| 1 | `invalid_input` |
| 2 | `step_size_too_small` |
| 3 | `too_many_steps` |
| 4 | `non_finite_value` |
| 5 | `singular_matrix` |
| 6 | `null_pointer` (also missing callbacks) |
| 7 | `panic` |
| 8 | `unknown_error` (unrecognized core variant) |

Kind 0 is `ok`; unrecognized kinds return `unknown`. `rm_ode_version()` returns
the static NUL-terminated core version. Do not modify or free these strings.
These three functions have no detail argument.

Optional `rm_ode_error_detail *detail` is caller-owned and shared by both precisions.
Its layout is 208 bytes on every target:

| Field | C type | Byte offset |
|---|---|---|
| code | int32_t | 0 |
| set | uint32_t | 4 |
| expected | uint64_t | 8 |
| found | uint64_t | 16 |
| index | uint64_t | 24 |
| expected_value | double | 32 |
| found_value | double | 40 |
| field | char[32] | 48 |
| reason | char[128] | 80 |

`code` equals the return value. `set` indicates which numeric fields are present:
`RM_ODE_DETAIL_EXPECTED = 1`, `FOUND = 2`, `INDEX = 4`, `EXPECTED_VALUE = 8`,
`FOUND_VALUE = 16` (all have prefix `RM_ODE_DETAIL_`). Counts and indices use
integer fields; numeric values use doubles. Absent fields are zero. Currently
core errors populate only `index` or `found_value`; count and expected-value
bits are reserved for numeric details. `field` and `reason` are NUL-terminated
UTF-8 strings. `field` preserves the core name, for example `rtol`, while the
code identifies the C argument `options`. Invalid `rtol = -1` reports
`must be finite and at least 0` with `set = 0`.
`StepSizeTooSmall`, `TooManySteps` and `NonFiniteValue` put their time t into
`found_value`, with `RM_ODE_DETAIL_FOUND_VALUE` set; `SingularMatrix` puts its
zero-based column into `index`, with `RM_ODE_DETAIL_INDEX` set.
Only the h of `StepSizeTooSmall` stays in Rust.

Null detail is allowed. Otherwise it must be aligned, writable and overlap no
other argument. Use one struct for each call in progress: a call made inside a
callback needs another struct. Each call writes the whole detail once, without
reading its old contents; success zeros the entire struct. No error state is stored.

Scalar, stats and event `out` values are written only on success. After an error,
`y` retains the state reached by the core; do not assume rollback. Work buffers
and in-place matrix buffers may also have changed. The default std build catches
internal Rust panics and returns kind 7; the no_std firmware build uses its panic
handler. This does not permit callbacks to unwind or make invalid memory safe.
Calls may run concurrently with their own buffers and detail structs. The library
has no shared mutable state; callers must synchronize any shared callback context.

## Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
It integrates an oscillator, samples dense output, locates a decay event, repeats
an oscillator solve in f32, and reports the adaptive RK4 error with its detail.
The gate compiles and runs it against both libraries and compares this output:

<!-- expected output of capi/examples/example.c -->
```text
solve: -0.839071517801335 0.544021105799963 steps=135 accepted=126 rejected=9 evaluations=812 jacobians=0
dense: 0.540302300653085 -0.841470976778037 -0.416146830255936 -0.909297412898572 -0.989992470608015 -0.141120004220515
event: found=1 t=0.693147041683744
solve_f32: -0.839057 0.544022
rk4: code=257 kind=1 name=invalid_input argument=0 field=tableau reason=has no error estimate
```

The appended LU exports are `band_len`, `band_lu_factor`, `band_lu_solve`, `lu_det`,
`lu_solve_transpose`, `band_lu_det`, `matrix_norm1` and `lu_rcond1`, each prefixed
with `rm_ode_` and available with an `_f32` suffix. Matrices use core row-major
or LAPACK band storage; all buffers carry explicit lengths. `fd_jacobian`,
`rosenbrock23_fd_work_len` and `rosenbrock23_fd` add finite-difference Jacobians
and integration using the existing RHS callback. Length helpers return `size_t`
through `out`, including `rm_ode_rosenbrock23_work_len_f32`. All appended exports
use the same caller-owned error detail and null-pointer rules as the earlier calls.
