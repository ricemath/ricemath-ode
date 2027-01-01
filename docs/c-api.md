# ricemath-ode, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ode/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ode/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ode/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ode/blob/main/vb/README.md)

Many things change with time. A hot cup of tea cools down. A ball falls and bounces. A drug spreads in the body. A rule says how fast the thing changes at each moment. This library finds the whole path from that rule. It is a set of tools for a program that must predict such a path. Engineers, scientists and students use it. For example, you know that a tea cup loses heat faster when it is hotter. You give the library that rule and the first temperature. The library tells you the temperature of the tea after ten minutes. The library works on small devices too, because it does not use extra memory by itself.

This library solves ordinary differential equations and linear equations. The header also works in C++.

## Install

Build from a checkout. There is no C package in a registry. Use Rust 1.85 or later and a C99 compiler. The commands below are for Linux. The build also supports a no_std static library for firmware.

From the repository root, build the static and shared libraries:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-ode-capi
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

The shared library is named `libricemath_ode_capi.so` (Linux) or `@rpath/libricemath_ode_capi.dylib` (macOS), so a program finds it through the rpath or a standard folder where it is installed, not through the build folder.

Include the header in your program:

```c
#include "ricemath_ode.h"
```

## Quick start

This complete program follows decay from 0 to 1. It prints the state and the number of steps.

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_quick(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, w[64];
    rm_ode_options o = {1e-6, 1e-9, 0, INFINITY, 100000};
    rm_ode_stats s;
    CHECK(rm_ode_solve(1, rhs_quick, NULL, 0, 1, y, 1, &o, w, 64, &s, NULL));
    printf("%.12g %u\n", y[0], (unsigned)s.steps);
    return 0;
}
```

Output:

```text
0.36787953615 6
```

This complete program shows an invalid tolerance and its error detail.

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    rm_ode_options o = {-1, 1e-9, 0, INFINITY, 100000};
    rm_ode_error_detail d;
    int32_t code = rm_ode_validate_options(&o, &d);
    printf("%s: %s: %s\n", rm_ode_error_kind_name(code), d.field, d.reason);
    return 0;
}
```

Output:

```text
invalid_input: rtol: must be finite and at least 0
```

## Functions

Each section gives the C declaration. The section name omits the common `rm_ode_` prefix. A declaration with `_f32` uses single precision. The two forms follow the same rules.

- **Differential equation:** a rule that tells how fast a value changes at each moment.
- **State:** the list of values that you follow, for example the position and the speed of a ball.
- **Right-hand side:** the function `f` that you write. It gives the rate of change of the state at time `t`.
- **Solver:** a function that follows the state from a start time to an end time.
- **Step:** one small move forward in time. A solver makes many steps.
- **Step size:** the length of one step in time. Small steps give a better answer but take more work.
- **Tolerance:** the error that you accept. `rtol` is the relative part. `atol` is the absolute part, in the unit of the state.
- **Adaptive:** the solver changes the step size by itself to keep the error inside the tolerance.
- **Tableau:** a table of numbers that defines one Runge-Kutta method. The library has ready tables, for example `DOPRI5`, `RKF45`, `BS23` and `RK4`.
- **Runge-Kutta method:** a common way to make steps. It calls `f` a few times for each step.
- **Embedded pair:** a Runge-Kutta method that also gives an estimate of the error of each step.
- **Dense output:** values of the state at times between the steps.
- **Event:** a moment when a value `g` that you choose changes sign, for example when a ball touches the floor.
- **Stiff problem:** a problem with some very fast changes and some slow ones. An ordinary solver needs tiny steps for it. A stiff solver does not.
- **Jacobian:** the table of rates of change of `f` with respect to each value of the state. A stiff solver uses it.
- **LU factorisation:** a way to split a table of numbers (a matrix) in two parts. Then you can solve linear equations fast.
- **Pivot:** the number that the LU method picks in each column. Row swaps are stored in a list of pivots.
- **Work space:** an array that you give to a function for its own use. The library never asks the system for memory.
- **Row-major:** a matrix stored row after row in one array.


| C function | Section |
|---|---|
| `rm_ode_default_options` | [default_options](#default_options) |
| `rm_ode_validate_options` | [validate_options](#validate_options) |
| `rm_ode_method_stages` | [method_stages](#method_stages) |
| `rm_ode_work_len` | [work_len](#work_len) |
| `rm_ode_rosenbrock23_work_len` | [rosenbrock23_work_len](#rosenbrock23_work_len) |
| `rm_ode_error_norm` | [error_norm](#error_norm) |
| `rm_ode_hermite` | [hermite](#hermite) |
| `rm_ode_dop853_work_len` | [dop853_work_len](#dop853_work_len) |
| `rm_ode_dop853_step` | [dop853_step](#dop853_step) |
| `rm_ode_dop853_error_norm` | [dop853_error_norm](#dop853_error_norm) |
| `rm_ode_dop853_dense_prepare` | [dop853_dense_prepare](#dop853_dense_prepare) |
| `rm_ode_dop853_dense_eval` | [dop853_dense_eval](#dop853_dense_eval) |
| `rm_ode_dop853_solve` | [dop853_solve](#dop853_solve) |
| `rm_ode_dop853_solve_dense` | [dop853_solve_dense](#dop853_solve_dense) |
| `rm_ode_dop853_solve_event` | [dop853_solve_event](#dop853_solve_event) |
| `rm_ode_lu_factor` | [lu_factor](#lu_factor) |
| `rm_ode_lu_solve` | [lu_solve](#lu_solve) |
| `rm_ode_step` | [step](#step) |
| `rm_ode_initial_step` | [initial_step](#initial_step) |
| `rm_ode_solve` | [solve](#solve) |
| `rm_ode_solve_with` | [solve_with](#solve_with) |
| `rm_ode_solve_fixed` | [solve_fixed](#solve_fixed) |
| `rm_ode_solve_dense` | [solve_dense](#solve_dense) |
| `rm_ode_solve_event` | [solve_event](#solve_event) |
| `rm_ode_rosenbrock23_step` | [rosenbrock23_step](#rosenbrock23_step) |
| `rm_ode_rosenbrock23` | [rosenbrock23](#rosenbrock23) |
| `rm_ode_solve_integral` | [solve_integral](#solve_integral) |
| `rm_ode_solve_event_dir` | [solve_event_dir](#solve_event_dir) |
| `rm_ode_solve_fixed_richardson` | [solve_fixed_richardson](#solve_fixed_richardson) |
| `rm_ode_richardson_work_len` | [richardson_work_len](#richardson_work_len) |
| `rm_ode_error_kind` | [error_kind](#error_kind) |
| `rm_ode_error_kind_name` | [error_kind_name](#error_kind_name) |
| `rm_ode_version` | [version](#version) |
| `rm_ode_band_len` | [band_len](#band_len) |
| `rm_ode_rosenbrock23_fd_work_len` | [rosenbrock23_fd_work_len](#rosenbrock23_fd_work_len) |
| `rm_ode_band_lu_factor` | [band_lu_factor](#band_lu_factor) |
| `rm_ode_band_lu_solve` | [band_lu_solve](#band_lu_solve) |
| `rm_ode_lu_det` | [lu_det](#lu_det) |
| `rm_ode_lu_solve_transpose` | [lu_solve_transpose](#lu_solve_transpose) |
| `rm_ode_band_lu_det` | [band_lu_det](#band_lu_det) |
| `rm_ode_matrix_norm1` | [matrix_norm1](#matrix_norm1) |
| `rm_ode_lu_rcond1` | [lu_rcond1](#lu_rcond1) |
| `rm_ode_fd_jacobian` | [fd_jacobian](#fd_jacobian) |
| `rm_ode_rosenbrock23_fd` | [rosenbrock23_fd](#rosenbrock23_fd) |

Include `ricemath_ode.h`. A function `name` maps to `rm_ode_name` for f64
(`double`) and `rm_ode_name_f32` for f32 (`float`). Work-length helpers use element counts for either precision. Some also have an `_f32` alias, as shown in their declarations. C callbacks receive your `ctx` pointer. Arrays use pointers and element counts. Returned values use `out`.
Every fallible function returns `int32_t` status and takes optional `detail` last.
The generated header gives the authoritative types and argument order.

| Method macro suffix (`RM_ODE_METHOD_`) | Code | Stages S | Use |
|---|---|---|---|
| `BS23` | 0 | 4 | Embedded 3(2) |
| `DOPRI5` | 1 | 7 | Embedded 5(4) |
| `RKF45` | 2 | 6 | Embedded 4(5) |
| `CASH_KARP` | 3 | 6 | Embedded 5(4) |
| `RK4` | 4 | 4 | Fixed steps; no error estimate |
| `EULER` | 5 | 1 | Fixed steps |
| `MIDPOINT` | 6 | 2 | Fixed steps |
| `HEUN` | 7 | 2 | Fixed steps |
| `RALSTON` | 8 | 2 | Fixed steps |
| `SSPRK3` | 9 | 3 | Fixed steps |
| `RK38` | 10 | 4 | Fixed steps |

`rm_ode_method_stages(method, out, detail)` writes S. Lengths are element counts,
not bytes. `rm_ode_work_len(S, n, out, detail)` writes `(S + 2) * n`, the work
length for `solve`, `solve_with`, `solve_fixed` and `solve_dense`.
`solve_event` and `solve_event_dir` need that length plus `n`.
`solve_integral` uses the same length as `solve`.
`richardson_work_len(S,n)` is `work_len(S,n) + 2*n`.
`rosenbrock23_fd_work_len(n)` is `n*n + 12*n`.
`fd_jacobian` and `lu_rcond1` each need `2*n` work values.
Band storage uses column `j` at `(2*kl+ku+1)*j`; place A(i,j) at
offset `kl+ku+i-j` in that column. Indices start at 0.
The extra rows hold fill from row swaps. `step` needs `S * n` entries in `k`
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

**Structs and callbacks**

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


### `default_options`

- **In plain words:** Writes the default tolerances and step limits into your options struct.

- **Call:**

```c
int32_t rm_ode_default_options(rm_ode_options *out, rm_ode_error_detail *detail);
int32_t rm_ode_default_options_f32(rm_ode_options_f32 *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_ode_options *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The default options in *out: rtol=1e-3, atol=1e-6, first_step=0, max_step=positive infinity, max_steps=100000. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `rm_ode_options`; unit: mixed; fields are described above.
- **Errors:** A null out pointer gives `null_pointer`. Supply valid storage and callbacks. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    rm_ode_options o;
    CHECK(rm_ode_default_options(&o, NULL));
    printf("%.3g %.3g %u\n", o.rtol, o.atol, (unsigned)o.max_steps);
    return 0;
}
```

Output:

```text
0.001 1e-06 100000
```

- **Method:** It copies the default option values.

### `validate_options`

- **In plain words:** Checks that your tolerances and step limits are valid.

- **Call:**

```c
int32_t rm_ode_validate_options(const rm_ode_options *options, rm_ode_error_detail *detail);
int32_t rm_ode_validate_options_f32(const rm_ode_options_f32 *options, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits, as described above. | Non-null; must pass validate_options. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** Status 0 for valid options. The return type is `int32_t`: 0 means success; other codes are described in Errors below.
- **Errors:** A tolerance or step limit is invalid (invalid_input). Correct the field named by detail.field. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    rm_ode_options o = {1e-6, 1e-9, 0, INFINITY, 100000};
    CHECK(rm_ode_validate_options(&o, NULL));
    puts("valid");
    return 0;
}
```

Output:

```text
valid
```

- **Method:** It checks each option against its limits.

### `method_stages`

- **In plain words:** Gives the number of rate evaluations in one step of the chosen method.

- **Call:**

```c
int32_t rm_ode_method_stages(int32_t method, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `int32_t` | none | Method code from the table above. | 0 to 10. Adaptive calls require 0 to 3. |
| `out` | `size_t *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The stage count in size_t *out. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `size_t`; unit: count.
- **Errors:** An unknown method gives invalid_input. Choose a listed method code. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    size_t s;
    CHECK(rm_ode_method_stages(RM_ODE_METHOD_DOPRI5, &s, NULL));
    printf("%zu\n", s);
    return 0;
}
```

Output:

```text
7
```

- **Method:** It looks up the stage count of the method.

### `work_len`

- **In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

- **Call:**

```c
int32_t rm_ode_work_len(size_t stages, size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `stages` | `size_t` | count | Number of stages of the method. | Use method_stages for your method. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `out` | `size_t *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The number of values that the work space must hold. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `size_t`; unit: count.
- **Errors:** The size calculation saturates at SIZE_MAX on overflow. Choose a size that fits the available memory. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    size_t n;
    CHECK(rm_ode_work_len(7, 2, &n, NULL));
    printf("%zu\n", n);
    return 0;
}
```

Output:

```text
18
```

- **Method:** It multiplies the number of stages by the size of the state and adds the room for the other arrays.

### `rosenbrock23_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

- **Call:**

```c
int32_t rm_ode_rosenbrock23_work_len(size_t n, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_rosenbrock23_work_len_f32(size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `out` | `size_t *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The number of values that the work space must hold. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `size_t`; unit: count.
- **Errors:** The size calculation saturates at SIZE_MAX on overflow. Choose a size that fits the available memory. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    size_t n;
    CHECK(rm_ode_rosenbrock23_work_len(2, &n, NULL));
    printf("%zu\n", n);
    return 0;
}
```

Output:

```text
22
```

- **Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.

### `error_norm`

- **In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

- **Call:**

```c
int32_t rm_ode_error_norm(const double *err, const double *y0, const double *y1, size_t n, double atol, double rtol, double *out, rm_ode_error_detail *detail);
int32_t rm_ode_error_norm_f32(const float *err, const float *y0, const float *y1, size_t n, float atol, float rtol, float *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `err` | `const double *` | state | Caller-owned error estimate. Richardson writes it; error_norm reads it. | Non-null; n values. |
| `y0` | `const double *` | state | Caller-owned start state. | Non-null; n values. |
| `y1` | `const double *` | state | Caller-owned end state. | Non-null; n values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `atol` | `double` | state | Absolute tolerance. | Finite and at least 0. |
| `rtol` | `double` | none | Relative tolerance. | Finite and at least 0; the tolerance sum must be positive. |
| `out` | `double *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** One number: the root mean square of the scaled error. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `double`; unit: none.
- **Errors:** The numerical formula has no core error status. The result is not a number when a tolerance makes the scale zero. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    double e[] = {1e-4}, a[] = {1}, b[] = {0.9}, out;
    CHECK(rm_ode_error_norm(e, a, b, 1, 1e-6, 1e-3, &out, NULL));
    printf("%.12g\n", out);
    return 0;
}
```

Output:

```text
0.0999000999001
```

- **Method:** It divides each error by `atol + rtol * max(|y0|, |y1|)` and takes the root mean square.

### `hermite`

- **In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

- **Call:**

```c
int32_t rm_ode_hermite(const rm_ode_accepted *step, double t, double *out, size_t out_len, rm_ode_error_detail *detail);
int32_t rm_ode_hermite_f32(const rm_ode_accepted_f32 *step, float t, float *out, size_t out_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `step` | `const rm_ode_accepted *` | mixed | Caller-owned accepted step: times, endpoint states and rates. | Non-null; each member pointer holds n values. |
| `t` | `double` | time | Time to evaluate, or the start of a step. | Finite. |
| `out` | `double *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. At least n values. |
| `out_len` | `size_t` | count | Number of elements in `out`, not bytes. | Must cover the buffer described in this table. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The state at `t` in `out`. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `double`; unit: state.
- **Errors:** The numerical formula has no core error status. A time outside the step gives a guess that gets worse far from the step. A step of zero length gives values that are not numbers. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    double a[] = {1}, b[] = {0.9}, f[] = {-1}, g[] = {-0.9}, out[1];
    rm_ode_accepted s = {0, 0.1, a, b, f, g, 1};
    CHECK(rm_ode_hermite(&s, 0.05, out, 1, NULL));
    printf("%.12g\n", out[0]);
    return 0;
}
```

Output:

```text
0.94875
```

- **Method:** It fits a cubic curve through the states and the rates of change at both ends of the step.

### `lu_factor`

- **In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

- **Call:**

```c
int32_t rm_ode_lu_factor(double *a, size_t a_len, size_t n, size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail);
int32_t rm_ode_lu_factor_f32(float *a, size_t a_len, size_t n, size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double *` | matrix | Caller-owned row-major matrix; factor overwrites it, other LU calls read factors. | Non-null; at least n*n values. |
| `a_len` | `size_t` | count | Number of elements in `a`, not bytes. | Must cover the buffer described in this table. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `pivots` | `size_t *` | index | Caller-owned row swap indices. Factor calls write them. | Non-null; at least n values; input indices must be valid. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`, not bytes. | Must cover the buffer described in this table. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** status 0. The matrix `a` and the `pivots` hold the factors. The return type is `int32_t`: 0 means success; other codes are described in Errors below.
- **Errors:** `n` is 0, or `a` or `pivots` is too short (`invalid_input`). A column has no usable number (`singular_matrix`, with the column). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Check the matrix; a unique solution requires nonzero pivots. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    double a[] = {4, 3, 6, 3};
    size_t p[2];
    CHECK(rm_ode_lu_factor(a, 4, 2, p, 2, NULL));
    printf("%.12g %.12g %zu %zu\n", a[0], a[2], p[0], p[1]);
    return 0;
}
```

Output:

```text
6 0.666666666667 1 1
```

- **Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.

### `lu_solve`

- **In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

- **Call:**

```c
int32_t rm_ode_lu_solve(const double *a, size_t a_len, size_t n, const size_t *pivots, size_t pivots_len, double *b, size_t b_len, rm_ode_error_detail *detail);
int32_t rm_ode_lu_solve_f32(const float *a, size_t a_len, size_t n, const size_t *pivots, size_t pivots_len, float *b, size_t b_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const double *` | matrix | Caller-owned row-major matrix; factor overwrites it, other LU calls read factors. | Non-null; at least n*n values. |
| `a_len` | `size_t` | count | Number of elements in `a`, not bytes. | Must cover the buffer described in this table. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `pivots` | `const size_t *` | index | Caller-owned row swap indices. Factor calls write them. | Non-null; at least n values; input indices must be valid. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`, not bytes. | Must cover the buffer described in this table. |
| `b` | `double *` | right-hand side | Caller-owned right-hand side; replaced by the solution. | Non-null; at least n writable values. |
| `b_len` | `size_t` | count | Number of elements in `b`, not bytes. | Must cover the buffer described in this table. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The answer `x` in `b`. The return type is `int32_t`: 0 means success; other codes are described in Errors below.
- **Errors:** An input is not valid (`invalid_input`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. A diagonal number is 0 (`singular_matrix`). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Check the matrix; a unique solution requires nonzero pivots. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    double a[] = {4, 3, 6, 3};
    size_t p[2];
    CHECK(rm_ode_lu_factor(a, 4, 2, p, 2, NULL));
    double b[] = {10, 12};
    CHECK(rm_ode_lu_solve(a, 4, 2, p, 2, b, 2, NULL));
    printf("%.12g %.12g\n", b[0], b[1]);
    return 0;
}
```

Output:

```text
1 2
```

- **Method:** It applies the row swaps, then solves forward and then backward.

### `step`

- **In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

- **Call:**

```c
int32_t rm_ode_step(int32_t method, rm_ode_rhs f, void *ctx, double t, double h, const double *y, size_t n, double *k, size_t k_len, double *y_new, double *err, rm_ode_error_detail *detail);
int32_t rm_ode_step_f32(int32_t method, rm_ode_rhs_f32 f, void *ctx, float t, float h, const float *y, size_t n, float *k, size_t k_len, float *y_new, float *err, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `int32_t` | none | Method code from the table above. | 0 to 10. Adaptive calls require 0 to 3. |
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t` | `double` | time | Time to evaluate, or the start of a step. | Finite. |
| `h` | `double` | time | Signed size of one step. | Finite and nonzero. |
| `y` | `const double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `k` | `double *` | state/time | Caller-owned stage buffer; fill its first n entries with f(t,y). | Non-null; at least S*n writable values. |
| `k_len` | `size_t` | count | Number of elements in `k`, not bytes. | Must cover the buffer described in this table. |
| `y_new` | `double *` | state | Caller-owned output state after one step. | Non-null; n writable values. |
| `err` | `double *` | state | Caller-owned error estimate. Richardson writes it; error_norm reads it. | Non-null; n values. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The new state in `y_new` and the error estimate in `err`. The return type is `int32_t`: 0 means success; other codes are described in Errors below.
- **Errors:** An input is not valid (`invalid_input`): `t` or `h` is not finite, `y` is empty, or `k`, `y_new` or `err` is too short. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_step(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, k[7] = {-1}, out[1], err[1];
    CHECK(rm_ode_step(1, rhs_step, NULL, 0, 0.1, y, 1, k, 7, out, err, NULL));
    printf("%.12g %.12g\n", out[0], err[0]);
    return 0;
}
```

Output:

```text
0.904837418333 8.41250000043e-09
```

- **Method:** It computes each stage of the tableau, then adds the weighted stages to the state.

### `initial_step`

- **In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

- **Call:**

```c
int32_t rm_ode_initial_step(rm_ode_rhs f, void *ctx, double t0, double t1, const double *y, const double *f0, size_t n, uint32_t q, const rm_ode_options *options, double *work, size_t work_len, double *out, rm_ode_error_detail *detail);
int32_t rm_ode_initial_step_f32(rm_ode_rhs_f32 f, void *ctx, float t0, float t1, const float *y, const float *f0, size_t n, uint32_t q, const rm_ode_options_f32 *options, float *work, size_t work_len, float *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `y` | `const double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `f0` | `const double *` | state/time | Caller-owned rates at the start, computed before this call. | Non-null; n values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `q` | `uint32_t` | none | Error order used to choose the step size. | Use the order of your step size rule. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits, as described above. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `2*n` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `out` | `double *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** A positive step size. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `double`; unit: time.
- **Errors:** An input is not valid (`invalid_input`): `t0` or `t1` is not finite, `t1` equals `t0`, `y0` is empty or not finite, `f0` is too short, an option is wrong or `work` is too short. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_initial_step(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, f0[] = {-1}, w[2], h;
    rm_ode_options o = {1e-3, 1e-6, 0, INFINITY, 100000};
    CHECK(rm_ode_initial_step(rhs_initial_step, NULL, 0, 1, y, f0, 1, 5, &o, w, 2, &h, NULL));
    printf("%.12g\n", h);
    return 0;
}
```

Output:

```text
0.146804379897
```

- **Method:** It uses the usual start step rule: it tries a small test step and scales the size from the size of `y0` and of the rates of change.

### `solve`

- **In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

- **Call:**

```c
int32_t rm_ode_solve(int32_t method, rm_ode_rhs f, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_solve_f32(int32_t method, rm_ode_rhs_f32 f, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `int32_t` | none | Method code from the table above. | 0 to 10. Adaptive calls require 0 to 3. |
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `y` | `double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits, as described above. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `work_len(S,n)` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `out` | `rm_ode_stats *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The statistics of the run (`rm_ode_stats`: accepted steps, rejected steps, calls of `f`). The state `y` holds the value at `t1`. The return type is `int32_t`: 0 means success; other codes are described in Errors below. `out` has counts `steps`, `accepted`, `rejected`, `evaluations` and `jacobians` (all `uint32_t`). Output storage: `rm_ode_stats`; unit: mixed; fields are described above.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite at the start (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Correct your rate callback. Raise options.max_steps or relax tolerances. Relax tolerances or check the time scale. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_solve(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, w[64];
    rm_ode_options o = {1e-6, 1e-9, 0, INFINITY, 100000};
    rm_ode_stats s;
    CHECK(rm_ode_solve(1, rhs_solve, NULL, 0, 1, y, 1, &o, w, 64, &s, NULL));
    printf("%.12g\n", y[0]);
    return 0;
}
```

Output:

```text
0.36787953615
```

- **Method:** It makes adaptive Runge-Kutta steps with an embedded pair and checks the error of each step against the tolerance.

### `solve_with`

- **In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

- **Call:**

```c
int32_t rm_ode_solve_with(int32_t method, rm_ode_rhs f, rm_ode_observer observe, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_solve_with_f32(int32_t method, rm_ode_rhs_f32 f, rm_ode_observer_f32 observe, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `int32_t` | none | Method code from the table above. | 0 to 10. Adaptive calls require 0 to 3. |
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `observe` | `rm_ode_observer` | none | Callback for each accepted step. | Non-null; return nonzero to stop. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `y` | `double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits, as described above. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `work_len(S,n)` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `out` | `rm_ode_stats *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The statistics of the run. `y` holds the state at the end of the last accepted step. The return type is `int32_t`: 0 means success; other codes are described in Errors below. `out` has counts `steps`, `accepted`, `rejected`, `evaluations` and `jacobians` (all `uint32_t`). Output storage: `rm_ode_stats`; unit: mixed; fields are described above.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite at the start (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). The tableau has no error estimate (`invalid_input`, name `tableau`). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Correct your rate callback. Raise options.max_steps or relax tolerances. Relax tolerances or check the time scale. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_solve_with(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
static int32_t obs_solve_with(const rm_ode_accepted *s, void *ctx)
{ (void)s; (void)ctx; return 0; }
int main(void)
{
    double y[] = {1}, w[64];
    rm_ode_options o = {1e-6, 1e-9, 0, INFINITY, 100000};
    rm_ode_stats s;
    CHECK(rm_ode_solve_with(1, rhs_solve_with, obs_solve_with, NULL, 0, 1, y, 1, &o, w, 64, &s, NULL));
    printf("%.12g\n", y[0]);
    return 0;
}
```

Output:

```text
0.36787953615
```

- **Method:** It makes the same steps as `solve` and calls `observe` after each accepted step.

### `solve_fixed`

- **In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

- **Call:**

```c
int32_t rm_ode_solve_fixed(int32_t method, rm_ode_rhs f, void *ctx, double t0, double t1, uint32_t steps, double *y, size_t n, double *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_solve_fixed_f32(int32_t method, rm_ode_rhs_f32 f, void *ctx, float t0, float t1, uint32_t steps, float *y, size_t n, float *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `int32_t` | none | Method code from the table above. | 0 to 10. Adaptive calls require 0 to 3. |
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `steps` | `uint32_t` | count | Number of equal steps. | At least 1. |
| `y` | `double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `work_len(S,n)` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `out` | `rm_ode_stats *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The statistics of the run. `y` holds the state at `t1`. The return type is `int32_t`: 0 means success; other codes are described in Errors below. `out` has counts `steps`, `accepted`, `rejected`, `evaluations` and `jacobians` (all `uint32_t`). Output storage: `rm_ode_stats`; unit: mixed; fields are described above.
- **Errors:** An input is not valid (`invalid_input`): `t0` or `t1` is not finite, `steps` is 0, `y` is wrong, or `work` is too short. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_solve_fixed(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, w[64];
    rm_ode_stats s;
    CHECK(rm_ode_solve_fixed(4, rhs_solve_fixed, NULL, 0, 1, 10, y, 1, w, 64, &s, NULL));
    printf("%.12g\n", y[0]);
    return 0;
}
```

Output:

```text
0.367879774412
```

- **Method:** It takes `steps` steps of the size `(t1 - t0) / steps` with the table that you give.

### `solve_dense`

- **In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

- **Call:**

```c
int32_t rm_ode_solve_dense(int32_t method, rm_ode_rhs f, void *ctx, double t0, double *y, size_t n, const double *t_out, size_t t_out_len, double *y_out, size_t y_out_len, const rm_ode_options *options, double *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_solve_dense_f32(int32_t method, rm_ode_rhs_f32 f, void *ctx, float t0, float *y, size_t n, const float *t_out, size_t t_out_len, float *y_out, size_t y_out_len, const rm_ode_options_f32 *options, float *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `int32_t` | none | Method code from the table above. | 0 to 10. Adaptive calls require 0 to 3. |
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `y` | `double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `t_out` | `const double *` | time | Caller-owned output times. | Non-null; finite and monotone from t0; repeats allowed. |
| `t_out_len` | `size_t` | count | Number of elements in `t_out`, not bytes. | Must cover the buffer described in this table. |
| `y_out` | `double *` | state | Caller-owned samples, grouped by time. | Non-null; at least n*t_out_len writable values. |
| `y_out_len` | `size_t` | count | Number of elements in `y_out`, not bytes. | Must cover the buffer described in this table. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits, as described above. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `work_len(S,n)` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `out` | `rm_ode_stats *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The statistics of the run. `y_out` holds the state at each output time. The return type is `int32_t`: 0 means success; other codes are described in Errors below. `out` has counts `steps`, `accepted`, `rejected`, `evaluations` and `jacobians` (all `uint32_t`). Output storage: `rm_ode_stats`; unit: mixed; fields are described above.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite at the start (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). `t_out` is empty or not in order (`invalid_input`). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Correct your rate callback. Raise options.max_steps or relax tolerances. Relax tolerances or check the time scale. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_solve_dense(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, w[64];
    rm_ode_options o = {1e-6, 1e-9, 0, INFINITY, 100000};
    rm_ode_stats s;
    double times[] = {0.5, 1}, samples[2];
    CHECK(rm_ode_solve_dense(1, rhs_solve_dense, NULL, 0, y, 1, times, 2, samples, 2, &o, w, 64, &s, NULL));
    printf("%.12g %.12g\n", samples[0], samples[1]);
    return 0;
}
```

Output:

```text
0.606530669198 0.36787953615
```

- **Method:** It runs the adaptive solver and fills each output time with a cubic curve over the step that holds it.

### `solve_event`

- **In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

- **Call:**

```c
int32_t rm_ode_solve_event(int32_t method, rm_ode_rhs f, rm_ode_event_fn g, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, rm_ode_event *out, rm_ode_error_detail *detail);
int32_t rm_ode_solve_event_f32(int32_t method, rm_ode_rhs_f32 f, rm_ode_event_fn_f32 g, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, rm_ode_event_f32 *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `int32_t` | none | Method code from the table above. | 0 to 10. Adaptive calls require 0 to 3. |
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `g` | `rm_ode_event_fn` | user choice | Callback that returns the event value. | Non-null; return a finite value. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `y` | `double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits, as described above. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `work_len(S,n)+n` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `out` | `rm_ode_event *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** An `rm_ode_event`: whether the event was found, the time of it, and the statistics. `y` holds the state at the event. The return type is `int32_t`: 0 means success; other codes are described in Errors below. `out` has `t` (`double`, time), `found` (`int32_t`, nonzero if found), and `stats` (the five `uint32_t` counts above). Output storage: `rm_ode_event`; unit: mixed; fields are described above.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite at the start (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). A zero of g at t0 is not an event. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Correct your rate callback. Raise options.max_steps or relax tolerances. Relax tolerances or check the time scale. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_solve_event(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
static double event_solve_event(double t, const double *y, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; return y[0] - 0.5; }
int main(void)
{
    double y[] = {1}, w[64];
    rm_ode_options o = {1e-6, 1e-9, 0, INFINITY, 100000};
    rm_ode_event ev;
    CHECK(rm_ode_solve_event(1, rhs_solve_event, event_solve_event, NULL, 0, 2, y, 1, &o, w, 64, &ev, NULL));
    printf("%d %.12g %.12g\n", (int)ev.found, ev.t, y[0]);
    return 0;
}
```

Output:

```text
1 0.693145670739 0.5
```

- **Method:** It runs the adaptive solver, then finds the sign change inside the step with a bisection of the cubic curve.

### `rosenbrock23_step`

- **In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

- **Call:**

```c
int32_t rm_ode_rosenbrock23_step(rm_ode_rhs f, rm_ode_jac jac, void *ctx, double t, double h, const double *y, size_t n, double *out, size_t out_len, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail);
int32_t rm_ode_rosenbrock23_step_f32(rm_ode_rhs_f32 f, rm_ode_jac_f32 jac, void *ctx, float t, float h, const float *y, size_t n, float *out, size_t out_len, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `jac` | `rm_ode_jac` | rate/state; rate/time | Callback that writes the Jacobian and partial time rates. | Non-null; write n*n and n values. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t` | `double` | time | Time to evaluate, or the start of a step. | Finite. |
| `h` | `double` | time | Signed size of one step. | Finite and nonzero. |
| `y` | `const double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `out` | `double *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. At least 2*n values: state, then error. |
| `out_len` | `size_t` | count | Number of elements in `out`, not bytes. | Must cover the buffer described in this table. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `rosenbrock23_work_len(n)` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `pivots` | `size_t *` | index | Caller-owned row swap indices. Factor calls write them. | Non-null; at least n values; input indices must be valid. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`, not bytes. | Must cover the buffer described in this table. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The new state and the error estimate in `out`. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `double`; unit: state.
- **Errors:** An input is not valid (`invalid_input`). A matrix is singular (`singular_matrix`). `f` is not finite (`non_finite_value`). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Correct your rate callback. Check the matrix; a unique solution requires nonzero pivots. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_rosenbrock23_step(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
static void jac_rosenbrock23_step(double t, const double *y, double *jy, double *jt, size_t n, void *ctx)
{ (void)t; (void)y; (void)n; (void)ctx; jy[0] = -1; jt[0] = 0; }
int main(void)
{
    double y[] = {1}, out[2], w[10];
    size_t p[1];
    CHECK(rm_ode_rosenbrock23_step(rhs_rosenbrock23_step, jac_rosenbrock23_step, NULL, 0, 0.1, y, 1, out, 2, w, 10, p, 1, NULL));
    printf("%.12g %.12g\n", out[0], out[1]);
    return 0;
}
```

Output:

```text
0.904800463641 3.70851444384e-05
```

- **Method:** It solves one linear system with the matrix `I - h J / (2 + sqrt(2))` and combines the results into a second order answer and an error estimate.

### `rosenbrock23`

- **In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

- **Call:**

```c
int32_t rm_ode_rosenbrock23(rm_ode_rhs f, rm_ode_jac jac, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_rosenbrock23_f32(rm_ode_rhs_f32 f, rm_ode_jac_f32 jac, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `jac` | `rm_ode_jac` | rate/state; rate/time | Callback that writes the Jacobian and partial time rates. | Non-null; write n*n and n values. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `y` | `double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits, as described above. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `rosenbrock23_work_len(n)` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `pivots` | `size_t *` | index | Caller-owned row swap indices. Factor calls write them. | Non-null; at least n values; input indices must be valid. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`, not bytes. | Must cover the buffer described in this table. |
| `out` | `rm_ode_stats *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The statistics of the run, with the count of Jacobians. `y` holds the state at `t1`. The return type is `int32_t`: 0 means success; other codes are described in Errors below. `out` has counts `steps`, `accepted`, `rejected`, `evaluations` and `jacobians` (all `uint32_t`). Output storage: `rm_ode_stats`; unit: mixed; fields are described above.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite at the start (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). A step matrix can be singular (singular_matrix). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Correct your rate callback. Raise options.max_steps or relax tolerances. Relax tolerances or check the time scale. Check the matrix; a unique solution requires nonzero pivots. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_rosenbrock23(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
static void jac_rosenbrock23(double t, const double *y, double *jy, double *jt, size_t n, void *ctx)
{ (void)t; (void)y; (void)n; (void)ctx; jy[0] = -1; jt[0] = 0; }
int main(void)
{
    double y[] = {1}, w[64];
    rm_ode_options o = {1e-6, 1e-9, 0, INFINITY, 100000};
    rm_ode_stats s;
    size_t p[1];
    CHECK(rm_ode_rosenbrock23(rhs_rosenbrock23, jac_rosenbrock23, NULL, 0, 1, y, 1, &o, w, 64, p, 1, &s, NULL));
    printf("%.12g\n", y[0]);
    return 0;
}
```

Output:

```text
0.367869150733
```

- **Method:** It makes adaptive steps of the Rosenbrock 2(3) method and solves a linear system with LU factorisation in each step.

### `solve_integral`

- **In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

- **Call:**

```c
int32_t rm_ode_solve_integral(int32_t method, rm_ode_rhs f, void *ctx, double t0, double t1, double *y, size_t n, double *integral, size_t integral_len, const rm_ode_options *options, double *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_solve_integral_f32(int32_t method, rm_ode_rhs_f32 f, void *ctx, float t0, float t1, float *y, size_t n, float *integral, size_t integral_len, const rm_ode_options_f32 *options, float *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `int32_t` | none | Method code from the table above. | 0 to 10. Adaptive calls require 0 to 3. |
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `y` | `double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `integral` | `double *` | state*time | Caller-owned output area. | Non-null; at least n writable values; output replaces their contents. |
| `integral_len` | `size_t` | count | Number of elements in `integral`, not bytes. | Must cover the buffer described in this table. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits, as described above. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `work_len(S,n)` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `out` | `rm_ode_stats *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The statistics of the run. `y` holds the state at `t1`. `integral` holds the areas. The return type is `int32_t`: 0 means success; other codes are described in Errors below. `out` has counts `steps`, `accepted`, `rejected`, `evaluations` and `jacobians` (all `uint32_t`). Output storage: `rm_ode_stats`; unit: mixed; fields are described above.
- **Errors:** An input is not valid (`invalid_input`), including an `integral` that is too short. The other failures are those of `solve`. When `t0` equals `t1`, the areas are 0 and `f` is not called. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_solve_integral(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, w[64];
    rm_ode_options o = {1e-6, 1e-9, 0, INFINITY, 100000};
    rm_ode_stats s;
    double area[1] = {0};
    CHECK(rm_ode_solve_integral(1, rhs_solve_integral, NULL, 0, 1, y, 1, area, 1, &o, w, 64, &s, NULL));
    printf("%.12g %.12g\n", y[0], area[0]);
    return 0;
}
```

Output:

```text
0.36787953615 0.632118214071
```

- **Method:** It adds the area of the cubic curve of each accepted step.

### `solve_event_dir`

- **In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

- **Call:**

```c
int32_t rm_ode_solve_event_dir(int32_t method, rm_ode_rhs f, rm_ode_event_fn g, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, int32_t direction, double *work, size_t work_len, rm_ode_event *out, rm_ode_error_detail *detail);
int32_t rm_ode_solve_event_dir_f32(int32_t method, rm_ode_rhs_f32 f, rm_ode_event_fn_f32 g, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, int32_t direction, float *work, size_t work_len, rm_ode_event_f32 *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `int32_t` | none | Method code from the table above. | 0 to 10. Adaptive calls require 0 to 3. |
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `g` | `rm_ode_event_fn` | user choice | Callback that returns the event value. | Non-null; return a finite value. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `y` | `double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits, as described above. | Non-null; must pass validate_options. |
| `direction` | `int32_t` | none | Sign crossing to accept, in the direction of travel. | -1 falling, 0 either, 1 rising. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `work_len(S,n)+n` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `out` | `rm_ode_event *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** An `rm_ode_event`, as for `solve_event`. The return type is `int32_t`: 0 means success; other codes are described in Errors below. `out` has `t` (`double`, time), `found` (`int32_t`, nonzero if found), and `stats` (the five `uint32_t` counts above). Output storage: `rm_ode_event`; unit: mixed; fields are described above.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite at the start (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). direction must be -1, 0 or 1. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Correct your rate callback. Raise options.max_steps or relax tolerances. Relax tolerances or check the time scale. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_solve_event_dir(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
static double event_solve_event_dir(double t, const double *y, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; return y[0] - 0.5; }
int main(void)
{
    double y[] = {1}, w[64];
    rm_ode_options o = {1e-6, 1e-9, 0, INFINITY, 100000};
    rm_ode_event ev;
    CHECK(rm_ode_solve_event_dir(1, rhs_solve_event_dir, event_solve_event_dir, NULL, 0, 2, y, 1, &o, -1, w, 64, &ev, NULL));
    printf("%d %.12g %.12g\n", (int)ev.found, ev.t, y[0]);
    return 0;
}
```

Output:

```text
1 0.693145670739 0.5
```

- **Method:** It does the work of `solve_event`, and it accepts a sign change only in the direction that you ask for.

### `solve_fixed_richardson`

- **In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

- **Call:**

```c
int32_t rm_ode_solve_fixed_richardson(int32_t method, rm_ode_rhs f, void *ctx, double t0, double t1, uint32_t steps, double *y, size_t n, double *err, size_t err_len, double *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_solve_fixed_richardson_f32(int32_t method, rm_ode_rhs_f32 f, void *ctx, float t0, float t1, uint32_t steps, float *y, size_t n, float *err, size_t err_len, float *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `int32_t` | none | Method code from the table above. | 0 to 10. Adaptive calls require 0 to 3. |
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `steps` | `uint32_t` | count | Number of equal steps. | At least 1. |
| `y` | `double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `err` | `double *` | state | Caller-owned error estimate. Richardson writes it; error_norm reads it. | Non-null; n values. |
| `err_len` | `size_t` | count | Number of elements in `err`, not bytes. | Must cover the buffer described in this table. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `richardson_work_len(S,n)` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `out` | `rm_ode_stats *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The statistics of the run. `y` holds the improved state. `err` holds the estimate of the error. The return type is `int32_t`: 0 means success; other codes are described in Errors below. `out` has counts `steps`, `accepted`, `rejected`, `evaluations` and `jacobians` (all `uint32_t`). Output storage: `rm_ode_stats`; unit: mixed; fields are described above.
- **Errors:** An input is not valid (`invalid_input`): as for `solve_fixed`, or twice `steps` does not fit in a 32-bit number, or the method has order 0, or `err` or `work` is too short. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_solve_fixed_richardson(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, w[64];
    rm_ode_stats s;
    double err[1];
    CHECK(rm_ode_solve_fixed_richardson(4, rhs_solve_fixed_richardson, NULL, 0, 1, 10, y, 1, err, 1, w, 64, &s, NULL));
    printf("%.12g %.12g\n", y[0], err[0]);
    return 0;
}
```

Output:

```text
0.367879440263 -2.08843305834e-08
```

- **Method:** It runs with `steps` and with `2 * steps` steps and uses the difference of the two results to estimate and remove the error.

### `richardson_work_len`

- **In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

- **Call:**

```c
int32_t rm_ode_richardson_work_len(size_t stages, size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `stages` | `size_t` | count | Number of stages of the method. | Use method_stages for your method. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `out` | `size_t *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The number of values that the work space must hold. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `size_t`; unit: count.
- **Errors:** The size calculation saturates at SIZE_MAX on overflow. Choose a size that fits the available memory. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    size_t n;
    CHECK(rm_ode_richardson_work_len(4, 2, &n, NULL));
    printf("%zu\n", n);
    return 0;
}
```

Output:

```text
16
```

- **Method:** It adds the work space of one run to the room for the extra results.

### `error_kind`

- **In plain words:** Gives the kind of error from a C status code.

- **Call:**

```c
int32_t rm_ode_error_kind(int32_t code);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | Status code from a C call. | Any int32_t value. |

- **Result:** int32_t error kind (the low byte).
- **Errors:** None.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    printf("%d\n", (int)rm_ode_error_kind(257));
    return 0;
}
```

Output:

```text
1
```

- **Method:** It extracts the low byte of the code.

### `error_kind_name`

- **In plain words:** Gives a short name for the kind of error in a C status code.

- **Call:**

```c
const char *rm_ode_error_kind_name(int32_t code);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | Status code from a C call. | Any int32_t value. |

- **Result:** const char * to the static NUL-terminated kind name. Do not free it.
- **Errors:** None. Unknown kinds give the name unknown.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    printf("%s\n", rm_ode_error_kind_name(257));
    return 0;
}
```

Output:

```text
invalid_input
```

- **Method:** It looks up the name of the low byte.

### `version`

- **In plain words:** Gives the version of the core library.

- **Call:**

```c
const char *rm_ode_version(void);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|

- **Result:** const char * to the static NUL-terminated version. Do not free it.
- **Errors:** None.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    printf("%s\n", rm_ode_version());
    return 0;
}
```

Output:

```text
0.1.2
```

- **Method:** It returns the static version string.

### `band_len`

- **In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

- **Call:**

```c
int32_t rm_ode_band_len(size_t n, size_t kl, size_t ku, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_band_len_f32(size_t n, size_t kl, size_t ku, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `kl` | `size_t` | count | Number of lower diagonals. | Choose representable storage sizes. |
| `ku` | `size_t` | count | Number of upper diagonals. | Choose representable storage sizes. |
| `out` | `size_t *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The number of values of the storage. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `size_t`; unit: count.
- **Errors:** The size calculation saturates at SIZE_MAX on overflow. Choose a size that fits the available memory. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    size_t n;
    CHECK(rm_ode_band_len(3, 1, 1, &n, NULL));
    printf("%zu\n", n);
    return 0;
}
```

Output:

```text
12
```

- **Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.

### `rosenbrock23_fd_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

- **Call:**

```c
int32_t rm_ode_rosenbrock23_fd_work_len(size_t n, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_rosenbrock23_fd_work_len_f32(size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `out` | `size_t *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The number of values that the work space must hold. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `size_t`; unit: count.
- **Errors:** The size calculation saturates at SIZE_MAX on overflow. Choose a size that fits the available memory. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    size_t n;
    CHECK(rm_ode_rosenbrock23_fd_work_len(2, &n, NULL));
    printf("%zu\n", n);
    return 0;
}
```

Output:

```text
28
```

- **Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.

### `band_lu_factor`

- **In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

- **Call:**

```c
int32_t rm_ode_band_lu_factor(double *ab, size_t ab_len, size_t n, size_t kl, size_t ku, size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail);
int32_t rm_ode_band_lu_factor_f32(float *ab, size_t ab_len, size_t n, size_t kl, size_t ku, size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ab` | `double *` | matrix | Caller-owned band matrix; factor overwrites it, other band calls read factors. | Non-null; at least band_len(n, kl, ku) values. |
| `ab_len` | `size_t` | count | Number of elements in `ab`, not bytes. | Must cover the buffer described in this table. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `kl` | `size_t` | count | Number of lower diagonals. | Choose representable storage sizes. |
| `ku` | `size_t` | count | Number of upper diagonals. | Choose representable storage sizes. |
| `pivots` | `size_t *` | index | Caller-owned row swap indices. Factor calls write them. | Non-null; at least n values; input indices must be valid. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`, not bytes. | Must cover the buffer described in this table. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** status 0. `ab` and `pivots` hold the factors. The return type is `int32_t`: 0 means success; other codes are described in Errors below.
- **Errors:** `n` is 0 or a storage is too short (`invalid_input`). A pivot is 0 (`singular_matrix`, with the column). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Check the matrix; a unique solution requires nonzero pivots. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    double a[] = {0, 0, 4, 6, 0, 3, 3, 0};
    size_t p[2];
    CHECK(rm_ode_band_lu_factor(a, 8, 2, 1, 1, p, 2, NULL));
    printf("%.12g %.12g %zu %zu\n", a[0], a[2], p[0], p[1]);
    return 0;
}
```

Output:

```text
0 6 1 1
```

- **Method:** It does Gaussian elimination with row swaps, inside the band.

### `band_lu_solve`

- **In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

- **Call:**

```c
int32_t rm_ode_band_lu_solve(const double *ab, size_t ab_len, size_t n, size_t kl, size_t ku, const size_t *pivots, size_t pivots_len, double *b, size_t b_len, rm_ode_error_detail *detail);
int32_t rm_ode_band_lu_solve_f32(const float *ab, size_t ab_len, size_t n, size_t kl, size_t ku, const size_t *pivots, size_t pivots_len, float *b, size_t b_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ab` | `const double *` | matrix | Caller-owned band matrix; factor overwrites it, other band calls read factors. | Non-null; at least band_len(n, kl, ku) values. |
| `ab_len` | `size_t` | count | Number of elements in `ab`, not bytes. | Must cover the buffer described in this table. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `kl` | `size_t` | count | Number of lower diagonals. | Choose representable storage sizes. |
| `ku` | `size_t` | count | Number of upper diagonals. | Choose representable storage sizes. |
| `pivots` | `const size_t *` | index | Caller-owned row swap indices. Factor calls write them. | Non-null; at least n values; input indices must be valid. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`, not bytes. | Must cover the buffer described in this table. |
| `b` | `double *` | right-hand side | Caller-owned right-hand side; replaced by the solution. | Non-null; at least n writable values. |
| `b_len` | `size_t` | count | Number of elements in `b`, not bytes. | Must cover the buffer described in this table. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The answer `x` in `b`. The return type is `int32_t`: 0 means success; other codes are described in Errors below.
- **Errors:** An input is not valid (`invalid_input`): `n` is 0, a storage is too short, a pivot is out of its band. A diagonal number is 0 (`singular_matrix`). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Check the matrix; a unique solution requires nonzero pivots. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    double a[] = {0, 0, 4, 6, 0, 3, 3, 0};
    size_t p[2];
    CHECK(rm_ode_band_lu_factor(a, 8, 2, 1, 1, p, 2, NULL));
    double b[] = {10, 12};
    CHECK(rm_ode_band_lu_solve(a, 8, 2, 1, 1, p, 2, b, 2, NULL));
    printf("%.12g %.12g\n", b[0], b[1]);
    return 0;
}
```

Output:

```text
1 2
```

- **Method:** It applies the row swaps and solves forward and then backward inside the band.

### `lu_det`

- **In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

- **Call:**

```c
int32_t rm_ode_lu_det(const double *a, size_t a_len, size_t n, const size_t *pivots, size_t pivots_len, double *out, rm_ode_error_detail *detail);
int32_t rm_ode_lu_det_f32(const float *a, size_t a_len, size_t n, const size_t *pivots, size_t pivots_len, float *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const double *` | matrix | Caller-owned row-major matrix; factor overwrites it, other LU calls read factors. | Non-null; at least n*n values. |
| `a_len` | `size_t` | count | Number of elements in `a`, not bytes. | Must cover the buffer described in this table. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `pivots` | `const size_t *` | index | Caller-owned row swap indices. Factor calls write them. | Non-null; at least n values; input indices must be valid. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`, not bytes. | Must cover the buffer described in this table. |
| `out` | `double *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The determinant. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `double`; unit: matrix.
- **Errors:** `n` is 0, the factors are too short or a pivot is not less than `n` (`invalid_input`). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    double a[] = {4, 3, 6, 3};
    size_t p[2];
    CHECK(rm_ode_lu_factor(a, 4, 2, p, 2, NULL));
    double out;
    CHECK(rm_ode_lu_det(a, 4, 2, p, 2, &out, NULL));
    printf("%.12g\n", out);
    return 0;
}
```

Output:

```text
-6
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### `lu_solve_transpose`

- **In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

- **Call:**

```c
int32_t rm_ode_lu_solve_transpose(const double *a, size_t a_len, size_t n, const size_t *pivots, size_t pivots_len, double *b, size_t b_len, rm_ode_error_detail *detail);
int32_t rm_ode_lu_solve_transpose_f32(const float *a, size_t a_len, size_t n, const size_t *pivots, size_t pivots_len, float *b, size_t b_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const double *` | matrix | Caller-owned row-major matrix; factor overwrites it, other LU calls read factors. | Non-null; at least n*n values. |
| `a_len` | `size_t` | count | Number of elements in `a`, not bytes. | Must cover the buffer described in this table. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `pivots` | `const size_t *` | index | Caller-owned row swap indices. Factor calls write them. | Non-null; at least n values; input indices must be valid. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`, not bytes. | Must cover the buffer described in this table. |
| `b` | `double *` | right-hand side | Caller-owned right-hand side; replaced by the solution. | Non-null; at least n writable values. |
| `b_len` | `size_t` | count | Number of elements in `b`, not bytes. | Must cover the buffer described in this table. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The answer `x` in `b`. The return type is `int32_t`: 0 means success; other codes are described in Errors below.
- **Errors:** An input is not valid (`invalid_input`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. A diagonal number is 0 (`singular_matrix`). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Check the matrix; a unique solution requires nonzero pivots. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    double a[] = {4, 3, 6, 3};
    size_t p[2];
    CHECK(rm_ode_lu_factor(a, 4, 2, p, 2, NULL));
    double b[] = {10, 12};
    CHECK(rm_ode_lu_solve_transpose(a, 4, 2, p, 2, b, 2, NULL));
    printf("%.12g %.12g\n", b[0], b[1]);
    return 0;
}
```

Output:

```text
7 -3
```

- **Method:** It solves with the two parts in the reverse order and then undoes the row swaps.

### `band_lu_det`

- **In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

- **Call:**

```c
int32_t rm_ode_band_lu_det(const double *ab, size_t ab_len, size_t n, size_t kl, size_t ku, const size_t *pivots, size_t pivots_len, double *out, rm_ode_error_detail *detail);
int32_t rm_ode_band_lu_det_f32(const float *ab, size_t ab_len, size_t n, size_t kl, size_t ku, const size_t *pivots, size_t pivots_len, float *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ab` | `const double *` | matrix | Caller-owned band matrix; factor overwrites it, other band calls read factors. | Non-null; at least band_len(n, kl, ku) values. |
| `ab_len` | `size_t` | count | Number of elements in `ab`, not bytes. | Must cover the buffer described in this table. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `kl` | `size_t` | count | Number of lower diagonals. | Choose representable storage sizes. |
| `ku` | `size_t` | count | Number of upper diagonals. | Choose representable storage sizes. |
| `pivots` | `const size_t *` | index | Caller-owned row swap indices. Factor calls write them. | Non-null; at least n values; input indices must be valid. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`, not bytes. | Must cover the buffer described in this table. |
| `out` | `double *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The determinant. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `double`; unit: matrix.
- **Errors:** `n` is 0, a storage is too short or a pivot is out of its band (`invalid_input`). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    double a[] = {0, 0, 4, 6, 0, 3, 3, 0};
    size_t p[2];
    CHECK(rm_ode_band_lu_factor(a, 8, 2, 1, 1, p, 2, NULL));
    double out;
    CHECK(rm_ode_band_lu_det(a, 8, 2, 1, 1, p, 2, &out, NULL));
    printf("%.12g\n", out);
    return 0;
}
```

Output:

```text
-6
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### `matrix_norm1`

- **In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

- **Call:**

```c
int32_t rm_ode_matrix_norm1(const double *a, size_t a_len, size_t n, double *out, rm_ode_error_detail *detail);
int32_t rm_ode_matrix_norm1_f32(const float *a, size_t a_len, size_t n, float *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const double *` | matrix | Caller-owned row-major matrix; factor overwrites it, other LU calls read factors. | Non-null; at least n*n values. |
| `a_len` | `size_t` | count | Number of elements in `a`, not bytes. | Must cover the buffer described in this table. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `out` | `double *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** One number, the largest column sum. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `double`; unit: matrix.
- **Errors:** `n` is 0, or the storage is too short (`invalid_input`). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    double a[] = {4, 3, 6, 3};
    double out;
    CHECK(rm_ode_matrix_norm1(a, 4, 2, &out, NULL));
    printf("%.12g\n", out);
    return 0;
}
```

Output:

```text
10
```

- **Method:** It adds the absolute values in each column and takes the largest sum.

### `lu_rcond1`

- **In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

- **Call:**

```c
int32_t rm_ode_lu_rcond1(const double *a, size_t a_len, size_t n, const size_t *pivots, size_t pivots_len, double anorm, double *work, size_t work_len, double *out, rm_ode_error_detail *detail);
int32_t rm_ode_lu_rcond1_f32(const float *a, size_t a_len, size_t n, const size_t *pivots, size_t pivots_len, float anorm, float *work, size_t work_len, float *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const double *` | matrix | Caller-owned row-major matrix; factor overwrites it, other LU calls read factors. | Non-null; at least n*n values. |
| `a_len` | `size_t` | count | Number of elements in `a`, not bytes. | Must cover the buffer described in this table. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `pivots` | `const size_t *` | index | Caller-owned row swap indices. Factor calls write them. | Non-null; at least n values; input indices must be valid. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`, not bytes. | Must cover the buffer described in this table. |
| `anorm` | `double` | matrix | Largest absolute column sum of the original matrix. | Finite and at least 0. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `2*n` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `out` | `double *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** An estimate of one divided by the condition number, between 0 and 1. The return type is `int32_t`: 0 means success; other codes are described in Errors below. Output storage: `double`; unit: none.
- **Errors:** An input is not valid (`invalid_input`), including `anorm` that is not finite or is negative. A diagonal number is 0 (`singular_matrix`). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Check the matrix; a unique solution requires nonzero pivots. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    double a[] = {4, 3, 6, 3};
    size_t p[2];
    CHECK(rm_ode_lu_factor(a, 4, 2, p, 2, NULL));
    double out;
    double w[8];
    CHECK(rm_ode_lu_rcond1(a, 4, 2, p, 2, 10, w, 8, &out, NULL));
    printf("%.12g\n", out);
    return 0;
}
```

Output:

```text
0.0666666666667
```

- **Method:** It estimates the size of the inverse with at most five rounds of the Hager method.

### `fd_jacobian`

- **In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

- **Call:**

```c
int32_t rm_ode_fd_jacobian(rm_ode_rhs f, void *ctx, double t, const double *y, size_t n, const double *f0, size_t f0_len, double *jy, size_t jy_len, double *jt, size_t jt_len, double *work, size_t work_len, rm_ode_error_detail *detail);
int32_t rm_ode_fd_jacobian_f32(rm_ode_rhs_f32 f, void *ctx, float t, const float *y, size_t n, const float *f0, size_t f0_len, float *jy, size_t jy_len, float *jt, size_t jt_len, float *work, size_t work_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t` | `double` | time | Time to evaluate, or the start of a step. | Finite. |
| `y` | `const double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `f0` | `const double *` | state/time | Caller-owned rates at the start, computed before this call. | Non-null; n values. |
| `f0_len` | `size_t` | count | Number of elements in `f0`, not bytes. | Must cover the buffer described in this table. |
| `jy` | `double *` | rate/state | Caller-owned output Jacobian, row-major. | Non-null; at least n*n writable values. |
| `jy_len` | `size_t` | count | Number of elements in `jy`, not bytes. | Must cover the buffer described in this table. |
| `jt` | `double *` | rate/time | Caller-owned output partial time derivatives. | Non-null; at least n writable values. |
| `jt_len` | `size_t` | count | Number of elements in `jt`, not bytes. | Must cover the buffer described in this table. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `2*n` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The Jacobian in `jy` and the time derivative in `jt`. The return type is `int32_t`: 0 means success; other codes are described in Errors below.
- **Errors:** An input is not valid (`invalid_input`): `t` is not finite, `y` is empty or not finite, or `f0`, `jy`, `jt` or `work` is too short. A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_fd_jacobian(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, f0[] = {-1}, jy[1], jt[1], w[3];
    CHECK(rm_ode_fd_jacobian(rhs_fd_jacobian, NULL, 0, y, 1, f0, 1, jy, 1, jt, 1, w, 3, NULL));
    printf("%.12g %.12g\n", jy[0], jt[0]);
    return 0;
}
```

Output:

```text
-1 0
```

- **Method:** It makes one small change in each value and in time and divides the change of `f` by the size of the change.

### `rosenbrock23_fd`

- **In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

- **Call:**

```c
int32_t rm_ode_rosenbrock23_fd(rm_ode_rhs f, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_rosenbrock23_fd_f32(rm_ode_rhs_f32 f, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `y` | `double *` | state | Caller-owned state. Solvers replace it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State or matrix size. | At least 1 for numerical calls; length helpers permit 0. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits, as described above. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least `rosenbrock23_fd_work_len(n)` writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | Must cover the buffer described in this table. |
| `pivots` | `size_t *` | index | Caller-owned row swap indices. Factor calls write them. | Non-null; at least n values; input indices must be valid. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`, not bytes. | Must cover the buffer described in this table. |
| `out` | `rm_ode_stats *` | as result | Caller-owned result described below. | Non-null; caller owns writable output storage. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The statistics of the run. `y` holds the state at `t1`. The return type is `int32_t`: 0 means success; other codes are described in Errors below. `out` has counts `steps`, `accepted`, `rejected`, `evaluations` and `jacobians` (all `uint32_t`). Output storage: `rm_ode_stats`; unit: mixed; fields are described above.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite at the start (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). A step matrix can be singular (singular_matrix). A required null pointer or callback gives `null_pointer`. Supply valid storage and callbacks. Correct the input named in detail.field. Correct your rate callback. Raise options.max_steps or relax tolerances. Relax tolerances or check the time scale. Check the matrix; a unique solution requires nonzero pivots. The std build can return `panic` after an internal panic, or `unknown_error` for an unknown core error. See Errors for status encoding and detail.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_rosenbrock23_fd(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, w[64];
    rm_ode_options o = {1e-6, 1e-9, 0, INFINITY, 100000};
    rm_ode_stats s;
    size_t p[1];
    CHECK(rm_ode_rosenbrock23_fd(rhs_rosenbrock23_fd, NULL, 0, 1, y, 1, &o, w, 64, p, 1, &s, NULL));
    printf("%.12g\n", y[0]);
    return 0;
}
```

Output:

```text
0.367869150733
```

- **Method:** It builds the Jacobian with small changes of each value (`fd_jacobian`) and then runs the same method as `rosenbrock23`.

### `dop853_work_len`

- **In plain words:** Tells how many numbers of scratch space the DOP853 solvers need for a state of `n` values. It is 26 times `n`. The event solver needs the value for `n + 1`.

- **Call:**

```c
int32_t rm_ode_dop853_work_len(size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State size. | Any value; the result saturates. |
| `out` | `size_t *` | count | Receives the length. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the number of elements (`size_t`, count).
- **Errors:** `out` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

int main(void)
{
    size_t len;
    CHECK(rm_ode_dop853_work_len(3, &len, NULL));
    printf("%zu\n", len);
    return 0;
}
```

Output:

```text
78
```

- **Method:** It multiplies 26 by `n` and stops at the largest `size_t` on overflow.

### `dop853_step`

- **In plain words:** Makes one step of the Dormand-Prince 8(5,3) method. It gives the new state and two error vectors, which you can pass to `dop853_error_norm`. Use it when you control the step size yourself.

- **Call:**

```c
int32_t rm_ode_dop853_step(rm_ode_rhs f, void *ctx, double t, double h, const double *y, size_t n, double *k, size_t k_len, double *y_new, double *err5, double *err3, rm_ode_error_detail *detail);
int32_t rm_ode_dop853_step_f32(rm_ode_rhs_f32 f, void *ctx, float t, float h, const float *y, size_t n, float *k, size_t k_len, float *y_new, float *err5, float *err3, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t` | `double` | time | Start time. | Finite. |
| `h` | `double` | time | Step size. It may be negative. | Finite. |
| `y` | `const double *` | state | State at `t`. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `k` | `double *` | state/time | Stage storage. The first n entries hold f(t,y) on entry. | Non-null; at least 13*n values (16*n if you call `dop853_dense_prepare` next). |
| `k_len` | `size_t` | count | Number of elements in `k`. | At least 13*n. |
| `y_new` | `double *` | state | Receives the new state. | Non-null; n values. |
| `err5` | `double *` | state | Receives the fifth order error vector, with the factor h. | Non-null; n values. |
| `err3` | `double *` | state | Receives the third order error vector, with the factor h. | Non-null; n values. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y_new`, `err5` and `err3` hold n values each.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite (`non_finite_value`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_dop853_step(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double k[16] = {-1}, y0[] = {1}, y1[1], e5[1], e3[1], rc[7], at[1], norm;
    (void)rc; (void)at; (void)norm;
    CHECK(rm_ode_dop853_step(rhs_dop853_step, NULL, 0, 0.2, y0, 1, k, 16, y1, e5, e3, NULL));
    printf("%.12g\n", y1[0]);
    return 0;
}
```

Output:

```text
0.818730753078
```

- **Method:** It evaluates 12 new stages and combines them with the 8th order weights and the two error rules.

### `dop853_error_norm`

- **In plain words:** Turns the two error vectors of a step into one number. The step is accepted when the number is at most 1.

- **Call:**

```c
int32_t rm_ode_dop853_error_norm(const double *err5, const double *err3, const double *y0, const double *y1, size_t n, double atol, double rtol, double *out, rm_ode_error_detail *detail);
int32_t rm_ode_dop853_error_norm_f32(const float *err5, const float *err3, const float *y0, const float *y1, size_t n, float atol, float rtol, float *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `err5` | `const double *` | state | Fifth order error vector of the step. | Non-null; n values. |
| `err3` | `const double *` | state | Third order error vector of the step. | Non-null; n values. |
| `y0` | `const double *` | state | State at the start. | Non-null; n values. |
| `y1` | `const double *` | state | State at the end. | Non-null; n values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `atol` | `double` | state | Absolute tolerance. | Non-negative. |
| `rtol` | `double` | none | Relative tolerance. | Non-negative. |
| `out` | `double *` | none | Receives the norm. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the norm (`double`, no unit).
- **Errors:** A pointer is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_dop853_error_norm(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double k[16] = {-1}, y0[] = {1}, y1[1], e5[1], e3[1], rc[7], at[1], norm;
    (void)rc; (void)at; (void)norm;
    CHECK(rm_ode_dop853_step(rhs_dop853_error_norm, NULL, 0, 0.2, y0, 1, k, 16, y1, e5, e3, NULL));
    CHECK(rm_ode_dop853_error_norm(e5, e3, y0, y1, 1, 1e-9, 1e-6, &norm, NULL));
    printf("%d\n", norm < 1.0);
    return 0;
}
```

Output:

```text
1
```

- **Method:** It scales each entry by `atol + rtol * max(|y0|, |y1|)`, then it divides the 5th order sum of squares by the root of the combined sum.

### `dop853_dense_prepare`

- **In plain words:** Prepares values between the two ends of the step that you just made, so that `dop853_dense_eval` can give the state at any time inside it. It calls `f` three more times.

- **Call:**

```c
int32_t rm_ode_dop853_dense_prepare(rm_ode_rhs f, void *ctx, double t, double h, const double *y, size_t n, const double *y_new, double *k, size_t k_len, double *rc, size_t rc_len, rm_ode_error_detail *detail);
int32_t rm_ode_dop853_dense_prepare_f32(rm_ode_rhs_f32 f, void *ctx, float t, float h, const float *y, size_t n, const float *y_new, float *k, size_t k_len, float *rc, size_t rc_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t` | `double` | time | Start time of the step. | Finite. |
| `h` | `double` | time | Step size. | Finite. |
| `y` | `const double *` | state | State at `t`. | Non-null; n values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `y_new` | `const double *` | state | State at `t + h` from `dop853_step`. | Non-null; n values. |
| `k` | `double *` | state/time | The stages of `dop853_step`; three more are added. | Non-null; at least 16*n values. |
| `k_len` | `size_t` | count | Number of elements in `k`. | At least 16*n. |
| `rc` | `double *` | state | Receives the 7 dense vectors. | Non-null; at least 7*n values. |
| `rc_len` | `size_t` | count | Number of elements in `rc`. | At least 7*n. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `rc` holds 7 vectors of n values.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite (`non_finite_value`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_dop853_dense_prepare(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double k[16] = {-1}, y0[] = {1}, y1[1], e5[1], e3[1], rc[7], at[1], norm;
    (void)rc; (void)at; (void)norm;
    CHECK(rm_ode_dop853_step(rhs_dop853_dense_prepare, NULL, 0, 0.2, y0, 1, k, 16, y1, e5, e3, NULL));
    CHECK(rm_ode_dop853_dense_prepare(rhs_dop853_dense_prepare, NULL, 0, 0.2, y0, 1, y1, k, 16, rc, 7, NULL));
    printf("%.12g\n", rc[0]);
    return 0;
}
```

Output:

```text
-0.181269246922
```

- **Method:** It forms the difference of the states, the Hermite remainders and four weighted sums of the 16 stages.

### `dop853_dense_eval`

- **In plain words:** Gives the state at a time inside the step that `dop853_dense_prepare` has prepared. It makes no call of `f`.

- **Call:**

```c
int32_t rm_ode_dop853_dense_eval(double t0, double h, const double *y0, size_t n, const double *rc, size_t rc_len, double t, double *out, size_t out_len, rm_ode_error_detail *detail);
int32_t rm_ode_dop853_dense_eval_f32(float t0, float h, const float *y0, size_t n, const float *rc, size_t rc_len, float t, float *out, size_t out_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t0` | `double` | time | Start time of the step. | Finite. |
| `h` | `double` | time | Step size. | Non-zero. |
| `y0` | `const double *` | state | State at `t0`. | Non-null; n values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `rc` | `const double *` | state | Vectors from `dop853_dense_prepare`. | Non-null; at least 7*n values. |
| `rc_len` | `size_t` | count | Number of elements in `rc`. | At least 7*n. |
| `t` | `double` | time | Time to evaluate. Use a value between `t0` and `t0 + h`. | Finite. |
| `out` | `double *` | state | Receives the state. | Non-null; at least n values. |
| `out_len` | `size_t` | count | Number of elements in `out`. | At least n. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` holds n values.
- **Errors:** `rc_len` or `out_len` is too short (`invalid_input`, with the name of the input). A pointer is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_dop853_dense_eval(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double k[16] = {-1}, y0[] = {1}, y1[1], e5[1], e3[1], rc[7], at[1], norm;
    (void)rc; (void)at; (void)norm;
    CHECK(rm_ode_dop853_step(rhs_dop853_dense_eval, NULL, 0, 0.2, y0, 1, k, 16, y1, e5, e3, NULL));
    CHECK(rm_ode_dop853_dense_prepare(rhs_dop853_dense_eval, NULL, 0, 0.2, y0, 1, y1, k, 16, rc, 7, NULL));
    CHECK(rm_ode_dop853_dense_eval(0, 0.2, y0, 1, rc, 7, 0.1, at, 1, NULL));
    printf("%.10f %.10f\n", at[0], exp(-0.1));
    return 0;
}
```

Output:

```text
0.9048374180 0.9048374180
```

- **Method:** It evaluates a polynomial of order 7 in `(t - t0) / h`.

### `dop853_solve`

- **In plain words:** Follows the state from `t0` to `t1` with the Dormand-Prince 8(5,3) method and chooses its own step sizes. Use it for smooth problems that need small errors.

- **Call:**

```c
int32_t rm_ode_dop853_solve(rm_ode_rhs f, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_dop853_solve_f32(rm_ode_rhs_f32 f, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least 26*n writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | At least 26*n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` has the counters `steps`, `accepted`, `rejected`, `evaluations` and `jacobians`.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_dop853_solve(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, w[26];
    rm_ode_options o = {1e-10, 1e-12, 0, INFINITY, 100000};
    rm_ode_stats s;
    CHECK(rm_ode_dop853_solve(rhs_dop853_solve, NULL, 0, 1, y, 1, &o, w, 26, &s, NULL));
    printf("%.10f %.10f\n", y[0], exp(-1.0));
    return 0;
}
```

Output:

```text
0.3678794412 0.3678794412
```

- **Method:** It uses 12 stages for each step. The step size follows the exponent -1/8 of the error norm.

### `dop853_solve_dense`

- **In plain words:** Follows the state and gives it at the times that you list. Use it for a table of results.

- **Call:**

```c
int32_t rm_ode_dop853_solve_dense(rm_ode_rhs f, void *ctx, double t0, double *y, size_t n, const double *t_out, size_t t_out_len, double *y_out, size_t y_out_len, const rm_ode_options *options, double *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_dop853_solve_dense_f32(rm_ode_rhs_f32 f, void *ctx, float t0, float *y, size_t n, const float *t_out, size_t t_out_len, float *y_out, size_t y_out_len, const rm_ode_options_f32 *options, float *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `y` | `double *` | state | Caller-owned state; it holds the state at the last time after the call. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `t_out` | `const double *` | time | Output times in order. They must all lie on one side of `t0`. | Non-null; finite. |
| `t_out_len` | `size_t` | count | Number of output times. | At least 1. |
| `y_out` | `double *` | state | Receives n values for each output time. | Non-null. |
| `y_out_len` | `size_t` | count | Number of elements in `y_out`. | At least n times `t_out_len`. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. Contents may change. | Non-null; at least 26*n writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | At least 26*n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y_out` holds the states grouped by output time; `out` has the counters.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). The other errors are as for `dop853_solve`.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_dop853_solve_dense(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = y[1]; dy[1] = -y[0]; }
int main(void)
{
    double y[] = {1, 0}, w[52], ts[] = {1, 2}, out[4];
    rm_ode_options o = {1e-10, 1e-12, 0, INFINITY, 100000};
    rm_ode_stats s;
    CHECK(rm_ode_dop853_solve_dense(rhs_dop853_solve_dense, NULL, 0, y, 2, ts, 2, out, 4, &o, w, 52, &s, NULL));
    printf("%.8f %.8f\n", out[0], out[2]);
    return 0;
}
```

Output:

```text
0.54030231 -0.41614684
```

- **Method:** It takes adaptive steps and evaluates the dense output of order 7 inside the steps that hold an output time.

### `dop853_solve_event`

- **In plain words:** Follows the state until the event function changes its sign, and tells the time of that change. Use it to find when a value crosses zero.

- **Call:**

```c
int32_t rm_ode_dop853_solve_event(rm_ode_rhs f, rm_ode_event_fn g, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, rm_ode_event *out, rm_ode_error_detail *detail);
int32_t rm_ode_dop853_solve_event_f32(rm_ode_rhs_f32 f, rm_ode_event_fn_f32 g, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, rm_ode_event_f32 *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `g` | `rm_ode_event_fn` | user choice | Callback that returns the event value. | Non-null; return a finite value. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state; it holds the state at the event or at `t1`. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least 26*(n+1) writable values. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least 26*(n+1). |
| `out` | `rm_ode_event *` | as result | Caller-owned result. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** An `rm_ode_event`: `t` is the event time or `t1`, `found` is nonzero for an event, and `stats` has the counters. The return type is `int32_t`: 0 means success.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). The other errors are as for `dop853_solve`.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"
#define CHECK(call) do { if ((call) != 0) return 1; } while (0)

static void rhs_dop853_solve_event(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = y[1]; dy[1] = -y[0]; }
static double event_dop853_solve_event(double t, const double *y, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; return y[0]; }
int main(void)
{
    double y[] = {1, 0}, w[78];
    rm_ode_options o = {1e-10, 1e-12, 0, INFINITY, 100000};
    rm_ode_event ev;
    CHECK(rm_ode_dop853_solve_event(rhs_dop853_solve_event, event_dop853_solve_event, NULL, 0, 3, y, 2, &o, w, 78, &ev, NULL));
    printf("%d %.8f\n", (int)ev.found, ev.t);
    return 0;
}
```

Output:

```text
1 1.57079633
```

- **Method:** It takes adaptive steps, and for a step with a sign change it finds the zero of the dense output of order 7.

### `radau5_work_len`

- **In plain words:** Tells how many numbers of scratch space the Radau IIA solvers with a Jacobian callback need for a state of `n` values. It is 6 times `n` squared plus 16 times `n`.

- **Call:**

```c
int32_t rm_ode_radau5_work_len(size_t n, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_radau5_work_len_f32(size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State size. | Any value; the result saturates. |
| `out` | `size_t *` | count | Receives the length. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the number of elements (`size_t`, count).
- **Errors:** `out` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include "ricemath_ode.h"

int main(void)
{
    size_t len;
    if (rm_ode_radau5_work_len(3, &len, NULL) != 0) return 1;
    printf("%zu\n", len);
    return 0;
}
```

Output:

```text
102
```

- **Method:** The scratch space holds the Newton matrices of order `n` and `2 n`, the stage increments and the collocation data.

### `radau5_fd_work_len`

- **In plain words:** Tells how many numbers of scratch space the Radau IIA solvers need when the library makes the Jacobian by finite differences. It is the length of `radau5_work_len` plus 3 times `n`.

- **Call:**

```c
int32_t rm_ode_radau5_fd_work_len(size_t n, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_radau5_fd_work_len_f32(size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State size. | Any value; the result saturates. |
| `out` | `size_t *` | count | Receives the length. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the number of elements (`size_t`, count).
- **Errors:** `out` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include "ricemath_ode.h"

int main(void)
{
    size_t len;
    if (rm_ode_radau5_fd_work_len(3, &len, NULL) != 0) return 1;
    printf("%zu\n", len);
    return 0;
}
```

Output:

```text
111
```

- **Method:** The 3 extra rows of `n` values hold the perturbed states and rates of the difference quotient.

### `radau5_tableau`

- **In plain words:** Gives the nodes `c` and the matrix `A` of the Radau IIA method of order 5. Use it to check the method or to build your own code on it.

- **Call:**

```c
int32_t rm_ode_radau5_tableau(double *c, double *a, rm_ode_error_detail *detail);
int32_t rm_ode_radau5_tableau_f32(float *c, float *a, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double *` | fraction of a step | Receives the 3 nodes. | Non-null; 3 writable values. |
| `a` | `double *` | none | Receives the 3 by 3 matrix, row by row. | Non-null; 9 writable values. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `c` has the nodes and `a` the matrix.
- **Errors:** `c` or `a` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include "ricemath_ode.h"

int main(void)
{
    double c[3], a[9];
    if (rm_ode_radau5_tableau(c, a, NULL) != 0) return 1;
    printf("%.6f %.6f %.6f\n", c[0], c[1], c[2]);
    printf("%.6f\n", a[6] + a[7] + a[8]);
    return 0;
}
```

Output:

```text
0.155051 0.644949 1.000000
1.000000
```

- **Method:** The nodes are the zeros of the right Radau polynomial. Each entry of `A` is the integral of a Lagrange basis function up to a node.

### `radau5_interp`

- **In plain words:** Gives the state inside an accepted Radau step from the collocation polynomial. Use it with the observer to get a smooth curve.

- **Call:**

```c
int32_t rm_ode_radau5_interp(double theta, const double *y0, size_t y0_len, const double *z, size_t z_len, double *out, size_t out_len, rm_ode_error_detail *detail);
int32_t rm_ode_radau5_interp_f32(float theta, const float *y0, size_t y0_len, const float *z, size_t z_len, float *out, size_t out_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `theta` | `double` | fraction of a step | Position in the step: 0 is the start, 1 is the end. | Finite. |
| `y0` | `const double *` | state | State at the start of the step. | Non-null; `y0_len` values. |
| `y0_len` | `size_t` | count | State size `n`. | At least 1. |
| `z` | `const double *` | state | The 3 stage increments, stage by stage. | Non-null; `z_len` values. |
| `z_len` | `size_t` | count | Number of values in `z`. | Exactly 3 times `y0_len`. |
| `out` | `double *` | state | Receives the state at `theta`. | Non-null; `out_len` writable values. |
| `out_len` | `size_t` | count | Number of values in `out`. | Exactly `y0_len`. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` has the state at `theta`.
- **Errors:** A pointer is NULL (`null_pointer`). A length is wrong or `theta` is not finite (`invalid_input`).
- **Example:**

```c
#include <stdio.h>
#include "ricemath_ode.h"

int main(void)
{
    double y0[] = {1}, z[] = {0.1, 0.2, 0.3}, out[1];
    if (rm_ode_radau5_interp(1.0, y0, 1, z, 3, out, 1, NULL) != 0) return 1;
    printf("%.6f\n", out[0]);
    return 0;
}
```

Output:

```text
1.300000
```

- **Method:** The polynomial of degree 3 passes through `y0` and the three stage values. At `theta = 1` it gives the new state.

### `radau5`

- **In plain words:** Follows a stiff state from `t0` to `t1` with the Radau IIA method of order 5 and chooses its own step sizes. You give the Jacobian. Use it for stiff problems that need small errors.

- **Call:**

```c
int32_t rm_ode_radau5(rm_ode_rhs f, rm_ode_jacobian jac, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_radau5_f32(rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `jac` | `rm_ode_jacobian` | rate/state | Callback that writes the Jacobian `df/dy`, row by row, `n * n` values. | Non-null. |
| `ctx` | `void *` | none | Your callback context. The library passes it unchanged. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Caller-owned tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least `radau5_work_len(n)` values. |
| `work_len` | `size_t` | count | Number of elements in `work`, not bytes. | At least 6*n*n + 16*n. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least 3*n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least 3*n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` has the counters `steps`, `accepted`, `rejected`, `evaluations` and `jacobians`.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). A callback must not unwind or longjmp out of the call.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void rhs_radau5(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
static void jac_radau5(double t, const double *y, double *j, size_t n, void *ctx)
{ (void)t; (void)y; (void)n; (void)ctx; j[0] = -1.0; }
int main(void)
{
    double y[] = {1}, w[22];
    size_t p[3];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_radau5(rhs_radau5, jac_radau5, NULL, 0, 1, y, 1, &o, w, 22, p, 3, &s, NULL) != 0) return 1;
    printf("%.3f\n", y[0]);
    return 0;
}
```

Output:

```text
0.368
```

- **Method:** Each step solves one real system of order `n` and one of order `2 n` per Newton iteration. The step size follows the exponent -1/4 of the error norm.

### `radau5_observe`

- **In plain words:** Does the same as `radau5` and calls your observer after each accepted step. Use it to record the path or to build dense output with `radau5_interp`.

- **Call:**

```c
int32_t rm_ode_radau5_observe(rm_ode_rhs f, rm_ode_jacobian jac, rm_ode_radau_observer observe, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_radau5_observe_f32(rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac, rm_ode_radau_observer_f32 observe, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `jac` | `rm_ode_jacobian` | rate/state | Callback that writes the Jacobian, row by row. | Non-null. |
| `observe` | `rm_ode_radau_observer` | mixed | Gets `t0`, `t1`, the start state `y0` and the `3 n` stage increments `z` of each accepted step. | Non-null. |
| `ctx` | `void *` | none | Your context for all callbacks. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least `radau5_work_len(n)` values. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least 6*n*n + 16*n. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least 3*n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least 3*n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` has the final state and `out` the counters.
- **Errors:** The same as `radau5`. The observer must not unwind or longjmp out of the call.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void rhs_radau5_observe(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
static void jac_radau5_observe(double t, const double *y, double *j, size_t n, void *ctx)
{ (void)t; (void)y; (void)n; (void)ctx; j[0] = -1.0; }
static void see_radau5_observe(double t0, double t1, const double *y0, const double *z, size_t n, void *ctx)
{ (void)t0; (void)t1; (void)y0; (void)z; (void)n; ++*(unsigned *)ctx; }
int main(void)
{
    double y[] = {1}, w[22];
    size_t p[3];
    unsigned seen = 0;
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_radau5_observe(rhs_radau5_observe, jac_radau5_observe, see_radau5_observe, &seen, 0, 1, y, 1, &o, w, 22, p, 3, &s, NULL) != 0) return 1;
    printf("%.3f %d\n", y[0], seen == s.accepted);
    return 0;
}
```

Output:

```text
0.368 1
```

- **Method:** The same as `radau5`. The observer runs once for each accepted step, in time order.

### `radau5_mass`

- **In plain words:** Solves `M y' = f(t, y)` with a mass matrix `M` and the Radau IIA method. A singular `M` gives equations of index 1.

- **Call:**

```c
int32_t rm_ode_radau5_mass(rm_ode_rhs f, rm_ode_jacobian jac, const double *mass, size_t mass_len, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_radau5_mass_f32(rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac, const float *mass, size_t mass_len, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes `f(t, y)`. | Non-null; write n values. |
| `jac` | `rm_ode_jacobian` | rate/state | Callback that writes the Jacobian of `f`, row by row. | Non-null. |
| `mass` | `const double *` | none | The mass matrix, row by row. | Non-null; finite values. |
| `mass_len` | `size_t` | count | Number of values in `mass`. | Exactly `n * n`. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least `radau5_work_len(n)` values. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least 6*n*n + 16*n. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least 3*n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least 3*n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` has the final state and `out` the counters.
- **Errors:** The same as `radau5`. A `mass_len` other than `n * n` gives `invalid_input` with the name `mass`.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void rhs_radau5_mass(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -2.0 * y[0]; }
static void jac_radau5_mass(double t, const double *y, double *j, size_t n, void *ctx)
{ (void)t; (void)y; (void)n; (void)ctx; j[0] = -2.0; }
int main(void)
{
    double y[] = {1}, m[] = {2}, w[22];
    size_t p[3];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_radau5_mass(rhs_radau5_mass, jac_radau5_mass, m, 1, NULL, 0, 1, y, 1, &o, w, 22, p, 3, &s, NULL) != 0) return 1;
    printf("%.3f\n", y[0]);
    return 0;
}
```

Output:

```text
0.368
```

- **Method:** The Newton matrix is `(gamma / h) M - J`. With `M = 2` and `f = -2 y` the equation is `y' = -y`, so the result is `exp(-1)`.

### `radau5_fd`

- **In plain words:** Does the same as `radau5` but makes the Jacobian itself by finite differences. Use it when you have no formula for the Jacobian.

- **Call:**

```c
int32_t rm_ode_radau5_fd(rm_ode_rhs f, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_radau5_fd_f32(rm_ode_rhs_f32 f, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least `radau5_fd_work_len(n)` values. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least 6*n*n + 19*n. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least 3*n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least 3*n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` has the final state and `out` the counters.
- **Errors:** The same as `radau5`.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void rhs_radau5_fd(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, w[25];
    size_t p[3];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_radau5_fd(rhs_radau5_fd, NULL, 0, 1, y, 1, &o, w, 25, p, 3, &s, NULL) != 0) return 1;
    printf("%.3f\n", y[0]);
    return 0;
}
```

Output:

```text
0.368
```

- **Method:** The same as `radau5`. The Jacobian comes from forward differences of `f`.

### `radau5_mass_fd`

- **In plain words:** Solves `M y' = f(t, y)` with the Radau IIA method and makes the Jacobian by finite differences.

- **Call:**

```c
int32_t rm_ode_radau5_mass_fd(rm_ode_rhs f, const double *mass, size_t mass_len, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_radau5_mass_fd_f32(rm_ode_rhs_f32 f, const float *mass, size_t mass_len, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes `f(t, y)`. | Non-null; write n values. |
| `mass` | `const double *` | none | The mass matrix, row by row. | Non-null; finite values. |
| `mass_len` | `size_t` | count | Number of values in `mass`. | Exactly `n * n`. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least `radau5_fd_work_len(n)` values. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least 6*n*n + 19*n. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least 3*n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least 3*n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` has the final state and `out` the counters.
- **Errors:** The same as `radau5_mass`.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void rhs_radau5_mass_fd(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -2.0 * y[0]; }
int main(void)
{
    double y[] = {1}, m[] = {2}, w[25];
    size_t p[3];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_radau5_mass_fd(rhs_radau5_mass_fd, m, 1, NULL, 0, 1, y, 1, &o, w, 25, p, 3, &s, NULL) != 0) return 1;
    printf("%.3f\n", y[0]);
    return 0;
}
```

Output:

```text
0.368
```

- **Method:** The same as `radau5_mass`, with a difference quotient for the Jacobian.

### `bdf_work_len`

- **In plain words:** Tells how many numbers of scratch space the BDF solvers with a Jacobian callback need for a state of `n` values. It is 2 times `n` squared plus 23 times `n`.

- **Call:**

```c
int32_t rm_ode_bdf_work_len(size_t n, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_bdf_work_len_f32(size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State size. | Any value; the result saturates. |
| `out` | `size_t *` | count | Receives the length. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the number of elements (`size_t`, count).
- **Errors:** `out` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include "ricemath_ode.h"

int main(void)
{
    size_t len;
    if (rm_ode_bdf_work_len(3, &len, NULL) != 0) return 1;
    printf("%zu\n", len);
    return 0;
}
```

Output:

```text
87
```

- **Method:** The scratch space holds the Newton matrix and its factors, and the backward differences up to order 5.

### `bdf_fd_work_len`

- **In plain words:** Tells how many numbers of scratch space the BDF solver needs when the library makes the Jacobian by finite differences. It is the length of `bdf_work_len` plus 3 times `n`.

- **Call:**

```c
int32_t rm_ode_bdf_fd_work_len(size_t n, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_bdf_fd_work_len_f32(size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State size. | Any value; the result saturates. |
| `out` | `size_t *` | count | Receives the length. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the number of elements (`size_t`, count).
- **Errors:** `out` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include "ricemath_ode.h"

int main(void)
{
    size_t len;
    if (rm_ode_bdf_fd_work_len(3, &len, NULL) != 0) return 1;
    printf("%zu\n", len);
    return 0;
}
```

Output:

```text
96
```

- **Method:** The 3 extra rows of `n` values hold the perturbed states and rates of the difference quotient.

### `bdf_band_work_len`

- **In plain words:** Tells how many numbers of scratch space the banded BDF solver needs for `n` values and a band with `kl` lower and `ku` upper diagonals.

- **Call:**

```c
int32_t rm_ode_bdf_band_work_len(size_t n, size_t kl, size_t ku, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_bdf_band_work_len_f32(size_t n, size_t kl, size_t ku, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State size. | Any value; the result saturates. |
| `kl` | `size_t` | count | Number of lower diagonals. | Any value. |
| `ku` | `size_t` | count | Number of upper diagonals. | Any value. |
| `out` | `size_t *` | count | Receives the length. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the number of elements (`size_t`, count).
- **Errors:** `out` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include "ricemath_ode.h"

int main(void)
{
    size_t len;
    if (rm_ode_bdf_band_work_len(3, 1, 1, &len, NULL) != 0) return 1;
    printf("%zu\n", len);
    return 0;
}
```

Output:

```text
93
```

- **Method:** The length is 2 times the band storage plus 23 times `n`. The band storage has `2 kl + ku + 1` rows of `n` values.

### `bdf_interp`

- **In plain words:** Gives the state inside an accepted BDF step from the backward differences. Use it with the observer to get a smooth curve.

- **Call:**

```c
int32_t rm_ode_bdf_interp(double s, size_t order, const double *d, size_t d_len, double *out, size_t out_len, rm_ode_error_detail *detail);
int32_t rm_ode_bdf_interp_f32(float s, size_t order, const float *d, size_t d_len, float *out, size_t out_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` | fraction of a step | Position `(t - t1) / (t1 - t0)`. 0 is the end of the step, -1 is its start. | Finite. |
| `order` | `size_t` | count | Order of the step. | 1 to 5. |
| `d` | `const double *` | state | The `order + 1` rows of `n` backward differences at `t1`. | Non-null; `d_len` values. |
| `d_len` | `size_t` | count | Number of values in `d`. | `(order + 1) * out_len`. |
| `out` | `double *` | state | Receives the state at `s`. | Non-null; `out_len` writable values. |
| `out_len` | `size_t` | count | State size `n`. | At least 1. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` has the state at `s`.
- **Errors:** A pointer is NULL (`null_pointer`). The order or a length is wrong, or `s` is not finite (`invalid_input`).
- **Example:**

```c
#include <stdio.h>
#include "ricemath_ode.h"

int main(void)
{
    double d[] = {2.0, 0.5}, out[1];
    if (rm_ode_bdf_interp(-1.0, 1, d, 2, out, 1, NULL) != 0) return 1;
    printf("%.6f\n", out[0]);
    return 0;
}
```

Output:

```text
1.500000
```

- **Method:** The polynomial of degree `order` through the last `order + 1` states, written with backward differences.

### `bdf`

- **In plain words:** Follows a stiff state from `t0` to `t1` with the BDF method of variable order 1 to 5 and chooses its own step sizes and order. You give the Jacobian. Use it for large stiff systems with loose tolerances.

- **Call:**

```c
int32_t rm_ode_bdf(rm_ode_rhs f, rm_ode_jacobian jac, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_bdf_f32(rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `jac` | `rm_ode_jacobian` | rate/state | Callback that writes the Jacobian `df/dy`, row by row, `n * n` values. | Non-null. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. Backward solves are allowed. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least `bdf_work_len(n)` values. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least 2*n*n + 23*n. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` has the counters `steps`, `accepted`, `rejected`, `evaluations` and `jacobians`.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). A callback must not unwind or longjmp out of the call.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void rhs_bdf(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
static void jac_bdf(double t, const double *y, double *j, size_t n, void *ctx)
{ (void)t; (void)y; (void)n; (void)ctx; j[0] = -1.0; }
int main(void)
{
    double y[] = {1}, w[25];
    size_t p[1];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_bdf(rhs_bdf, jac_bdf, NULL, 0, 1, y, 1, &o, w, 25, p, 1, &s, NULL) != 0) return 1;
    printf("%.3f\n", y[0]);
    return 0;
}
```

Output:

```text
0.368
```

- **Method:** The method of order `k` uses `k` backward differences. A simplified Newton iteration solves each step; the Jacobian and its factors are kept over many steps.

### `bdf_observe`

- **In plain words:** Does the same as `bdf` and calls your observer after each accepted step. Use it to record the path or to build dense output with `bdf_interp`.

- **Call:**

```c
int32_t rm_ode_bdf_observe(rm_ode_rhs f, rm_ode_jacobian jac, rm_ode_bdf_observer observe, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_bdf_observe_f32(rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac, rm_ode_bdf_observer_f32 observe, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `jac` | `rm_ode_jacobian` | rate/state | Callback that writes the Jacobian, row by row. | Non-null. |
| `observe` | `rm_ode_bdf_observer` | mixed | Gets `t0`, `t1`, the order and the `order + 1` rows of backward differences of each accepted step. | Non-null. |
| `ctx` | `void *` | none | Your context for all callbacks. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least `bdf_work_len(n)` values. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least 2*n*n + 23*n. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` has the final state and `out` the counters.
- **Errors:** The same as `bdf`. The observer must not unwind or longjmp out of the call.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void rhs_bdf_observe(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
static void jac_bdf_observe(double t, const double *y, double *j, size_t n, void *ctx)
{ (void)t; (void)y; (void)n; (void)ctx; j[0] = -1.0; }
static void see_bdf_observe(double t0, double t1, size_t order, const double *d, size_t n, void *ctx)
{ (void)t0; (void)t1; (void)order; (void)d; (void)n; ++*(unsigned *)ctx; }
int main(void)
{
    double y[] = {1}, w[25];
    size_t p[1];
    unsigned seen = 0;
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_bdf_observe(rhs_bdf_observe, jac_bdf_observe, see_bdf_observe, &seen, 0, 1, y, 1, &o, w, 25, p, 1, &s, NULL) != 0) return 1;
    printf("%.3f %d\n", y[0], seen == s.accepted);
    return 0;
}
```

Output:

```text
0.368 1
```

- **Method:** The same as `bdf`. The observer runs once for each accepted step, in time order.

### `bdf_fd`

- **In plain words:** Does the same as `bdf` but makes the Jacobian itself by finite differences. Use it when you have no formula for the Jacobian.

- **Call:**

```c
int32_t rm_ode_bdf_fd(rm_ode_rhs f, void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_bdf_fd_f32(rm_ode_rhs_f32 f, void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least `bdf_fd_work_len(n)` values. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least 2*n*n + 26*n. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` has the final state and `out` the counters.
- **Errors:** The same as `bdf`.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void rhs_bdf_fd(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
int main(void)
{
    double y[] = {1}, w[28];
    size_t p[1];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_bdf_fd(rhs_bdf_fd, NULL, 0, 1, y, 1, &o, w, 28, p, 1, &s, NULL) != 0) return 1;
    printf("%.3f\n", y[0]);
    return 0;
}
```

Output:

```text
0.368
```

- **Method:** The same as `bdf`. The Jacobian comes from forward differences of `f`.

### `bdf_band`

- **In plain words:** Does the same as `bdf` for a Jacobian with `kl` lower and `ku` upper diagonals. Use it for large systems where most of the Jacobian is zero.

- **Call:**

```c
int32_t rm_ode_bdf_band(rm_ode_rhs f, rm_ode_jacobian jac, void *ctx, size_t kl, size_t ku, double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_bdf_band_f32(rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac, void *ctx, size_t kl, size_t ku, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `jac` | `rm_ode_jacobian` | rate/state | Callback that writes the Jacobian in band form: `df_i/dy_j` goes to `ab[(kl + ku + i - j) + j * (2 * kl + ku + 1)]`. | Non-null. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `kl` | `size_t` | count | Number of lower diagonals. | Less than `n`. |
| `ku` | `size_t` | count | Number of upper diagonals. | Less than `n`. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least `bdf_band_work_len(n, kl, ku)` values. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least the band work length. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` has the final state and `out` the counters.
- **Errors:** The same as `bdf`. A band that is too wide gives `invalid_input`.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void rhs_bdf_band(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; dy[1] = -2.0 * y[1]; }
static void jac_bdf_band(double t, const double *y, double *ab, size_t n, void *ctx)
{ (void)t; (void)y; (void)n; (void)ctx; ab[0] = -1.0; ab[1] = -2.0; }
int main(void)
{
    double y[] = {1, 1}, w[52];
    size_t p[2];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_bdf_band(rhs_bdf_band, jac_bdf_band, NULL, 0, 0, 0, 1, y, 2, &o, w, 52, p, 2, &s, NULL) != 0) return 1;
    printf("%.3f %.3f\n", y[0], y[1]);
    return 0;
}
```

Output:

```text
0.368 0.135
```

- **Method:** The same as `bdf`, with a banded LU factorisation of the Newton matrix.

### `bdf_fixed`

- **In plain words:** Takes a fixed number of steps of equal size with a fixed BDF order. Use it to measure the order of the method or to make your own step control.

- **Call:**

```c
int32_t rm_ode_bdf_fixed(size_t order, uint32_t steps, rm_ode_rhs f, rm_ode_jacobian jac, void *ctx, double t0, double h, const double *hist, size_t hist_len, double *y, size_t n, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail);
int32_t rm_ode_bdf_fixed_f32(size_t order, uint32_t steps, rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac, void *ctx, float t0, float h, const float *hist, size_t hist_len, float *y, size_t n, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `size_t` | count | Order of the method. | 1 to 5. |
| `steps` | `uint32_t` | count | Number of steps to take. | Any value. |
| `f` | `rm_ode_rhs` | state/time | Callback that writes the rate of change. | Non-null; write n rates. |
| `jac` | `rm_ode_jacobian` | rate/state | Callback that writes the Jacobian, row by row. | Non-null. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `t0` | `double` | time | Time of the first given state, the first row of `hist`. | Finite. |
| `h` | `double` | time | Step size. | Finite, not zero. |
| `hist` | `const double *` | state | The `order + 1` given states at `t0`, `t0 + h`, and so on, one after the other, the oldest first. | Non-null; finite values. |
| `hist_len` | `size_t` | count | Number of values in `hist`. | At least `(order + 1) * n`. |
| `y` | `double *` | state | Receives the state after the last step. | Non-null; n writable values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least `bdf_work_len(n)` values. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least 2*n*n + 23*n. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` has the state after `steps` steps.
- **Errors:** The order is not 1 to 5 (`invalid_input`, name `order`). `hist` is too short (`invalid_input`, name `hist`). A pointer is NULL (`null_pointer`). The Newton iteration does not converge (`too_many_steps`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void rhs_bdf_fixed(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
static void jac_bdf_fixed(double t, const double *y, double *j, size_t n, void *ctx)
{ (void)t; (void)y; (void)n; (void)ctx; j[0] = -1.0; }
int main(void)
{
    double hist[2], y[1], w[25];
    size_t p[1];
    hist[0] = 1.0;
    hist[1] = exp(-0.1);
    if (rm_ode_bdf_fixed(1, 9, rhs_bdf_fixed, jac_bdf_fixed, NULL, 0.0, 0.1, hist, 2, y, 1, w, 25, p, 1, NULL) != 0) return 1;
    printf("%.2f\n", y[0]);
    return 0;
}
```

Output:

```text
0.38
```

- **Method:** Each step solves the BDF equation with a Newton iteration. Order 1 is the implicit Euler method.

### `dae_work_len`

- **In plain words:** Tells how many numbers of scratch space the DAE solvers with a Jacobian callback need for `n` states. It is `n` squared plus 24 times `n`. The pivot space needs `n` entries.

- **Call:**

```c
int32_t rm_ode_dae_work_len(size_t n, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_work_len_f32(size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State size. | At least 1. |
| `out` | `size_t *` | count | Receives the length. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the number of elements (`size_t`, count).
- **Errors:** `out` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

int main(void)
{
    size_t len;
    if (rm_ode_dae_work_len(3, &len, NULL) != 0) return 1;
    printf("%zu\n", len);
    return 0;
}
```

Output:

```text
81
```

- **Method:** The scratch space holds the Newton matrix and its factors, and the backward differences up to order 5.

### `dae_fd_work_len`

- **In plain words:** Tells how many numbers of scratch space `dae_fd` needs for `n` states. It is the length of `dae_work_len` plus 4 times `n`.

- **Call:**

```c
int32_t rm_ode_dae_fd_work_len(size_t n, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_fd_work_len_f32(size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State size. | At least 1. |
| `out` | `size_t *` | count | Receives the length. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the number of elements (`size_t`, count).
- **Errors:** `out` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

int main(void)
{
    size_t len;
    if (rm_ode_dae_fd_work_len(3, &len, NULL) != 0) return 1;
    printf("%zu\n", len);
    return 0;
}
```

Output:

```text
93
```

- **Method:** The extra space holds the vectors of the finite differences.

### `dae_band_work_len`

- **In plain words:** Tells how many numbers of scratch space `dae_band` needs for `n` states and a Jacobian with `kl` lower and `ku` upper diagonals.

- **Call:**

```c
int32_t rm_ode_dae_band_work_len(size_t n, size_t kl, size_t ku, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_band_work_len_f32(size_t n, size_t kl, size_t ku, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State size. | At least 1. |
| `kl` | `size_t` | count | Lower diagonals of the Jacobian band. | Less than n. |
| `ku` | `size_t` | count | Upper diagonals of the Jacobian band. | Less than n. |
| `out` | `size_t *` | count | Receives the length. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the number of elements (`size_t`, count).
- **Errors:** `out` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

int main(void)
{
    size_t len;
    if (rm_ode_dae_band_work_len(3, 1, 1, &len, NULL) != 0) return 1;
    printf("%zu\n", len);
    return 0;
}
```

Output:

```text
84
```

- **Method:** The band matrix and its factors replace the full matrix.

### `dae_consistent_start_work_len`

- **In plain words:** Tells how many numbers of scratch space `dae_consistent_start` needs for `n` states. It is 2 times `n` squared plus 6 times `n`. The pivot space needs `n` entries.

- **Call:**

```c
int32_t rm_ode_dae_consistent_start_work_len(size_t n, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_consistent_start_work_len_f32(size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State size. | At least 1. |
| `out` | `size_t *` | count | Receives the length. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the number of elements (`size_t`, count).
- **Errors:** `out` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

int main(void)
{
    size_t len;
    if (rm_ode_dae_consistent_start_work_len(3, &len, NULL) != 0) return 1;
    printf("%zu\n", len);
    return 0;
}
```

Output:

```text
36
```

- **Method:** The scratch space holds the matrix of the Newton step and its factors.

### `dae_consistent_start_fd_work_len`

- **In plain words:** Tells how many numbers of scratch space `dae_consistent_start_fd` needs for `n` states. It is the length of `dae_consistent_start_work_len` plus 4 times `n`.

- **Call:**

```c
int32_t rm_ode_dae_consistent_start_fd_work_len(size_t n, size_t *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_consistent_start_fd_work_len_f32(size_t n, size_t *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | State size. | At least 1. |
| `out` | `size_t *` | count | Receives the length. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `out` receives the number of elements (`size_t`, count).
- **Errors:** `out` is NULL (`null_pointer`).
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

int main(void)
{
    size_t len;
    if (rm_ode_dae_consistent_start_fd_work_len(3, &len, NULL) != 0) return 1;
    printf("%zu\n", len);
    return 0;
}
```

Output:

```text
48
```

- **Method:** The extra space holds the vectors of the finite differences.

### `dae`

- **In plain words:** Solves F(t, y, yp) = 0 from `t0` to `t1`, where some variables have no derivative in F (index 1). `y` and `yp` hold a consistent start and the final values. Give a Jacobian callback.

- **Call:**

```c
int32_t rm_ode_dae(rm_ode_residual f, rm_ode_dae_jacobian jac, void *ctx, double t0, double t1, double *y, double *yp, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_f32(rm_ode_residual_f32 f, rm_ode_dae_jacobian_f32 jac, void *ctx, float t0, float t1, float *y, float *yp, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_residual` | residual | Callback that writes F(t, y, yp) into `out`. | Non-null; write n values. |
| `jac` | `rm_ode_dae_jacobian` | mixed | Callback that writes dF/dy + c dF/dyp, row-major n by n (band layout for `dae_band`). | Non-null; write the whole matrix. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values; consistent with `yp` at `t0`. |
| `yp` | `double *` | state/time | Caller-owned rate of change. The solver replaces it with the final rate. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least the length that the matching work length function gives. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least the work length. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` and `yp` have the final state and `out` the counters.
- **Errors:** A null pointer (`null_pointer`); an invalid option or a start that does not satisfy F(t0, y, yp) = 0 (`invalid_input`, field `y`); a step size that falls too small (`step_size_too_small`); too many steps (`too_many_steps`); a non-finite value (`non_finite_value`); a singular matrix (`singular_matrix`). A callback must not unwind across the call.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void res_dae(double t, const double *y, const double *yp, double *out, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; out[0] = yp[0] + y[0]; out[1] = y[1] - 2.0 * y[0]; }
static void jac_dae(double t, const double *y, const double *yp, double c, double *out, size_t n, void *ctx)
{ (void)t; (void)y; (void)yp; (void)n; (void)ctx; out[0] = 1.0 + c; out[1] = 0.0; out[2] = -2.0; out[3] = 1.0; }
int main(void)
{
    double y[] = {1, 2}, yp[] = {-1, -2}, w[80];
    size_t p[2];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_dae(res_dae, jac_dae, NULL, 0, 1, y, yp, 2, &o, w, 80, p, 2, &s, NULL) != 0) return 1;
    printf("%.3f %.3f\n", y[0], y[1]);
    return 0;
}
```

Output:

```text
0.368 0.736
```

- **Method:** Variable-order BDF (orders 1 to 5) with a Newton iteration on the matrix dF/dy + c dF/dyp. The start is checked against the residual first.

### `dae_observe`

- **In plain words:** Does the same as `dae` and calls `observe` after each accepted step. Use it to record the steps.

- **Call:**

```c
int32_t rm_ode_dae_observe(rm_ode_residual f, rm_ode_dae_jacobian jac, rm_ode_bdf_observer observe, void *ctx, double t0, double t1, double *y, double *yp, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_observe_f32(rm_ode_residual_f32 f, rm_ode_dae_jacobian_f32 jac, rm_ode_bdf_observer_f32 observe, void *ctx, float t0, float t1, float *y, float *yp, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_residual` | residual | Callback that writes F(t, y, yp) into `out`. | Non-null; write n values. |
| `jac` | `rm_ode_dae_jacobian` | mixed | Callback that writes dF/dy + c dF/dyp, row-major n by n (band layout for `dae_band`). | Non-null; write the whole matrix. |
| `observe` | `rm_ode_bdf_observer` | mixed | Callback called after each accepted step. | Non-null. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values; consistent with `yp` at `t0`. |
| `yp` | `double *` | state/time | Caller-owned rate of change. The solver replaces it with the final rate. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least the length that the matching work length function gives. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least the work length. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` and `yp` have the final state and `out` the counters.
- **Errors:** A null pointer (`null_pointer`); an invalid option or a start that does not satisfy F(t0, y, yp) = 0 (`invalid_input`, field `y`); a step size that falls too small (`step_size_too_small`); too many steps (`too_many_steps`); a non-finite value (`non_finite_value`); a singular matrix (`singular_matrix`). A callback must not unwind across the call.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void res_dae_observe(double t, const double *y, const double *yp, double *out, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; out[0] = yp[0] + y[0]; out[1] = y[1] - 2.0 * y[0]; }
static void jac_dae_observe(double t, const double *y, const double *yp, double c, double *out, size_t n, void *ctx)
{ (void)t; (void)y; (void)yp; (void)n; (void)ctx; out[0] = 1.0 + c; out[1] = 0.0; out[2] = -2.0; out[3] = 1.0; }
static void obs_dae_observe(double t0, double t1, size_t order, const double *d, size_t n, void *ctx)
{ (void)t0; (void)t1; (void)order; (void)d; (void)n; ++*(int *)ctx; }
int main(void)
{
    double y[] = {1, 2}, yp[] = {-1, -2}, w[80];
    size_t p[2];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    int count = 0;
    if (rm_ode_dae_observe(res_dae_observe, jac_dae_observe, obs_dae_observe, &count, 0, 1, y, yp, 2, &o, w, 80, p, 2, &s, NULL) != 0) return 1;
    printf("%.3f %.3f %d\n", y[0], y[1], count > 0);
    return 0;
}
```

Output:

```text
0.368 0.736 1
```

- **Method:** The same as `dae`. `d` holds order + 1 rows of `n` backward differences.

### `dae_differential`

- **In plain words:** Does the same as `dae`, and the error test skips the variables whose flag is 0 (algebraic).

- **Call:**

```c
int32_t rm_ode_dae_differential(rm_ode_residual f, rm_ode_dae_jacobian jac, void *ctx, const uint8_t *differential, size_t differential_len, double t0, double t1, double *y, double *yp, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_differential_f32(rm_ode_residual_f32 f, rm_ode_dae_jacobian_f32 jac, void *ctx, const uint8_t *differential, size_t differential_len, float t0, float t1, float *y, float *yp, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_residual` | residual | Callback that writes F(t, y, yp) into `out`. | Non-null; write n values. |
| `jac` | `rm_ode_dae_jacobian` | mixed | Callback that writes dF/dy + c dF/dyp, row-major n by n (band layout for `dae_band`). | Non-null; write the whole matrix. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `differential` | `const uint8_t *` | none | One flag per variable: 1 is differential, 0 is algebraic. | Non-null; each value 0 or 1. |
| `differential_len` | `size_t` | count | Number of flags. | Equal to n. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values; consistent with `yp` at `t0`. |
| `yp` | `double *` | state/time | Caller-owned rate of change. The solver replaces it with the final rate. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least the length that the matching work length function gives. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least the work length. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` and `yp` have the final state and `out` the counters.
- **Errors:** A null pointer (`null_pointer`); an invalid option or a start that does not satisfy F(t0, y, yp) = 0 (`invalid_input`, field `y`); a step size that falls too small (`step_size_too_small`); too many steps (`too_many_steps`); a non-finite value (`non_finite_value`); a singular matrix (`singular_matrix`). A callback must not unwind across the call.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void res_dae_differential(double t, const double *y, const double *yp, double *out, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; out[0] = yp[0] + y[0]; out[1] = y[1] - 2.0 * y[0]; }
static void jac_dae_differential(double t, const double *y, const double *yp, double c, double *out, size_t n, void *ctx)
{ (void)t; (void)y; (void)yp; (void)n; (void)ctx; out[0] = 1.0 + c; out[1] = 0.0; out[2] = -2.0; out[3] = 1.0; }
int main(void)
{
    double y[] = {1, 2}, yp[] = {-1, -2}, w[80];
    size_t p[2];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    const uint8_t flags[] = {1, 0};
    if (rm_ode_dae_differential(res_dae_differential, jac_dae_differential, NULL, flags, 2, 0, 1, y, yp, 2, &o, w, 80, p, 2, &s, NULL) != 0) return 1;
    printf("%.3f %.3f\n", y[0], y[1]);
    return 0;
}
```

Output:

```text
0.368 0.736
```

- **Method:** The same as `dae`. The flags only change the error test.

### `dae_fd`

- **In plain words:** Does the same as `dae` but makes the Jacobian itself by finite differences. Use it when you have no formula for the Jacobian.

- **Call:**

```c
int32_t rm_ode_dae_fd(rm_ode_residual f, void *ctx, double t0, double t1, double *y, double *yp, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_fd_f32(rm_ode_residual_f32 f, void *ctx, float t0, float t1, float *y, float *yp, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_residual` | residual | Callback that writes F(t, y, yp) into `out`. | Non-null; write n values. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values; consistent with `yp` at `t0`. |
| `yp` | `double *` | state/time | Caller-owned rate of change. The solver replaces it with the final rate. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least the length that the matching work length function gives. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least the work length. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` and `yp` have the final state and `out` the counters.
- **Errors:** A null pointer (`null_pointer`); an invalid option or a start that does not satisfy F(t0, y, yp) = 0 (`invalid_input`, field `y`); a step size that falls too small (`step_size_too_small`); too many steps (`too_many_steps`); a non-finite value (`non_finite_value`); a singular matrix (`singular_matrix`). A callback must not unwind across the call.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void res_dae_fd(double t, const double *y, const double *yp, double *out, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; out[0] = yp[0] + y[0]; out[1] = y[1] - 2.0 * y[0]; }
int main(void)
{
    double y[] = {1, 2}, yp[] = {-1, -2}, w[80];
    size_t p[2];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_dae_fd(res_dae_fd, NULL, 0, 1, y, yp, 2, &o, w, 80, p, 2, &s, NULL) != 0) return 1;
    printf("%.3f %.3f\n", y[0], y[1]);
    return 0;
}
```

Output:

```text
0.368 0.736
```

- **Method:** The same as `dae`. The Jacobian comes from forward differences of `f`.

### `dae_band`

- **In plain words:** Does the same as `dae` but the Jacobian has `kl` lower and `ku` upper diagonals. The callback writes the band layout of the band LU. Use it for large states with a narrow Jacobian.

- **Call:**

```c
int32_t rm_ode_dae_band(rm_ode_residual f, rm_ode_dae_jacobian jac, void *ctx, size_t kl, size_t ku, double t0, double t1, double *y, double *yp, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_band_f32(rm_ode_residual_f32 f, rm_ode_dae_jacobian_f32 jac, void *ctx, size_t kl, size_t ku, float t0, float t1, float *y, float *yp, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_residual` | residual | Callback that writes F(t, y, yp) into `out`. | Non-null; write n values. |
| `jac` | `rm_ode_dae_jacobian` | mixed | Callback that writes dF/dy + c dF/dyp, row-major n by n (band layout for `dae_band`). | Non-null; write the whole matrix. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `kl` | `size_t` | count | Lower diagonals of the Jacobian band. | Less than n. |
| `ku` | `size_t` | count | Upper diagonals of the Jacobian band. | Less than n. |
| `t0` | `double` | time | Start time. | Finite. |
| `t1` | `double` | time | End time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values; consistent with `yp` at `t0`. |
| `yp` | `double *` | state/time | Caller-owned rate of change. The solver replaces it with the final rate. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least the length that the matching work length function gives. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least the work length. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` and `yp` have the final state and `out` the counters.
- **Errors:** A null pointer (`null_pointer`); an invalid option or a start that does not satisfy F(t0, y, yp) = 0 (`invalid_input`, field `y`); a step size that falls too small (`step_size_too_small`); too many steps (`too_many_steps`); a non-finite value (`non_finite_value`); a singular matrix (`singular_matrix`). A callback must not unwind across the call.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void res_dae_band(double t, const double *y, const double *yp, double *out, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; out[0] = yp[0] + y[0]; }
static void jac_dae_band(double t, const double *y, const double *yp, double c, double *out, size_t n, void *ctx)
{ (void)t; (void)y; (void)yp; (void)n; (void)ctx; out[0] = 1.0 + c; }
int main(void)
{
    double y[] = {1}, yp[] = {-1}, w[40];
    size_t p[1];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_dae_band(res_dae_band, jac_dae_band, NULL, 0, 0, 0, 1, y, yp, 1, &o, w, 40, p, 1, &s, NULL) != 0) return 1;
    printf("%.3f\n", y[0]);
    return 0;
}
```

Output:

```text
0.368
```

- **Method:** The same as `dae`, with the band LU of the Newton matrix.

### `dae_consistent_start`

- **In plain words:** Finds `y` and `yp` that satisfy F(t0, y, yp) = 0. It keeps `y` of each differential variable and solves for its `yp` and for `y` of each algebraic variable.

- **Call:**

```c
int32_t rm_ode_dae_consistent_start(rm_ode_residual f, rm_ode_dae_jacobian jac, void *ctx, double t0, double *y, double *yp, size_t n, const uint8_t *differential, size_t differential_len, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_consistent_start_f32(rm_ode_residual_f32 f, rm_ode_dae_jacobian_f32 jac, void *ctx, float t0, float *y, float *yp, size_t n, const uint8_t *differential, size_t differential_len, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_residual` | residual | Callback that writes F(t, y, yp) into `out`. | Non-null; write n values. |
| `jac` | `rm_ode_dae_jacobian` | mixed | Callback that writes dF/dy + c dF/dyp, row-major n by n (band layout for `dae_band`). | Non-null; write the whole matrix. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values; consistent with `yp` at `t0`. |
| `yp` | `double *` | state/time | Caller-owned rate of change. The solver replaces it with the final rate. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `differential` | `const uint8_t *` | none | One flag per variable: 1 is differential, 0 is algebraic. | Non-null; each value 0 or 1. |
| `differential_len` | `size_t` | count | Number of flags. | Equal to n. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least the length that the matching work length function gives. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least the work length. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` and `yp` hold the consistent start and `out` the counters.
- **Errors:** A null pointer (`null_pointer`); an invalid option (`invalid_input`); a singular matrix, which may mean that the index is above 1 (`singular_matrix`). A callback must not unwind across the call.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void res_dae_consistent_start(double t, const double *y, const double *yp, double *out, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; out[0] = yp[0] + y[0]; out[1] = y[1] - 2.0 * y[0]; }
static void jac_dae_consistent_start(double t, const double *y, const double *yp, double c, double *out, size_t n, void *ctx)
{ (void)t; (void)y; (void)yp; (void)n; (void)ctx; out[0] = 1.0 + c; out[1] = 0.0; out[2] = -2.0; out[3] = 1.0; }
int main(void)
{
    double y[] = {1, 0}, yp[] = {0, 0}, w[40];
    const uint8_t flags[] = {1, 0};
    size_t p[2];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_dae_consistent_start(res_dae_consistent_start, jac_dae_consistent_start, NULL, 0, y, yp, 2, flags, 2, &o, w, 40, p, 2, &s, NULL) != 0) return 1;
    printf("%.3f %.3f\n", y[1], yp[0]);
    return 0;
}
```

Output:

```text
2.000 -1.000
```

- **Method:** Newton iteration on the matrix with column j equal to dF/dyp_j (differential) or dF/dy_j (algebraic). The step halves while the residual grows.

### `dae_consistent_start_fd`

- **In plain words:** Does the same as `dae_consistent_start` but makes the Jacobian itself by finite differences.

- **Call:**

```c
int32_t rm_ode_dae_consistent_start_fd(rm_ode_residual f, void *ctx, double t0, double *y, double *yp, size_t n, const uint8_t *differential, size_t differential_len, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
int32_t rm_ode_dae_consistent_start_fd_f32(rm_ode_residual_f32 f, void *ctx, float t0, float *y, float *yp, size_t n, const uint8_t *differential, size_t differential_len, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_ode_residual` | residual | Callback that writes F(t, y, yp) into `out`. | Non-null; write n values. |
| `ctx` | `void *` | none | Your callback context. | May be NULL; you own its memory. |
| `t0` | `double` | time | Start time. | Finite. |
| `y` | `double *` | state | Caller-owned state. The solver replaces it with the final state. | Non-null; n finite values; consistent with `yp` at `t0`. |
| `yp` | `double *` | state/time | Caller-owned rate of change. The solver replaces it with the final rate. | Non-null; n finite values. |
| `n` | `size_t` | count | State size. | At least 1. |
| `differential` | `const uint8_t *` | none | One flag per variable: 1 is differential, 0 is algebraic. | Non-null; each value 0 or 1. |
| `differential_len` | `size_t` | count | Number of flags. | Equal to n. |
| `options` | `const rm_ode_options *` | mixed | Tolerances and limits. | Non-null; must pass validate_options. |
| `work` | `double *` | none | Caller-owned scratch space. | Non-null; at least the length that the matching work length function gives. |
| `work_len` | `size_t` | count | Number of elements in `work`. | At least the work length. |
| `pivots` | `size_t *` | none | Caller-owned pivot space. | Non-null; at least n values. |
| `pivots_len` | `size_t` | count | Number of elements in `pivots`. | At least n. |
| `out` | `rm_ode_stats *` | count | Caller-owned counters. | Non-null; writable. |
| `detail` | `rm_ode_error_detail *` | none | Caller-owned error record. | May be NULL; otherwise writable and disjoint. |

- **Result:** The return type is `int32_t`: 0 means success. `y` and `yp` hold the consistent start and `out` the counters.
- **Errors:** A null pointer (`null_pointer`); an invalid option (`invalid_input`); a singular matrix, which may mean that the index is above 1 (`singular_matrix`). A callback must not unwind across the call.
- **Example:**

```c
#include <stdio.h>
#include <math.h>
#include "ricemath_ode.h"

static void res_dae_consistent_start_fd(double t, const double *y, const double *yp, double *out, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; out[0] = yp[0] + y[0]; out[1] = y[1] - 2.0 * y[0]; }
int main(void)
{
    double y[] = {1, 0}, yp[] = {0, 0}, w[40];
    const uint8_t flags[] = {1, 0};
    size_t p[2];
    rm_ode_options o = {1e-8, 1e-10, 0, INFINITY, 100000};
    rm_ode_stats s;
    if (rm_ode_dae_consistent_start_fd(res_dae_consistent_start_fd, NULL, 0, y, yp, 2, flags, 2, &o, w, 40, p, 2, &s, NULL) != 0) return 1;
    printf("%.3f %.3f\n", y[1], yp[0]);
    return 0;
}
```

Output:

```text
2.000 -1.000
```

- **Method:** Newton iteration on the matrix with column j equal to dF/dyp_j (differential) or dF/dy_j (algebraic). The step halves while the residual grows.

## Errors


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


## Number types

`double` is f64 (about 15 decimal digits). `float` is f32 (about 7 decimal digits). The `_f32` functions take and return `float`, including their arrays, callbacks and options. They use the native f32 method. For example, this matrix norm is 6 in both forms:

```c
#include <ricemath_ode.h>
#include <stdio.h>
int main(void) {
    double a[] = {1.0, -2.0, 3.0, 4.0}, wide;
    float b[] = {1.0f, -2.0f, 3.0f, 4.0f}, single;
    if (rm_ode_matrix_norm1(a, 4, 2, &wide, NULL) != 0) return 1;
    if (rm_ode_matrix_norm1_f32(b, 4, 2, &single, NULL) != 0) return 1;
    printf("double %.0f; float %.0f\n", wide, (double)single);
    return 0;
}
```

Output:

```text
double 6; float 6
```

Check a value before changing it to `float`: a value above `FLT_MAX` does not fit. The C functions take values already in their declared type. They cannot recover digits lost by a conversion at the call site.

The shared index in `docs/number-forms.tsv` disables every ratio and integer form for this release. There are no `_ratio` or `_i64` C functions and no ratio result or denominator to pass. All functions therefore lack these forms. The reasons are recorded by function in the generated `docs/c-number-forms.tsv`; they include mutable arrays, callbacks and solver structures that the current exact-number interface cannot carry. No allocation is added to supply a missing form. When the index enables a form, the coverage check requires its C export before it can pass.

C silently changes an `int64_t` to `double`, including integers above 2^53. For example, 9007199254740993 cannot be held exactly by `double`. Until the index enables `_i64`, check that conversion in the calling program. An `int32_t` fits exactly in `double`. Integer and ratio examples cannot be called in this release because these forms are disabled.

The indexed `error_norm_batch` and `hermite_batch` functions have no C forms: their inputs are slices of slices or lists of accepted steps. The current C binding has no caller buffer API for these inputs. The other indexed f32 forms are present. Existing native solver forms remain available even where the index marks automatic generation as unavailable.

## Accuracy

The C layer uses the Rust numerical methods. Tests compare results through the C calls with the core on the same inputs, for f64 and f32. The largest difference is 0 bits. This comparison checks the binding. It does not mean the numerical solution is exact. Tolerances control step error, and cubic Hermite output between steps has order 3.

## Prebuilt archives

Prebuilt archives are on the [releases page](https://github.com/ricemath/ricemath-ode/releases). Each release has one archive for each target.

The archive name is `ricemath-ode-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

Each release has these archives. Use the normal archive unless you need a fixed processor level.

| Archive | Targets | Processor |
| --- | --- | --- |
| `ricemath-ode-capi-<version>-<target>` (normal, recommended) | all 6 targets | any processor of the target |
| `ricemath-ode-capi-<version>-<target>-<level>` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | `<level>` is `x86-64-v3` or `x86-64-v4` |

The level archives are built without fused multiply-add, so the results have the same bits as the normal archive. A program stops on a processor below the level of its archive. To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`: the list at the end shows lines such as `x86-64-v3 (supported, searched)`. If the release text says "built and not run" for a level, that archive was built but no runner had the level to test it.

Each archive holds `include/ricemath_ode.h`, the shared and static libraries in `lib/`, and the license files.

Each release also has a file named `SHA256SUMS.txt`. Download it with the archives. Then check the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

Not in this language: error_norm_batch, hermite_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

- **Unreleased:** C static, shared and no_std static libraries, both number types, callbacks and error details. Build from this repository. There is no C registry package.

See the [full release notes](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-ode/issues).

## Technical notes

The complete C99 program is [capi/examples/example.c](https://github.com/ricemath/ricemath-ode/blob/main/capi/examples/example.c).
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

Appended `rm_ode_` exports (all with `_f32` twins): `band_len`, `band_lu_factor`, `band_lu_solve`, `lu_det`, `lu_solve_transpose`, `band_lu_det`, `matrix_norm1`, `lu_rcond1`, `fd_jacobian`, `rosenbrock23_fd_work_len`, `rosenbrock23_fd`.
They use the existing buffers, RHS callback and error detail; length helpers write `size_t` through `out`, including `rm_ode_rosenbrock23_work_len_f32`.

For firmware, with the target installed:

```sh
cargo rustc --release -p ricemath-ode-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The no_std static library contains a panic handler. Firmware must link only one Rust static library. Regenerate the header with `python3 -I tools/gen_capi.py`. The C layer has no numerical formulas and no shared mutable state.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
