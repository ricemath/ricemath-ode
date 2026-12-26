# Math::RiceMath::Ode, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

Many things change with time. A hot cup of tea cools down. A ball falls and bounces. A drug spreads in the body. A rule says how fast the thing changes at each moment. This library finds the whole path from that rule. It is a set of tools for a program that must predict such a path. Engineers, scientists and students use it. For example, you know that a tea cup loses heat faster when it is hotter. You give the library that rule and the first temperature. The library tells you the temperature of the tea after ten minutes. The library works on small devices too, because it does not use extra memory by itself.

## Install

Install the C library first. Download a release from
https://github.com/ricemath/ricemath-ode/releases. Set `RICEMATH_ODE_LIB` to the library file.
You can also install the C library on your system and use its library path.

Install the Perl module from CPAN:

```sh
cpanm Math::RiceMath::Ode
```

See [Math::RiceMath::Ode on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Ode).

To build the module from a checkout, follow these steps.

- Perl version: 5.20 or newer.
- It needs the module FFI::Platypus 2.00 or newer. The tests also need Test2::V0.
- Platforms: Linux and macOS, where the shared library is available (`.so` on Linux, `.dylib` on macOS).
- The module calls the shared C library, which calls the Rust code.

Build the shared library from the repository root. Then run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-ode-capi
perl -Iperl/lib perl/examples/example.pl
```

- The default library path is `target/release/libricemath_ode_capi.so` in the checkout.
- To use another library file, set `RICEMATH_ODE_LIB` to its absolute path.
- If the library is missing, the module throws `Math::RiceMath::Ode::Error::LibraryNotFound` with the paths that it tried.
- If FFI::Platypus is in a local folder, add that folder to `PERL5LIB`.

Import line. Name only the functions that you need:

```perl
use Math::RiceMath::Ode qw(solve work_len);
```

## Quick start

This program solves `y' = -y`, samples the path, finds an event, solves a linear system and catches an error:

```perl
package main;
use strict;
use warnings;
use Carp                qw(croak);
use Math::RiceMath::Ode qw(solve solve_dense solve_event work_len lu_factor lu_solve);

my $decay   = sub { my ( $t, $y ) = @_; return [ -$y->[0] ] };
my $options = { rtol => 1e-8, atol => 1e-10 };
my $work    = [ (0) x work_len( 7, 1 ) ];
my $y       = [1];
my $stats   = solve( 'dopri5', $decay, 0, 1, $y, $options, $work );
printf "solve: y=%.6f accepted=%d\n", $y->[0], $stats->{accepted};

my $samples = [ 0, 0 ];
solve_dense( 'dopri5', $decay, 0, [1], [ 0.5, 1 ], $samples, $options, $work );
printf "dense: %.6f %.6f\n", @{$samples};

my $g     = sub { my ( $t, $state ) = @_; return $state->[0] - 0.5 };
my $event = solve_event( 'dopri5', $decay, $g, 0, 2, [1], $options, [ @{$work}, 0 ] );
printf "event: found=%d t=%.6f\n", $event->{found}, $event->{t};

my ( $a, $pivots, $b ) = ( [ 2, 1, 1, 3 ], [ 0, 0 ], [ 1, 2 ] );
lu_factor( $a, 2, $pivots );
lu_solve( $a, 2, $pivots, $b );
printf "linear: %.6f %.6f\n", @{$b};

my $ok    = eval { solve( 'rk4', $decay, 0, 1, [1], $options, $work ); 1 };
my $error = $@;
croak 'Expected an InvalidInput error'
    if $ok || !ref $error || !$error->isa('Math::RiceMath::Ode::Error::InvalidInput');
printf "error: %s field=%s reason=%s\n", $error->kind_name, $error->field, $error->reason;

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
solve: y=0.367879 accepted=12
dense: 0.606531 0.367879
event: found=1 t=0.693147
linear: 0.200000 0.600000
error: invalid_input field=tableau reason=has no error estimate
```

This shorter program shows only the error:

```perl
use strict;
use warnings;
use Math::RiceMath::Ode qw(solve work_len);

my $decay = sub { my ( $t, $y ) = @_; return [ -$y->[0] ] };
my $ok    = eval { solve( 'rk4', $decay, 0, 1, [1], undef, [ (0) x work_len( 4, 1 ) ] ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Ode::Error::InvalidInput') ) {
    printf "error: %s field=%s reason=%s\n", $error->kind_name, $error->field, $error->reason;
}
```

```text
error: invalid_input field=tableau reason=has no error estimate
```

## Functions

All arguments are positional. Arrays are array references. You size output, work and pivot arrays before the call. A function with no scalar result returns `undef`. A failing call can leave arrays changed. Each function has a twin with the suffix `_f32` for single precision. The tableau is the name `bs23`, `dopri5`, `rkf45`, `cash_karp` or `rk4` (stage counts 4, 7, 6, 6 and 4). `rk4` has no error estimate, so use it only with the fixed-step functions. Callbacks: `f(t, y)` returns an array reference of the derivatives. `jac(t, y)` returns `n * n` row-major values and then `n` time derivatives in one array reference. `g(t, y)` returns a number. `observe(step)` returns true to stop.

The examples below start from this prelude:

<!-- examples prelude -->
```perl
use strict;
use warnings;
use Math::RiceMath::Ode qw(error_norm initial_step hermite step work_len solve solve_with solve_dense
    solve_integral solve_event solve_event_dir solve_fixed richardson_work_len solve_fixed_richardson
    lu_factor lu_solve band_len band_lu_factor band_lu_solve lu_det lu_solve_transpose band_lu_det
    matrix_norm1 lu_rcond1 rosenbrock23_work_len fd_jacobian rosenbrock23_step rosenbrock23
    rosenbrock23_fd_work_len rosenbrock23_fd);
my $decay   = sub { my ( $t, $y ) = @_; return [ -$y->[0] ] };
my $options = { rtol => 1e-8, atol => 1e-10 };
```

| Function | What it does |
|---|---|
| [`solve`](#solve) | Gives you the state of your system at a later time, when you know the rule of change and the start state. |
| [`solve_with`](#solve_with) | Does the same work as `solve`, and also shows you each accepted step while it runs. |
| [`work_len`](#work_len) | Tells you how big the work space must be for `solve` and `solve_fixed`. |
| [`step`](#step) | Makes one single step of a Runge-Kutta method. |
| [`error_norm`](#error_norm) | Tells you how big the error of a step is, compared with what you accept. |
| [`initial_step`](#initial_step) | Suggests the size of the first step. |
| [`solve_dense`](#solve_dense) | Gives you the state at the times that you choose, for example every second. |
| [`hermite`](#hermite) | Gives you the state at a time inside a step that the solver accepted. |
| [`solve_integral`](#solve_integral) | Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. |
| [`solve_event`](#solve_event) | Follows the system until your value `g` changes sign, for example until a ball hits the floor. |
| [`solve_event_dir`](#solve_event_dir) | Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. |
| [`solve_fixed`](#solve_fixed) | Follows the system with a number of equal steps that you choose. |
| [`solve_fixed_richardson`](#solve_fixed_richardson) | Follows the system with fixed steps, and also tells you how large the error is. |
| [`richardson_work_len`](#richardson_work_len) | Tells you how big the work space must be for `solve_fixed_richardson`. |
| [`rosenbrock23`](#rosenbrock23) | Follows a stiff system, one with very fast and very slow changes together. |
| [`rosenbrock23_fd`](#rosenbrock23_fd) | Does the same as `rosenbrock23`, but you do not give the Jacobian. |
| [`rosenbrock23_step`](#rosenbrock23_step) | Makes one step of the stiff method. |
| [`rosenbrock23_work_len`](#rosenbrock23_work_len) | Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`. |
| [`rosenbrock23_fd_work_len`](#rosenbrock23_fd_work_len) | Tells you how big the work space must be for `rosenbrock23_fd`. |
| [`fd_jacobian`](#fd_jacobian) | Estimates the Jacobian of your function by small changes of each value. |
| [`lu_factor`](#lu_factor) | Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. |
| [`lu_solve`](#lu_solve) | Finds the unknown values `x` of the equations `A x = b`. |
| [`lu_solve_transpose`](#lu_solve_transpose) | Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). |
| [`lu_det`](#lu_det) | Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. |
| [`matrix_norm1`](#matrix_norm1) | Gives the size of a matrix as the largest sum of the absolute values of one column. |
| [`lu_rcond1`](#lu_rcond1) | Tells you how safe it is to solve with a matrix. |
| [`band_len`](#band_len) | Tells you how much storage a band matrix needs. |
| [`band_lu_factor`](#band_lu_factor) | Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage. |
| [`band_lu_solve`](#band_lu_solve) | Finds the unknown values `x` of `A x = b` for a band matrix. |
| [`band_lu_det`](#band_lu_det) | Gives the determinant of a band matrix. |

### `solve`

- **In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

- **Call:** `Math::RiceMath::Ode::solve( $tableau, $f, $t0, $t1, $y, $options, $work )`. Import it with `use Math::RiceMath::Ode qw(solve);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | string | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
| `f` | code reference | none | your function. | It writes the rate of change of the state into its last argument. |
| `t0` | number | time | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `t1` | number | time | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `y` | array reference of numbers | state | the state. | It holds the start state when you call, and the end state when the function returns. At least one value, all finite. |
| `options` | hash reference or undef | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
| `work` | array reference of numbers | none | work space. | At least `work_len(S, the number of values of `y`)` values, where `S` is the number of stages of the tableau. |

- **Result:** Stats hash; y changes. The statistics of the run (`Stats`: accepted steps, rejected steps, calls of `f`). The state `y` holds the value at `t1`.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`Math::RiceMath::Ode::Error::NonFiniteValue`). The solver makes `max_steps` steps before the end (`Math::RiceMath::Ode::Error::TooManySteps`). The step size gets too small (`Math::RiceMath::Ode::Error::StepSizeTooSmall`). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $y     = [1];
my $stats = solve( 'bs23', $decay, 0, 1, $y, $options, [ (0) x work_len( 4, 1 ) ] );
printf "y=%.6f accepted=%d\n", $y->[0], $stats->{accepted};
```

```text
y=0.367879 accepted=143
```

- **Method:** It makes adaptive Runge-Kutta steps with an embedded pair and checks the error of each step against the tolerance.
- **Single precision:** call `solve_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `solve_with`

- **In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

- **Call:** `Math::RiceMath::Ode::solve_with( $tableau, $f, $t0, $t1, $y, $options, $work, $observe )`. Import it with `use Math::RiceMath::Ode qw(solve_with);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | string | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
| `f` | code reference | none | your function. | It writes the rate of change of the state into its last argument. |
| `t0` | number | time | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `t1` | number | time | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `y` | array reference of numbers | state | the state. | It holds the start state when you call, and the end state when the function returns. At least one value, all finite. |
| `options` | hash reference or undef | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
| `work` | array reference of numbers | none | work space. | At least `work_len(S, the number of values of `y`)` values, where `S` is the number of stages of the tableau. |
| `observe` | code reference | none | your function. | It gets each accepted step. When it returns true, the run stops. |

- **Result:** Stats hash; y changes. The statistics of the run. `y` holds the state at the end of the last accepted step.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`Math::RiceMath::Ode::Error::NonFiniteValue`). The solver makes `max_steps` steps before the end (`Math::RiceMath::Ode::Error::TooManySteps`). The step size gets too small (`Math::RiceMath::Ode::Error::StepSizeTooSmall`). The tableau has no error estimate (`Math::RiceMath::Ode::Error::InvalidInput`, name `tableau`). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $seen    = 0;
my $observe = sub { $seen++; return 0 };
my $stats   = solve_with( 'bs23', $decay, 0, 1, [1], $options, [ (0) x work_len( 4, 1 ) ], $observe );
printf "seen=%d accepted=%d\n", $seen, $stats->{accepted};
```

```text
seen=143 accepted=143
```

- **Method:** It makes the same steps as `solve` and calls `observe` after each accepted step.
- **Single precision:** call `solve_with_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `work_len`

- **In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

- **Call:** `Math::RiceMath::Ode::work_len( $stages, $n )`. Import it with `use Math::RiceMath::Ode qw(work_len);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `stages` | integer | none | the number of stages of the tableau. | A whole number. |
| `n` | integer | none | the number of values in the state. | A whole number. |

- **Result:** Work length `(stages + 2) * n`. The number of values that the work space must hold.
- **Errors:** It does not fail. Very large inputs can overflow the whole number. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
print work_len( 4, 3 ), "\n";
```

```text
18
```

- **Method:** It multiplies the number of stages by the size of the state and adds the room for the other arrays.
- **Single precision:** call `work_len_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `step`

- **In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

- **Call:** `Math::RiceMath::Ode::step( $tableau, $f, $t, $h, $y, $k, $y_new, $err )`. Import it with `use Math::RiceMath::Ode qw(step);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | string | none | the method table. | none |
| `f` | code reference | none | your function for the rate of change. | none |
| `t` | number | time | the time at the start of the step. | Finite. |
| `h` | number | time | the step size, in your unit of time. | Finite. A negative value steps back in time. |
| `y` | array reference of numbers | state | the state at `t`. | At least one value. |
| `k` | array reference of numbers | none | work space for the stages. | It holds `S * n` values. The first `n` values must hold `f(t, y)` when you call. |
| `y_new` | array reference of numbers | state | the new state. | At least `n` values. |
| `err` | array reference of numbers | state | the error estimate. | At least `n` values. |

- **Result:** undef; k, y_new and err change. The new state in `y_new` and the error estimate in `err`.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`): `t` or `h` is not finite, `y` is empty, or `k`, `y_new` or `err` is too short. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $y_new, $err ) = ( [0], [0] );
my $k = [ -1, 0, 0, 0 ];
step( 'bs23', $decay, 0, 0.001, [1], $k, $y_new, $err );
printf "y=%.10g error=%.10g\n", $y_new->[0], $err->[0];
```

```text
y=0.9990004998 error=2.081250002e-11
```

- **Method:** It computes each stage of the tableau, then adds the weighted stages to the state.
- **Single precision:** call `step_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `error_norm`

- **In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

- **Call:** `Math::RiceMath::Ode::error_norm( $err, $y0, $y1, $atol, $rtol )`. Import it with `use Math::RiceMath::Ode qw(error_norm);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `err` | array reference of numbers | state | the error estimate of the step. | none |
| `y0` | array reference of numbers | state | the state at the start of the step. | none |
| `y1` | array reference of numbers | state | the state at the end of the step. | none |
| `atol` | number | state | the absolute tolerance, in the unit of the state. | At least 0. |
| `rtol` | number | none | the relative tolerance. | At least 0. |

- **Result:** Scaled RMS error. One number: the root mean square of the scaled error.
- **Errors:** It does not return an error. The result is not a number when a tolerance makes the scale zero. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $norm = error_norm( [ 1e-7, -3e-8 ], [ 1, 2 ], [ 1.1, 1.9 ], 1e-6, 1e-3 );
printf "error norm: %.10g\n", $norm;
```

```text
error norm: 6.509313385e-05
```

- **Method:** It divides each error by `atol + rtol * max(|y0|, |y1|)` and takes the root mean square.
- **Single precision:** call `error_norm_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `initial_step`

- **In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

- **Call:** `Math::RiceMath::Ode::initial_step( $f, $t0, $t1, $y0, $f0, $q, $options, $work )`. Import it with `use Math::RiceMath::Ode qw(initial_step);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | none | your function for the rate of change. | none |
| `t0` | number | time | start time and end time. | Finite and not equal. |
| `t1` | number | time | start time and end time. | Finite and not equal. |
| `y0` | array reference of numbers | state | the start state. | At least one value, all finite. |
| `f0` | array reference of numbers | state per time | the rate of change at the start. | You must compute it first. At least as many values as `y0`. |
| `q` | integer | none | the order of the step size rule of the tableau. | none |
| `options` | hash reference or undef | none | the tolerances, as for `solve`. | none |
| `work` | array reference of numbers | none | work space of at least `2 * y0.len()` values. | none |

- **Result:** Initial step magnitude; work changes. A positive step size.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`): `t0` or `t1` is not finite, `t1` equals `t0`, `y0` is empty or not finite, `f0` is too short, an option is wrong or `work` is too short. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $h = initial_step( $decay, 0, 1, [1], [-1], 3, $options, [ 0, 0 ] );
printf "first step: %.6g\n", $h;
```

```text
first step: 0.00317015
```

- **Method:** It uses the usual start step rule: it tries a small test step and scales the size from the size of `y0` and of the rates of change.
- **Single precision:** call `initial_step_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `solve_dense`

- **In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

- **Call:** `Math::RiceMath::Ode::solve_dense( $tableau, $f, $t0, $y, $t_out, $y_out, $options, $work )`. Import it with `use Math::RiceMath::Ode qw(solve_dense);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | string | none | as for `solve`. | none |
| `f` | code reference | none | as for `solve`. | none |
| `options` | hash reference or undef | none | as for `solve`. | none |
| `work` | array reference of numbers | none | as for `solve`. | none |
| `t0` | number | time | the start time. | Finite. |
| `y` | array reference of numbers | state | the start state. | It holds the state at the last output time at the end. |
| `t_out` | array reference of numbers | time | the output times. | Not empty, all finite, and in one direction from `t0`. A time may repeat. |
| `y_out` | array reference of numbers | state | room for the results. | At least `the number of values of `y` * t_out.len()` values, one group for each output time. |

- **Result:** Stats hash; y and y_out change. The statistics of the run. `y_out` holds the state at each output time.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`Math::RiceMath::Ode::Error::NonFiniteValue`). The solver makes `max_steps` steps before the end (`Math::RiceMath::Ode::Error::TooManySteps`). The step size gets too small (`Math::RiceMath::Ode::Error::StepSizeTooSmall`). `t_out` is empty or not in order (`Math::RiceMath::Ode::Error::InvalidInput`). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $y_out = [ 0, 0 ];
solve_dense( 'bs23', $decay, 0, [1], [ 0.5, 1 ], $y_out, $options, [ (0) x work_len( 4, 1 ) ] );
printf "%.6f %.6f\n", @{$y_out};
```

```text
0.606531 0.367879
```

- **Method:** It runs the adaptive solver and fills each output time with a cubic curve over the step that holds it.
- **Single precision:** call `solve_dense_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `hermite`

- **In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

- **Call:** `Math::RiceMath::Ode::hermite( $step, $t, $out )`. Import it with `use Math::RiceMath::Ode qw(hermite);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `step` | hash reference | none | the accepted step, from `solve_with`. | It holds the times, the states and the rates of change at both ends. |
| `t` | number | time | the time to read, in your unit of time. | It should lie inside the step. |
| `out` | array reference of numbers | state | room for the state. | It gets the smaller of `out.len()` and the state size. |

- **Result:** undef; interpolated state in out. The state at `t` in `out`.
- **Errors:** It does not return an error. A time outside the step gives a guess that gets worse far from the step. A step of zero length gives values that are not numbers. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $step = { t0 => 0, t1 => 1, y0 => [1], y1 => [0.36788], f0 => [-1], f1 => [-0.36788], n => 1 };
my $out  = [0];
hermite( $step, 0.5, $out );
printf "y(0.5)=%.6f\n", $out->[0];
```

```text
y(0.5)=0.604925
```

- **Method:** It fits a cubic curve through the states and the rates of change at both ends of the step.
- **Single precision:** call `hermite_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `solve_integral`

- **In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

- **Call:** `Math::RiceMath::Ode::solve_integral( $tableau, $f, $t0, $t1, $y, $integral, $options, $work )`. Import it with `use Math::RiceMath::Ode qw(solve_integral);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | string | none | as for `solve`. | none |
| `f` | code reference | none | as for `solve`. | none |
| `options` | hash reference or undef | none | as for `solve`. | none |
| `work` | array reference of numbers | none | as for `solve`. | none |
| `t0` | number | time | start time and end time. | Finite. |
| `t1` | number | time | start time and end time. | Finite. |
| `y` | array reference of numbers | state | the state. | At least one value, all finite. |
| `integral` | array reference of numbers | state times time | room for the areas. | At least `the number of values of `y`` values. The function sets them to 0 first. |

- **Result:** Stats hash; y and integral change. The statistics of the run. `y` holds the state at `t1`. `integral` holds the areas.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`), including an `integral` that is too short. The other failures are those of `solve`. When `t0` equals `t1`, the areas are 0 and `f` is not called. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $y, $area ) = ( [1], [0] );
solve_integral( 'bs23', $decay, 0, 1, $y, $area, $options, [ (0) x work_len( 4, 1 ) ] );
printf "y=%.6f area=%.6f\n", $y->[0], $area->[0];
```

```text
y=0.367879 area=0.632121
```

- **Method:** It adds the area of the cubic curve of each accepted step.
- **Single precision:** call `solve_integral_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `solve_event`

- **In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

- **Call:** `Math::RiceMath::Ode::solve_event( $tableau, $f, $g, $t0, $t1, $y, $options, $work )`. Import it with `use Math::RiceMath::Ode qw(solve_event);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | string | none | as for `solve`. | none |
| `f` | code reference | none | as for `solve`. | none |
| `options` | hash reference or undef | none | as for `solve`. | none |
| `g` | code reference | none | your event function. | It gives a number. The event is where the sign changes. |
| `t0` | number | time | start time and end time. | Finite. |
| `t1` | number | time | start time and end time. | Finite. |
| `y` | array reference of numbers | state | the state. | It holds the state at the event, or at `t1`, when you return. |
| `work` | array reference of numbers | none | work space of at least `work_len(S, n) + n` values. | none |

- **Result:** Event hash; y changes. An `Event`: whether the event was found, the time of it, and the statistics. `y` holds the state at the event.
- **Errors:** As for `solve`. A zero of `g` at `t0` is not an event. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $g     = sub { my ( $t, $y ) = @_; return $y->[0] - 0.5 };
my $event = solve_event( 'bs23', $decay, $g, 0, 2, [1], $options, [ (0) x ( work_len( 4, 1 ) + 1 ) ] );
printf "found=%d t=%.6f\n", $event->{found}, $event->{t};
```

```text
found=1 t=0.693147
```

- **Method:** It runs the adaptive solver, then finds the sign change inside the step with a bisection of the cubic curve.
- **Single precision:** call `solve_event_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `solve_event_dir`

- **In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

- **Call:** `Math::RiceMath::Ode::solve_event_dir( $tableau, $f, $g, $t0, $t1, $y, $event_options, $work )`. Import it with `use Math::RiceMath::Ode qw(solve_event_dir);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | string | none | as for `solve`. | none |
| `f` | code reference | none | as for `solve`. | none |
| `g` | code reference | none | your event function. | It gives a number. The event is where the sign changes. |
| `t0` | number | time | start time and end time. | Finite. |
| `t1` | number | time | start time and end time. | Finite. |
| `event_options` | hash reference or undef | none | the tolerances and the direction, made with a hash with the `direction` key. | The direction is 1 (rising), -1 (falling) or 0 (both). |
| `y` | array reference of numbers | state | the state. | It holds the state at the event, or at `t1`, when you return. |
| `work` | array reference of numbers | none | work space of at least `work_len(S, n) + n` values. | none |

- **Result:** Event hash; y changes. An `Event`, as for `solve_event`.
- **Errors:** The direction is not 1, -1 or 0 (`Math::RiceMath::Ode::Error::InvalidInput`, name `direction`). The other failures are those of `solve_event`. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $g       = sub { my ( $t, $y ) = @_; return $y->[0] - 0.5 };
my $eo      = { %{$options}, direction => 1 };
my $event   = solve_event_dir( 'bs23', $decay, $g, 0, 2, [1], $eo, [ (0) x ( work_len( 4, 1 ) + 1 ) ] );
printf "rising crossing found=%d\n", $event->{found};
```

```text
rising crossing found=0
```

- **Method:** It does the work of `solve_event`, and it accepts a sign change only in the direction that you ask for.
- **Single precision:** call `solve_event_dir_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `solve_fixed`

- **In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

- **Call:** `Math::RiceMath::Ode::solve_fixed( $tableau, $f, $t0, $t1, $steps, $y, $work )`. Import it with `use Math::RiceMath::Ode qw(solve_fixed);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | string | none | the method table. | The error estimate is not used. |
| `f` | code reference | none | your function for the rate of change. | none |
| `t0` | number | time | start time and end time. | Finite. |
| `t1` | number | time | start time and end time. | Finite. |
| `steps` | integer | none | the number of steps. | At least 1. |
| `y` | array reference of numbers | state | the state. | At least one value, all finite. |
| `work` | array reference of numbers | none | work space of at least `work_len(S, the number of values of `y`)` values. | none |

- **Result:** Stats hash; y changes. The statistics of the run. `y` holds the state at `t1`.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`): `t0` or `t1` is not finite, `steps` is 0, `y` is wrong, or `work` is too short. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $y = [1];
solve_fixed( 'bs23', $decay, 0, 1, 10, $y, [ (0) x work_len( 4, 1 ) ] );
printf "y=%.6f\n", $y->[0];
```

```text
y=0.367863
```

- **Method:** It takes `steps` steps of the size `(t1 - t0) / steps` with the table that you give.
- **Single precision:** call `solve_fixed_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `solve_fixed_richardson`

- **In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

- **Call:** `Math::RiceMath::Ode::solve_fixed_richardson( $tableau, $f, $t0, $t1, $steps, $y, $err, $work )`. Import it with `use Math::RiceMath::Ode qw(solve_fixed_richardson);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | string | none | the method table. | The error estimate is not used. |
| `f` | code reference | none | your function for the rate of change. | none |
| `t0` | number | time | start time and end time. | Finite. |
| `t1` | number | time | start time and end time. | Finite. |
| `steps` | integer | none | the number of steps. | At least 1. |
| `y` | array reference of numbers | state | the state. | At least one value, all finite. |
| `err` | array reference of numbers | state | room for the error estimate. | At least `the number of values of `y`` values. |
| `work` | array reference of numbers | none | work space of at least `richardson_work_len(S, the number of values of `y`)` values. | none |

- **Result:** Stats hash; y and err change. The statistics of the run. `y` holds the improved state. `err` holds the estimate of the error.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`): as for `solve_fixed`, or twice `steps` does not fit in a 32-bit number, or the method has order 0, or `err` or `work` is too short. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $y, $estimate ) = ( [1], [0] );
solve_fixed_richardson( 'bs23', $decay, 0, 1, 10, $y, $estimate, [ (0) x richardson_work_len( 4, 1 ) ] );
printf "y=%.8f error estimate=%.2e\n", $y->[0], abs $estimate->[0];
```

```text
y=0.36787953 error estimate=2.09e-06
```

- **Method:** It runs with `steps` and with `2 * steps` steps and uses the difference of the two results to estimate and remove the error.
- **Single precision:** call `solve_fixed_richardson_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `richardson_work_len`

- **In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

- **Call:** `Math::RiceMath::Ode::richardson_work_len( $stages, $n )`. Import it with `use Math::RiceMath::Ode qw(richardson_work_len);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `stages` | integer | none | the number of stages of the tableau. | none |
| `n` | integer | none | the number of values in the state. | none |

- **Result:** Work length `(stages + 4) * n`. The number of values that the work space must hold.
- **Errors:** It does not fail. Very large inputs can overflow the whole number. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
print richardson_work_len( 4, 3 ), "\n";
```

```text
24
```

- **Method:** It adds the work space of one run to the room for the extra results.
- **Single precision:** call `richardson_work_len_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `rosenbrock23`

- **In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

- **Call:** `Math::RiceMath::Ode::rosenbrock23( $f, $jac, $t0, $t1, $y, $options, $work, $pivots )`. Import it with `use Math::RiceMath::Ode qw(rosenbrock23);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | none | your function for the rate of change. | none |
| `jac` | code reference | none | your function for the Jacobian. | It writes the table of rates (row by row, `n * n` values) and the rate of change with time. |
| `t0` | number | time | start time and end time. | Finite. |
| `t1` | number | time | start time and end time. | Finite. |
| `y` | array reference of numbers | state | the state. | none |
| `options` | hash reference or undef | none | the tolerances, as for `solve`. | none |
| `work` | array reference of numbers | none | work space of at least `rosenbrock23_work_len(n)` values. | none |
| `pivots` | array reference of integers | none | room for `n` whole numbers. | none |

- **Result:** Stats hash; y, work and pivots change. The statistics of the run, with the count of Jacobians. `y` holds the state at `t1`.
- **Errors:** As for `solve`. A matrix of a step is singular (`Math::RiceMath::Ode::Error::SingularMatrix`). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $jac   = sub { return [ -1, 0 ] };
my $y     = [1];
my $stats = rosenbrock23( $decay, $jac, 0, 1, $y, $options, [ (0) x rosenbrock23_work_len(1) ], [0] );
printf "y=%.5f jacobians>0=%d\n", $y->[0], $stats->{jacobians} > 0 ? 1 : 0;
```

```text
y=0.36788 jacobians>0=1
```

- **Method:** It makes adaptive steps of the Rosenbrock 2(3) method and solves a linear system with LU factorisation in each step.
- **Single precision:** call `rosenbrock23_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `rosenbrock23_fd`

- **In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

- **Call:** `Math::RiceMath::Ode::rosenbrock23_fd( $f, $t0, $t1, $y, $options, $work, $pivots )`. Import it with `use Math::RiceMath::Ode qw(rosenbrock23_fd);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | none | your function for the rate of change. | none |
| `t0` | number | time | start time and end time. | Finite. |
| `t1` | number | time | start time and end time. | Finite. |
| `y` | array reference of numbers | state | the state. | none |
| `options` | hash reference or undef | none | the tolerances, as for `solve`. | none |
| `work` | array reference of numbers | none | work space of at least `rosenbrock23_fd_work_len(n)` values. | none |
| `pivots` | array reference of integers | none | room for `n` whole numbers. | none |

- **Result:** Stats hash; y, work and pivots change. The statistics of the run. `y` holds the state at `t1`.
- **Errors:** As for `rosenbrock23`. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $y     = [1];
my $stats = rosenbrock23_fd( $decay, 0, 1, $y, $options, [ (0) x rosenbrock23_fd_work_len(1) ], [0] );
printf "y=%.5f jacobians>0=%d\n", $y->[0], $stats->{jacobians} > 0 ? 1 : 0;
```

```text
y=0.36788 jacobians>0=1
```

- **Method:** It builds the Jacobian with small changes of each value (`fd_jacobian`) and then runs the same method as `rosenbrock23`.
- **Single precision:** call `rosenbrock23_fd_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `rosenbrock23_step`

- **In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

- **Call:** `Math::RiceMath::Ode::rosenbrock23_step( $f, $jac, $t, $h, $y, $out, $work, $pivots )`. Import it with `use Math::RiceMath::Ode qw(rosenbrock23_step);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | none | as for `rosenbrock23`. | none |
| `jac` | code reference | none | as for `rosenbrock23`. | none |
| `t` | number | time | the time at the start. | Finite. |
| `h` | number | time | the step size. | Finite and not 0. |
| `y` | array reference of numbers | state | the state at `t`. | none |
| `out` | array reference of numbers | state | room for the new state and then the error estimate. | `2 * n` values. |
| `work` | array reference of numbers | none | work space of at least `rosenbrock23_work_len(n)` values. | none |
| `pivots` | array reference of integers | none | room for `n` whole numbers. | none |

- **Result:** undef; out receives state then error; work and pivots change. The new state and the error estimate in `out`.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`). A matrix is singular (`Math::RiceMath::Ode::Error::SingularMatrix`). `f` is not finite (`Math::RiceMath::Ode::Error::NonFiniteValue`). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my $jac = sub { return [ -1, 0 ] };
my $out = [ 0, 0 ];
rosenbrock23_step( $decay, $jac, 0, 0.01, [1], $out, [ (0) x rosenbrock23_work_len(1) ], [0] );
printf "y=%.8f error=%.2e\n", $out->[0], abs $out->[1];
```

```text
y=0.99004979 error=4.01e-08
```

- **Method:** It solves one linear system with the matrix `I - h J / (2 + sqrt(2))` and combines the results into a second order answer and an error estimate.
- **Single precision:** call `rosenbrock23_step_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `rosenbrock23_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

- **Call:** `Math::RiceMath::Ode::rosenbrock23_work_len( $n )`. Import it with `use Math::RiceMath::Ode qw(rosenbrock23_work_len);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | none | the number of values in the state. | none |

- **Result:** Work length `n * n + 9 * n`. The number of values that the work space must hold.
- **Errors:** It does not fail. A very large `n` can overflow the whole number. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
print rosenbrock23_work_len(3), "\n";
```

```text
36
```

- **Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.
- **Single precision:** call `rosenbrock23_work_len_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `rosenbrock23_fd_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

- **Call:** `Math::RiceMath::Ode::rosenbrock23_fd_work_len( $n )`. Import it with `use Math::RiceMath::Ode qw(rosenbrock23_fd_work_len);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | none | the number of values in the state. | none |

- **Result:** Work length for the finite-difference solver. The number of values that the work space must hold.
- **Errors:** It does not fail. A very large `n` can overflow the whole number. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
print rosenbrock23_fd_work_len(3), "\n";
```

```text
45
```

- **Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.
- **Single precision:** call `rosenbrock23_fd_work_len_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `fd_jacobian`

- **In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

- **Call:** `Math::RiceMath::Ode::fd_jacobian( $f, $t, $y, $f0, $jy, $jt, $work )`. Import it with `use Math::RiceMath::Ode qw(fd_jacobian);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | none | your function for the rate of change. | none |
| `t` | number | time | the time. | Finite. |
| `y` | array reference of numbers | state | the state at `t`. | At least one value, all finite. |
| `f0` | array reference of numbers | state per time | the value of `f(t, y)`. | You must compute it first. |
| `jy` | array reference of numbers | none | room for the Jacobian, row by row. | `n * n` values. |
| `jt` | array reference of numbers | none | room for the rate of change with time. | `n` values. |
| `work` | array reference of numbers | none | work space of `2 * n` values. | none |

- **Result:** undef; jy and jt receive derivatives; work changes. The Jacobian in `jy` and the time derivative in `jt`.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`): `t` is not finite, `y` is empty or not finite, or `f0`, `jy`, `jt` or `work` is too short. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $jy, $jt ) = ( [0], [0] );
fd_jacobian( $decay, 0, [1], [-1], $jy, $jt, [ 0, 0 ] );
printf "dfdy=%.4f dfdt=%.4f\n", $jy->[0], $jt->[0];
```

```text
dfdy=-1.0000 dfdt=0.0000
```

- **Method:** It makes one small change in each value and in time and divides the change of `f` by the size of the change.
- **Single precision:** call `fd_jacobian_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `lu_factor`

- **In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

- **Call:** `Math::RiceMath::Ode::lu_factor( $a, $n, $pivots )`. Import it with `use Math::RiceMath::Ode qw(lu_factor);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | matrix units | the matrix. | It holds the two parts when the function returns, row by row, `n * n` values. |
| `n` | integer | none | the size of the matrix. | It holds the two parts when the function returns. At least 1. |
| `pivots` | array reference of integers | none | room for `n` whole numbers. | none |

- **Result:** undef; a and pivots change. `Ok`. The matrix `a` and the `pivots` hold the factors.
- **Errors:** `n` is 0, or `a` or `pivots` is too short (`Math::RiceMath::Ode::Error::InvalidInput`). A column has no usable number (`Math::RiceMath::Ode::Error::SingularMatrix`, with the column). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $a, $pivots ) = ( [ 2, 1, 1, 3 ], [ 0, 0 ] );
lu_factor( $a, 2, $pivots );
printf "pivots=%s u11=%.4f\n", join( q{,}, @{$pivots} ), $a->[3];
```

```text
pivots=0,1 u11=2.5000
```

- **Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.
- **Single precision:** call `lu_factor_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `lu_solve`

- **In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

- **Call:** `Math::RiceMath::Ode::lu_solve( $a, $n, $pivots, $b )`. Import it with `use Math::RiceMath::Ode qw(lu_solve);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | matrix units | the factors from `lu_factor`, row by row, `n * n` values. | none |
| `n` | integer | none | the size of the factors from `lu_factor`. | At least 1. |
| `pivots` | array reference of integers | none | the pivots from `lu_factor`. | Each less than `n`. |
| `b` | array reference of numbers | matrix units | the right-hand side. | At least `n` values. It holds the answer `x` when the function returns. |

- **Result:** undef; b becomes the solution. The answer `x` in `b`.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. A diagonal number is 0 (`Math::RiceMath::Ode::Error::SingularMatrix`). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $a, $pivots ) = ( [ 2, 1, 1, 3 ], [ 0, 0 ] );
lu_factor( $a, 2, $pivots );
my $b = [ 1, 2 ];
lu_solve( $a, 2, $pivots, $b );
printf "%.4f %.4f\n", @{$b};
```

```text
0.2000 0.6000
```

- **Method:** It applies the row swaps, then solves forward and then backward.
- **Single precision:** call `lu_solve_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `lu_solve_transpose`

- **In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

- **Call:** `Math::RiceMath::Ode::lu_solve_transpose( $a, $n, $pivots, $b )`. Import it with `use Math::RiceMath::Ode qw(lu_solve_transpose);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|


- **Result:** undef; b solves the transposed system. The answer `x` in `b`.
- **Errors:** As for `lu_solve`. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $a, $pivots ) = ( [ 2, 1, 1, 3 ], [ 0, 0 ] );
lu_factor( $a, 2, $pivots );
my $b = [ 1, 2 ];
lu_solve_transpose( $a, 2, $pivots, $b );
printf "%.4f %.4f\n", @{$b};
```

```text
0.2000 0.6000
```

- **Method:** It solves with the two parts in the reverse order and then undoes the row swaps.
- **Single precision:** call `lu_solve_transpose_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `lu_det`

- **In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

- **Call:** `Math::RiceMath::Ode::lu_det( $a, $n, $pivots )`. Import it with `use Math::RiceMath::Ode qw(lu_det);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | matrix units | the factors from `lu_factor`, row by row, `n * n` values. | none |
| `n` | integer | none | the size of the factors from `lu_factor`. | At least 1. |
| `pivots` | array reference of integers | none | the pivots from `lu_factor`. | none |

- **Result:** Determinant from LU factors. The determinant.
- **Errors:** `n` is 0, the factors are too short or a pivot is not less than `n` (`Math::RiceMath::Ode::Error::InvalidInput`). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $a, $pivots ) = ( [ 2, 1, 1, 3 ], [ 0, 0 ] );
lu_factor( $a, 2, $pivots );
printf "det=%.4f\n", lu_det( $a, 2, $pivots );
```

```text
det=5.0000
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.
- **Single precision:** call `lu_det_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `matrix_norm1`

- **In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

- **Call:** `Math::RiceMath::Ode::matrix_norm1( $a, $n )`. Import it with `use Math::RiceMath::Ode qw(matrix_norm1);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | matrix units | the original matrix, before `lu_factor`, row by row, `n * n` values. | none |
| `n` | integer | none | the size of the original matrix, before `lu_factor`. | At least 1. |

- **Result:** Matrix 1-norm before factorization. One number, the largest column sum.
- **Errors:** `n` is 0, or the storage is too short (`Math::RiceMath::Ode::Error::InvalidInput`). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
printf "norm1=%.4f\n", matrix_norm1( [ 2, 1, 1, 3 ], 2 );
```

```text
norm1=4.0000
```

- **Method:** It adds the absolute values in each column and takes the largest sum.
- **Single precision:** call `matrix_norm1_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `lu_rcond1`

- **In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

- **Call:** `Math::RiceMath::Ode::lu_rcond1( $a, $n, $pivots, $anorm, $work )`. Import it with `use Math::RiceMath::Ode qw(lu_rcond1);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | matrix units | the factors from `lu_factor`, row by row, `n * n` values. | none |
| `n` | integer | none | the size of the factors from `lu_factor`. | At least 1. |
| `pivots` | array reference of integers | none | the pivots from `lu_factor`. | none |
| `anorm` | number | matrix units | the result of `matrix_norm1` for the original matrix. | Finite and at least 0. |
| `work` | array reference of numbers | none | work space. | Read the rustdoc for the size. |

- **Result:** Reciprocal condition estimate; work changes. An estimate of one divided by the condition number, between 0 and 1.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`), including `anorm` that is not finite or is negative. A diagonal number is 0 (`Math::RiceMath::Ode::Error::SingularMatrix`). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $a, $pivots ) = ( [ 2, 1, 1, 3 ], [ 0, 0 ] );
my $anorm = matrix_norm1( $a, 2 );
lu_factor( $a, 2, $pivots );
printf "rcond=%.4f\n", lu_rcond1( $a, 2, $pivots, $anorm, [ 0, 0, 0, 0 ] );
```

```text
rcond=0.3125
```

- **Method:** It estimates the size of the inverse with at most five rounds of the Hager method.
- **Single precision:** call `lu_rcond1_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `band_len`

- **In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

- **Call:** `Math::RiceMath::Ode::band_len( $n, $kl, $ku )`. Import it with `use Math::RiceMath::Ode qw(band_len);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | none | the size of the matrix. | none |
| `kl` | integer | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | integer | none | the number of diagonals below and above the main diagonal. | none |

- **Result:** Band storage length. The number of values of the storage.
- **Errors:** It does not fail. A very large input can overflow the whole number. The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
print band_len( 3, 1, 1 ), "\n";
```

```text
12
```

- **Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.
- **Single precision:** call `band_len_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `band_lu_factor`

- **In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

- **Call:** `Math::RiceMath::Ode::band_lu_factor( $ab, $n, $kl, $ku, $pivots )`. Import it with `use Math::RiceMath::Ode qw(band_lu_factor);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | none | the size of the matrix. | At least 1. |
| `kl` | integer | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | integer | none | the number of diagonals below and above the main diagonal. | none |
| `ab` | array reference of numbers | matrix units | the matrix in band storage. | At least `band_len(n, kl, ku)` values. It holds the factors when the function returns. |
| `pivots` | array reference of integers | none | room for `n` whole numbers. | none |

- **Result:** undef; ab and pivots change. `Ok`. `ab` and `pivots` hold the factors.
- **Errors:** `n` is 0 or a storage is too short (`Math::RiceMath::Ode::Error::InvalidInput`). A pivot is 0 (`Math::RiceMath::Ode::Error::SingularMatrix`, with the column). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $ab, $pivots ) = ( [ 0, 0, 2, 1, 0, 1, 2, 1, 0, 1, 2, 0 ], [ 0, 0, 0 ] );
band_lu_factor( $ab, 3, 1, 1, $pivots );
printf "pivots=%s\n", join q{,}, @{$pivots};
```

```text
pivots=0,1,2
```

- **Method:** It does Gaussian elimination with row swaps, inside the band.
- **Single precision:** call `band_lu_factor_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `band_lu_solve`

- **In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

- **Call:** `Math::RiceMath::Ode::band_lu_solve( $ab, $n, $kl, $ku, $pivots, $b )`. Import it with `use Math::RiceMath::Ode qw(band_lu_solve);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | none | the size of the matrix. | At least 1. |
| `kl` | integer | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | integer | none | the number of diagonals below and above the main diagonal. | none |
| `ab` | array reference of numbers | matrix units | the factors of `band_lu_factor`. | none |
| `pivots` | array reference of integers | none | the pivots of `band_lu_factor`. | none |
| `b` | array reference of numbers | matrix units | the right-hand side, at least `n` values. | It holds `x` when the function returns. |

- **Result:** undef; b becomes the solution. The answer `x` in `b`.
- **Errors:** An input is not valid (`Math::RiceMath::Ode::Error::InvalidInput`): `n` is 0, a storage is too short, a pivot is out of its band. A diagonal number is 0 (`Math::RiceMath::Ode::Error::SingularMatrix`). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $ab, $pivots ) = ( [ 0, 0, 2, 1, 0, 1, 2, 1, 0, 1, 2, 0 ], [ 0, 0, 0 ] );
band_lu_factor( $ab, 3, 1, 1, $pivots );
my $b = [ 1, 2, 3 ];
band_lu_solve( $ab, 3, 1, 1, $pivots, $b );
printf "%.4f %.4f %.4f\n", @{$b};
```

```text
0.5000 0.0000 1.5000
```

- **Method:** It applies the row swaps and solves forward and then backward inside the band.
- **Single precision:** call `band_lu_solve_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

### `band_lu_det`

- **In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

- **Call:** `Math::RiceMath::Ode::band_lu_det( $ab, $n, $kl, $ku, $pivots )`. Import it with `use Math::RiceMath::Ode qw(band_lu_det);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | none | the size of the matrix. | At least 1. |
| `kl` | integer | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | integer | none | the number of diagonals below and above the main diagonal. | none |
| `ab` | array reference of numbers | matrix units | the factors of `band_lu_factor`. | none |
| `pivots` | array reference of integers | none | the pivots of `band_lu_factor`. | none |

- **Result:** Determinant from band factors. The determinant.
- **Errors:** `n` is 0, a storage is too short or a pivot is out of its band (`Math::RiceMath::Ode::Error::InvalidInput`). The call throws an exception object. Catch it with `eval` (see [Errors](#errors)).
- **Example:**

```perl
my ( $ab, $pivots ) = ( [ 0, 0, 2, 1, 0, 1, 2, 1, 0, 1, 2, 0 ], [ 0, 0, 0 ] );
band_lu_factor( $ab, 3, 1, 1, $pivots );
printf "det=%.4f\n", band_lu_det( $ab, 3, 1, 1, $pivots );
```

```text
det=4.0000
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.
- **Single precision:** call `band_lu_det_f32` with the same arguments. It rounds the inputs, the callback results and the outputs to single precision.

## DOP853, order 8

New: the method DOP853 (order 8, error estimate of order 5 and 3, dense output of order 7). The Perl functions have the names of the C library without the prefix `rm_ode_`.
Units: time in the unit of `t`, state in the unit of the state; `rtol` has no unit and `atol` has the unit of the state. A wrong input or a size that is too small gives the error `InvalidInput` (see Errors). An error in your callback stops the call and is returned as an error; it does not cross the C call.

- `dop853_work_len`, `dop853_step`, `dop853_error_norm`, `dop853_dense_prepare`, `dop853_dense_eval`, `dop853_solve`, `dop853_solve_dense`, `dop853_solve_event`, each with a single-precision twin: `dop853_work_len_f32`, `dop853_step_f32`, `dop853_error_norm_f32`, `dop853_dense_prepare_f32`, `dop853_dense_eval_f32`, `dop853_solve_f32`, `dop853_solve_dense_f32`, `dop853_solve_event_f32`.
- Call: `dop853_solve( $f, $t0, $t1, $y, $options, $work )`; `$y` changes in place; `$work` has at least `dop853_work_len(n)` values. `dop853_step( $f, $t, $h, $y, $k, $y_new, $err5, $err3 )` needs `$k` with 26 values for n = 2 (`k[0..n)` is `f(t, y)`). `dop853_solve_event( $f, $g, ... )` gives the event record.

Example (a decay `y' = -y`, `rtol` 1e-10, `atol` 1e-12, from 0 to 1):

```perl
use Math::RiceMath::Ode qw(dop853_work_len dop853_solve);
my $y = [1];
dop853_solve( sub { [ -$_[1][0] ] }, 0, 1, $y, { rtol => 1e-10, atol => 1e-12 }, [ (0) x dop853_work_len(1) ] );
printf "%.6f\n", $y->[0];
```

```text
0.367879
```

The exact value is exp(-1) = 0.367879441171. The values come from the C library and the reference file `tests/data/dop853.tsv` (tolerance 1e-11, as the Rust test).

## Errors

A failing call throws an exception object. Catch it with `eval`. Save `$@` at once, and test its class with `->isa`:

```perl
my $ok = eval { solve( 'rk4', $decay, 0, 1, [1], undef, [ (0) x work_len( 4, 1 ) ] ); 1 };
my $error = $@;
print $error->kind_name, "\n" if !$ok && ref $error && $error->isa('Math::RiceMath::Ode::Error');
```

- The base class is `Math::RiceMath::Ode::Error`.
- The subclasses are `InvalidInput`, `StepSizeTooSmall`, `TooManySteps`, `NonFiniteValue`, `SingularMatrix`, `NullPointer`, `Panic`, `UnknownError` and `LibraryNotFound`. Each is in the namespace `Math::RiceMath::Ode::Error::`.
- Fields (methods of the object): `status`, `kind`, `kind_name`, `position` (the zero-based argument position, or undef), `field` (the name of the wrong input, for example `rtol`), `reason` and `set`.
- These fields are undef when they do not apply: `expected`, `found`, `index`, `expected_value` and `found_value`. A singular matrix gives the zero-based column in `index`. A time error gives `t` in `found_value`.
- Turned into a string, the object gives a readable message.
- A wrong number of arguments or an unknown tableau name can give a plain Carp exception. An exception thrown by your own callback keeps its value.

## Number types

- Unsuffixed functions use double precision (`f64`). The `_f32` functions round inputs, callback results and outputs to single precision.
- `options` is `undef` for the defaults, or a hash reference with `rtol` (1e-3), `atol` (1e-6), `first_step` (0, automatic), `max_step` (infinity) and `max_steps` (100000). Tolerances are finite and at least 0, and they are not both 0.
- `event_options` is the same hash with `direction`: -1 falling, 0 either (the default), 1 rising.
- A stats result is a hash reference with `steps`, `accepted`, `rejected`, `evaluations` and `jacobians`. An event result is `{ found, t, stats }`.
- Units: use your own units, in the same way everywhere. Times have time units, states have state units, and derivatives have state per time. Lengths and counts count values or calls.

## Accuracy

The Perl tests run the same cases as the Rust tests, through the C library. The results have the same bits as the Rust results, for `f64` and for `f32`.

- What was compared: the [validation report](https://github.com/ricemath/ricemath-ode/blob/main/docs/validation-report.json) lists the measured records for `f32` and `f64` for every function that has reference data. The Rust results were compared with reference values from mpmath, with independent formulas, and with scipy and numpy.
- The largest error: the `worst` value of a record is its largest normalised error against the reference values.
- This is not an absolute error. It is not a promise for every problem.

Not in this language: error_norm_batch, hermite_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

Newest first. The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md).

- **Released on CPAN.** The Perl module `Math::RiceMath::Ode`, version 0.1.2, is on CPAN. Install it with `cpanm Math::RiceMath::Ode`, or build it from a checkout, as the Install section shows. It has the same functions as the Rust crate, in double and single precision.
- Other languages: the Rust crate `ricemath-ode` has the releases 0.1.0 and 0.1.1 (both 2026-12-08). The Python package and the JavaScript package have the release 0.1.1 (2026-12-11). They add nothing for the users of this page.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ode/issues).

## Technical notes

These notes are for people who maintain the binding.

### Status

`perl/` is the `Math::RiceMath::Ode` distribution, version 0.1.2.
It needs Perl 5.20 or later and FFI::Platypus 2.00 or later; tests also need
Test2::V0. The CPAN workflow tests tagged releases and publishes them. The gate
does not upload to CPAN.

### Why this route

FFI::Platypus calls the shared [C library](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md), which calls the Rust core.
The binding marshals arrays, callbacks and result structs; it does not implement
solver formulas. The fixture replay checks the same numeric bits, status codes
and error detail fields as the native core for f64 and f32.

### Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

- `perl -c` on modules, tests, scripts and Makefile.PL; `podchecker` on modules.
- `perlcritic` at severity 3 using `perl/.perlcriticrc`.
- `perltidy -st` using `perl/.perltidyrc`, compared with each source file.
- `prove -I perl/lib -r perl/t`, with the release library in `RICEMATH_ODE_LIB`
  and native fixture results in `RICEMATH_ODE_RESULTS`.

The gate skips optional unavailable tools with a reason; the prove step requires
FFI::Platypus and Test2::V0. Lint exceptions use only
`## no critic (Policy::Name) -- reason` with the specific policy and explanation.
`perl/t/20-docs.t` checks every export name, the exact script block and each output
line, reporting its line number on a mismatch. `perl/t/21-dist.t` builds in a
cleaned temporary copy, checks MANIFEST and inspects the tarball; it skips with a
reason if make is absent. Each new test has a runtime below one minute.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Radau IIA and BDF functions

These functions solve stiff problems, with very fast and very slow changes together. `radau5` uses the Radau IIA method of order 5 and `bdf` uses a BDF method of order 1 to 5. The `_fd` forms estimate the Jacobian. Each function has a single-precision twin with the suffix `_f32`. The callback `$jac` gets `( $t, $y )` and returns an array reference of the n by n Jacobian by rows. `$y` changes in place.

- Names: `radau5`, `radau5_fd`, `radau5_mass`, `radau5_mass_fd`, `bdf`, `bdf_fd`, `bdf_band`, `bdf_fixed`, `radau5_interp`, `bdf_interp`.
- `radau5( $f, $jac, $t0, $t1, $y, $options, $work, $pivots )`, `radau5_fd`, `radau5_mass( $f, $jac, $mass, ... )`, `radau5_mass_fd`: `$work` has at least `radau5_fd_work_len(n)` values and `$pivots` has 3 * n values. `$mass` is the n by n mass matrix by rows.
- `bdf( $f, $jac, $t0, $t1, $y, $options, $work, $pivots )`, `bdf_fd`: `$work` has at least `bdf_fd_work_len(n)` values and `$pivots` has n values.
- `bdf_band( $f, $jac, $kl, $ku, $t0, $t1, $y, $options, $work, $pivots )`: `$work` has at least `bdf_band_work_len(n, kl, ku)` values.
- `bdf_fixed( $order, $steps, $f, $jac, $t0, $h, $hist, $y, $work, $pivots )`: fixed steps from the history `$hist`, a diagnostic.
- `radau5_interp( $theta, $y0, $z, $out )` and `bdf_interp( $s, $order, $d, $out )`: the value inside a step.
- `radau5_work_len`, `radau5_fd_work_len`, `bdf_work_len`, `bdf_fd_work_len`, `bdf_band_work_len`: the work sizes.
- `radau5_f32`, `radau5_fd_f32`, `radau5_mass_f32`, `radau5_mass_fd_f32`, `radau5_interp_f32`, `radau5_work_len_f32`, `radau5_fd_work_len_f32`, `bdf_f32`, `bdf_fd_f32`, `bdf_band_f32`, `bdf_interp_f32`, `bdf_fixed_f32`, `bdf_work_len_f32`, `bdf_fd_work_len_f32`, `bdf_band_work_len_f32`: the single-precision twins.

### Implicit equations with algebraic constraints (index 1)

These functions solve `F(t, y, y') = 0` where some equations have no derivative. Give start values that satisfy `F(t0, y, yp) = 0`; repair them with `dae_consistent_start` when they do not.

- Names: `dae`, `dae_fd`, `dae_band`, `dae_differential`, `dae_consistent_start`, `dae_consistent_start_fd`.
- `dae( $f, $jac, $t0, $t1, $y, $yp, $options, $work, $pivots )`: `$f` gets `( $t, $y, $yp )` and returns the residual; `$jac` gets `( $t, $y, $yp, $c )` and returns `dF/dy + c dF/dy'` by rows. `$y` and `$yp` change in place.
- `dae_work_len`, `dae_fd_work_len`, `dae_band_work_len`, `dae_consistent_start_work_len`, `dae_consistent_start_fd_work_len`: the work sizes; `$pivots` has n values.
- `dae_f32`, `dae_fd_f32`, `dae_band_f32`, `dae_differential_f32`, `dae_consistent_start_f32`, `dae_consistent_start_fd_f32`, `dae_work_len_f32`, `dae_fd_work_len_f32`, `dae_band_work_len_f32`, `dae_consistent_start_work_len_f32`, `dae_consistent_start_fd_work_len_f32`: the single-precision twins.
- `dae_observe` is not in Perl: it needs a per-step callback with native history arrays; call the C library.
- A bad input throws an exception object. An exception in a callback is thrown again after the call.

Perl does not offer these functions, for the reason given:

- `rm_ode_radau5_tableau` and its `_f32` form: the constants of the method; read them from the C library.
- `rm_ode_radau5_observe` and its `_f32` form: a per-step callback with native stage arrays; call the C library.
- `rm_ode_bdf_observe` and its `_f32` form: a per-step callback with native history arrays; call the C library.
