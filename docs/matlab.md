# MATLAB and Octave functions

## Status

The `ricemath.ode` functions are not published. They use one MEX gateway over the
[C library](c-api.md). The Octave package is a local binary archive; rebuild it for
the target platform and Octave ABI. No File Exchange upload has been made.

## Build with Octave

From the repository root, with Rust, Python 3, Octave >= 8.0.0 and `mkoctfile` installed,
run the same static library and gateway commands as the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-ode-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_ode_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_ode_mex.mex
```

For checkout use, add the wrappers and gateway to the Octave path:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
run('matlab/examples/example.m');
```

To build and install an Octave package, use an output directory outside the checkout:

```matlab
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_ode_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-ode');
```

For package use in a fresh session, `pkg load ricemath-ode` supplies the paths.
`build_pkg` reads the version from DESCRIPTION and checks it against Cargo.toml.
It stages the `.m` helpers from `matlab/src`, generated `+ricemath` namespace and
MEX binary under the output directory, writes INDEX from the generator's `--list`,
and includes LICENSE-MIT and LICENSE-APACHE (plus Octave's required COPYING).
The staging folder is removed on return. The archive remains at
`<out_dir>/ricemath-ode-0.1.0.tar.gz`. The builder requires Python 3 for `--list`;
installation of the resulting binary archive needs neither Rust nor Python.

## Build with MATLAB

Build the same Rust static library first. With a configured MATLAB C compiler,
the Linux command from the repository root is:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_ode_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_ode_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Adjust platform libraries for other systems. MATLAB compilation and `checkcode`
are owner steps (D54): the gate has no MATLAB licence and does not run them.
The Octave package builder is for Octave; MATLAB uses the checkout paths above.

## API

Calls use the `ricemath.ode` namespace. In the table, the C export column gives the
double export; numeric exports also have `_f32` counterparts except the shared
count helpers (`work_len`, `richardson_work_len`, `rosenbrock23_work_len`,
`rosenbrock23_fd_work_len`, `band_len`, `method_stages`). `error_kind`,
`error_kind_name` and `version` are also shared.

Full real numeric inputs are required. Any `single` input, including a field in
options, selects f32; otherwise the gateway uses f64. Numeric buffers are returned
as columns in the selected precision; inputs are copied, not overwritten. Supply
row-major flattened matrices, for example `reshape(A.', [], 1)`. Pivot indices are
zero-based. Scalar helpers broadcast compatible array shapes; slice calls operate
on one vector system. Counts and method codes are dimensionless, times use the
caller's time unit, states use state units, and derivatives use state/time.

`f(t,y)` returns an n-vector. `jac(t,y)` returns `[J(: in row-major order); dfdt]`,
with n*n+n elements. `g(t,y)` and `observe(t,y)` return real scalars; a nonzero
observer result stops integration. Callback exceptions are rethrown after C returns.
`step` below is an accepted-step struct with `t0,t1,y0,y1,f0,f1` fields.

All options have `rtol`, `atol`, `first_step`, `max_step`, `max_steps`. Defaults are
1e-3, 1e-6, 0 (automatic), Inf and 100000. Relative tolerance is dimensionless;
absolute tolerance uses state units. Statistics contain `steps`, `accepted`,
`rejected`, `evaluations`, `jacobians`, with `steps = accepted + rejected`.
In the table, `out` in solver results means these statistics, except for event
results where `out` has `t`, `found`, `stats`. Work buffers are allocated by the gateway.

| C export | MATLAB call (arguments) | Result fields or value |
|---|---|---|
| `rm_ode_band_len` | `ricemath.ode.band_len(n, kl, ku)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_band_lu_det` | `ricemath.ode.band_lu_det(ab, n, kl, ku, pivots)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_band_lu_factor` | `ricemath.ode.band_lu_factor(ab, n, kl, ku)` | Struct: ab, pivots |
| `rm_ode_band_lu_solve` | `ricemath.ode.band_lu_solve(ab, n, kl, ku, pivots, b)` | Numeric column vector |
| `rm_ode_default_options` | `ricemath.ode.default_options([precision_exemplar])` | Struct: rtol, atol, first_step, max_step, max_steps |
| `rm_ode_error_kind` | `ricemath.ode.error_kind(code)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_error_kind_name` | `ricemath.ode.error_kind_name(code)` | Character string; cell array for arrays |
| `rm_ode_error_norm` | `ricemath.ode.error_norm(err, y0, y1, n, atol, rtol)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_fd_jacobian` | `ricemath.ode.fd_jacobian(f, t, y, n, f0)` | Struct: jy (row-major), jt |
| `rm_ode_hermite` | `ricemath.ode.hermite(step, t)` | Numeric column vector |
| `rm_ode_initial_step` | `ricemath.ode.initial_step(f, t0, t1, y, f0, n, q, options)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_lu_det` | `ricemath.ode.lu_det(a, n, pivots)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_lu_factor` | `ricemath.ode.lu_factor(a, n)` | Struct: a, pivots |
| `rm_ode_lu_rcond1` | `ricemath.ode.lu_rcond1(a, n, pivots, anorm)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_lu_solve` | `ricemath.ode.lu_solve(a, n, pivots, b)` | Numeric column vector |
| `rm_ode_lu_solve_transpose` | `ricemath.ode.lu_solve_transpose(a, n, pivots, b)` | Numeric column vector |
| `rm_ode_matrix_norm1` | `ricemath.ode.matrix_norm1(a, n)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_method_stages` | `ricemath.ode.method_stages(method)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_richardson_work_len` | `ricemath.ode.richardson_work_len(stages, n)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_rosenbrock23` | `ricemath.ode.rosenbrock23(f, jac, t0, t1, y, n, options)` | Struct: y, pivots, out |
| `rm_ode_rosenbrock23_fd` | `ricemath.ode.rosenbrock23_fd(f, t0, t1, y, n, options)` | Struct: y, pivots, out |
| `rm_ode_rosenbrock23_fd_work_len` | `ricemath.ode.rosenbrock23_fd_work_len(n)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_rosenbrock23_step` | `ricemath.ode.rosenbrock23_step(f, jac, t, h, y, n)` | Struct: out (state then error), pivots |
| `rm_ode_rosenbrock23_work_len` | `ricemath.ode.rosenbrock23_work_len(n)` | Numeric scalar (broadcast array for scalar helpers) |
| `rm_ode_solve` | `ricemath.ode.solve(method, f, t0, t1, y, n, options)` | Struct: y, out |
| `rm_ode_solve_dense` | `ricemath.ode.solve_dense(method, f, t0, y, n, t_out, options)` | Struct: y, y_out (grouped by time), out |
| `rm_ode_solve_event` | `ricemath.ode.solve_event(method, f, g, t0, t1, y, n, options)` | Struct: y, out |
| `rm_ode_solve_event_dir` | `ricemath.ode.solve_event_dir(method, f, g, t0, t1, y, n, options, direction)` | Struct: y, out |
| `rm_ode_solve_fixed` | `ricemath.ode.solve_fixed(method, f, t0, t1, steps, y, n)` | Struct: y, out |
| `rm_ode_solve_fixed_richardson` | `ricemath.ode.solve_fixed_richardson(method, f, t0, t1, steps, y, n)` | Struct: y, err, out |
| `rm_ode_solve_integral` | `ricemath.ode.solve_integral(method, f, t0, t1, y, n, options)` | Struct: y, integral, out |
| `rm_ode_solve_with` | `ricemath.ode.solve_with(method, f, observe, t0, t1, y, n, options)` | Struct: y, out |
| `rm_ode_step` | `ricemath.ode.step(method, f, t, h, y, n, k)` | Struct: k, y_new, err |
| `rm_ode_validate_options` | `ricemath.ode.validate_options(options)` | Validated options struct |
| `rm_ode_version` | `ricemath.ode.version()` | Version character string |
| `rm_ode_work_len` | `ricemath.ode.work_len(stages, n)` | Numeric scalar (broadcast array for scalar helpers) |

Method codes are 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP, 4 RK4,
5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38.
Adaptive solves need an embedded error estimate. Dense output and events use
cubic Hermite interpolation; an initial event zero does not count. Event direction
is -1 falling, 0 either, +1 rising in integration order.

One output, `result = ricemath.ode.solve(...)`, raises on a core failure.
Two outputs, `[result, err] = ricemath.ode.solve(...)`, return `err = []` on
success; on a core failure `result = []` and `err` contains `status`, `kind_name`,
`field`, `reason`, `message`, and `position` when the C status encodes an argument.
Positions are zero-based C argument positions. Optional detail fields are
`expected`, `found`, `index` (uint64), `expected_value`, `found_value` (double),
present only when set by C. Singular matrices set `index`; solver failures set
`found_value` to the time. No h value is supplied.

Exception identifiers are `ricemath:ode:<kind_name>`: `invalid_input`,
`step_size_too_small`, `too_many_steps`, `non_finite_value`, `singular_matrix`,
`null_pointer`, `panic`, `unknown_error`. Wrapper shape/type errors still throw
`ricemath:ode:invalid_input` in either output form. Callback validation throws
`ricemath:ode:callback`; user callback exceptions retain their original identifier.

## Bits

For the same representable inputs and callback values, the MEX gateway preserves
Rust core IEEE bits in double and single. The wrapper converts callback values
to the selected precision at the C boundary. Host transcendental callback functions
can differ from Rust/libm callbacks; use the fixture callbacks for bit comparisons.
`matlab/tests/test_replay.m` replays every fixture row against native Rust results,
including equal result bits, error codes and detail fields.

## Lint and tests

Run `tools/gate.sh` from the root. It checks generated files with
`python3 -I tools/matlab/gen_mex.py --check`, runs miss_hit `mh_style`, `mh_lint`
and `mh_metric --ci` (or `--brief` where supported), and lints the gateway C with
gcc, clang-tidy and cppcheck when installed. MATLAB lint exceptions must use
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`.

The gate builds the MEX binary, generates native fixture results and runs every
`matlab/tests/test_*.m` through `matlab/tests/run_tests.m`. The new tests each run
under one minute: `test_docs.m` compares the script and output with this page,
checks the catalog, and verifies that a changed output line is identified;
`test_pkg.m` builds and installs the archive with a temporary prefix and registry,
loads it in an isolated Octave process, calls a helper and a single-precision solver,
uninstalls it and removes temporary folders with `onCleanup`. It checks that
build/install leaves the checkout unchanged.

## Example

The checked script is [matlab/examples/example.m](../matlab/examples/example.m).
After setting the checkout paths, run it to integrate decay, locate an event,
solve a linear system and inspect a two-output error:

```matlab
% Example calls through the MATLAB/Octave C gateway.
% Copyright (c) 2026 Kevin J. Rice
options = ricemath.ode.default_options();
options.rtol = 1e-8;
options.atol = 1e-10;
solution = ricemath.ode.solve(1, @(t, y) -y, 0, 1, 1, 1, options);
fprintf('solve: y=%.12g\n', solution.y);
event = ricemath.ode.solve_event(1, @(t, y) -y, @(t, y) y - .5, ...
                                 0, 1, 1, 1, options);
fprintf('event: found=%.12g t=%.12g\n', event.out.found, event.out.t);
factors = ricemath.ode.lu_factor([4; 0; 0; 2], 2);
x = ricemath.ode.lu_solve(factors.a, 2, factors.pivots, [8; 6]);
fprintf('lu: x=%.12g %.12g\n', x);
[result, err] = ricemath.ode.method_stages(99);
fprintf('error: empty=%.12g code=%.12g kind=%s field=%s\n', ...
        isempty(result), err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
solve: y=0.367879441976
event: found=1 t=0.693147041684
lu: x=2 3
error: empty=1 code=257 kind=invalid_input field=method
```
