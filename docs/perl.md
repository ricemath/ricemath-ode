# Perl binding

## Status

`perl/` is the unpublished `Math::RiceMath::Ode` distribution, version 0.1.0.
It is not on CPAN. It needs Perl 5.20 or later and FFI::Platypus 2.00 or later;
tests also need Test2::V0. No CPAN upload is part of the gate.

## Why this route

FFI::Platypus calls the shared [C library](c-api.md), which calls the Rust core.
The binding marshals arrays, callbacks and result structs; it does not implement
solver formulas. The fixture replay checks the same numeric bits, status codes
and error detail fields as the native core for f64 and f32.

## Setup

Build the shared library and run the example from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-ode-capi
perl -Iperl/lib perl/examples/example.pl
```

FFI::Platypus must be installed in Perl's module search path. If installed locally,
include its directory in `PERL5LIB`. The default library path is
`target/release/libricemath_ode_capi.so` relative to the checkout (`.dylib` on macOS).
For an installed distribution or a different shared library, set
`RICEMATH_ODE_LIB` to an existing shared-library file's absolute path. A missing
library throws `Math::RiceMath::Ode::Error::LibraryNotFound` with the attempted paths.

For a local distribution build, run these commands inside `perl/`:

```sh
perl Makefile.PL
make distcheck
make dist
```

This builds a tarball locally. The gate performs these commands on a temporary
copy outside the checkout and checks that the example and documentation tests
are packaged. It does not install or publish the distribution.

## API

Import only the required functions with `use Math::RiceMath::Ode qw(solve work_len);`.
All arguments are positional. Every listed function has an explicitly named
`_f32` twin in the table. Unsuffixed functions marshal double precision; `_f32`
functions round inputs, callback results and outputs to single precision.
The two `work_len` and `richardson_work_len` variants share their C size helpers.

Arrays are array references, pre-sized by the caller, including writable output,
work and pivot arrays. Lengths are inferred from those arrays unless `n` is an
explicit argument. Array outputs are updated in place; functions with no scalar
or struct result return `undef`. Work buffers are scratch storage and may change.
Use separate arrays for inputs and writable outputs. A failing call can leave
in-place arrays changed; there is no rollback.

| Function | Arguments in order | Result and output arrays |
|---|---|---|
| `error_norm`, `error_norm_f32` | err, y0, y1, atol, rtol | Scaled RMS error |
| `initial_step`, `initial_step_f32` | f, t0, t1, y0, f0, q, options, work | Initial step magnitude; work changes |
| `hermite`, `hermite_f32` | step, t, out | undef; interpolated state in out |
| `step`, `step_f32` | tableau, f, t, h, y, k, y_new, err | undef; k, y_new and err change |
| `work_len`, `work_len_f32` | stages, n | Work length `(stages + 2) * n` |
| `solve`, `solve_f32` | tableau, f, t0, t1, y, options, work | Stats hash; y changes |
| `solve_with`, `solve_with_f32` | tableau, f, t0, t1, y, options, work, observe | Stats hash; y changes |
| `solve_dense`, `solve_dense_f32` | tableau, f, t0, y, t_out, y_out, options, work | Stats hash; y and y_out change |
| `solve_integral`, `solve_integral_f32` | tableau, f, t0, t1, y, integral, options, work | Stats hash; y and integral change |
| `solve_event`, `solve_event_f32` | tableau, f, g, t0, t1, y, options, work | Event hash; y changes |
| `solve_event_dir`, `solve_event_dir_f32` | tableau, f, g, t0, t1, y, event_options, work | Event hash; y changes |
| `solve_fixed`, `solve_fixed_f32` | tableau, f, t0, t1, steps, y, work | Stats hash; y changes |
| `richardson_work_len`, `richardson_work_len_f32` | stages, n | Work length `(stages + 4) * n` |
| `solve_fixed_richardson`, `solve_fixed_richardson_f32` | tableau, f, t0, t1, steps, y, err, work | Stats hash; y and err change |
| `lu_factor`, `lu_factor_f32` | a, n, pivots | undef; a and pivots change |
| `lu_solve`, `lu_solve_f32` | a, n, pivots, b | undef; b becomes the solution |
| `band_len`, `band_len_f32` | n, kl, ku | Band storage length |
| `band_lu_factor`, `band_lu_factor_f32` | ab, n, kl, ku, pivots | undef; ab and pivots change |
| `band_lu_solve`, `band_lu_solve_f32` | ab, n, kl, ku, pivots, b | undef; b becomes the solution |
| `lu_det`, `lu_det_f32` | a, n, pivots | Determinant from LU factors |
| `lu_solve_transpose`, `lu_solve_transpose_f32` | a, n, pivots, b | undef; b solves the transposed system |
| `band_lu_det`, `band_lu_det_f32` | ab, n, kl, ku, pivots | Determinant from band factors |
| `matrix_norm1`, `matrix_norm1_f32` | a, n | Matrix 1-norm before factorization |
| `lu_rcond1`, `lu_rcond1_f32` | a, n, pivots, anorm, work | Reciprocal condition estimate; work changes |
| `rosenbrock23_work_len`, `rosenbrock23_work_len_f32` | n | Work length `n * n + 9 * n` |
| `fd_jacobian`, `fd_jacobian_f32` | f, t, y, f0, jy, jt, work | undef; jy and jt receive derivatives; work changes |
| `rosenbrock23_step`, `rosenbrock23_step_f32` | f, jac, t, h, y, out, work, pivots | undef; out receives state then error; work and pivots change |
| `rosenbrock23`, `rosenbrock23_f32` | f, jac, t0, t1, y, options, work, pivots | Stats hash; y, work and pivots change |
| `rosenbrock23_fd_work_len`, `rosenbrock23_fd_work_len_f32` | n | Work length for the finite-difference solver |
| `rosenbrock23_fd`, `rosenbrock23_fd_f32` | f, t0, t1, y, options, work, pivots | Stats hash; y, work and pivots change |

`tableau` is `bs23`, `dopri5`, `rkf45`, `cash_karp` or `rk4` (codes 0–4).
Their stage counts are 4, 7, 6, 6 and 4. RK4 supports fixed steps only because it
has no error estimate. Adaptive solvers accept either time direction.

`options` is `undef` for defaults or a hash reference with selected fields:
`rtol = 1e-3`, `atol = 1e-6`, `first_step = 0` (automatic),
`max_step = Inf`, `max_steps = 100000`. Tolerances must be finite and nonnegative
with positive sum. `event_options` is the same hash with `direction` added:
-1 falling, 0 either (default), 1 rising, in integration order.

RHS callbacks `f(t, y)` receive an array reference and return an array reference
of n derivatives. Jacobians `jac(t, y)` return n*n row-major state derivatives
followed by n time derivatives in one array reference. Event callbacks `g(t, y)`
return a scalar. Observers `observe(step)` return false to continue or true to stop.
Accepted-step hashes have `t0`, `t1`, `y0`, `y1`, `f0`, `f1` and `n`; `hermite`
uses the two times and four n-element arrays. Callback arrays are copied Perl
values; return the full requested output rather than changing the input state.
Callback exceptions are saved and rethrown after the C call returns.

Stats are hash references with `steps`, `accepted`, `rejected`, `evaluations` and
`jacobians`; `steps = accepted + rejected`. Events return `{ found, t, stats }`.
They locate the first detected sign change on cubic Hermite dense output;
an initial zero does not count. Dense times must be monotone (repeats allowed),
and y_out contains n values per requested time.

Ordinary solves need `work_len(stages, n)` work entries; event solves need n more.
`step` needs stages*n entries in k, with the first n supplied as f(t,y), plus
n entries each in y_new and err. `initial_step` needs 2*n work entries and
f0 = f(t0,y0). Richardson solves need `richardson_work_len(stages, n)`.
Rosenbrock routines need their corresponding work-length helper and n pivots;
the single step needs 2*n entries in out. `fd_jacobian` uses n*n entries in jy,
n in jt and 2*n in work. `lu_rcond1` uses 2*n work entries.
Dense matrices are row-major n*n arrays; LU overwrites them with packed factors.
Band arrays have `band_len(n, kl, ku)` entries, column-major with leading dimension
`2*kl + ku + 1`; A(i,j) occupies row `kl + ku + i - j` in column j.
Initialize fill-in rows to zero. Factor before calling a solve or determinant
routine; compute anorm before factorization for the condition estimate.

## Errors

Catch errors with `eval`, save `$@` immediately, and check its class with `->isa`
as the example does. `Math::RiceMath::Ode::Error` is the common base. C kinds 1–8
map to these subclasses under `Math::RiceMath::Ode::Error::`:
`InvalidInput`, `StepSizeTooSmall`, `TooManySteps`, `NonFiniteValue`,
`SingularMatrix`, `NullPointer`, `Panic` and `UnknownError`.
`LibraryNotFound` represents failure to find the shared library.

Error accessors include `status` (the encoded C code), `kind`, `kind_name`,
`position` (zero-based C argument position, or undef), `field`, `reason` and `set`.
The optional numeric accessors `expected`, `found`, `index`, `expected_value` and
`found_value` are undef when their detail flag is absent. Singular errors supply
the zero-based column in `index`; time-related errors supply t in `found_value`.
The `field` preserves the core input name, such as `rtol`, while `position`
identifies the C argument, such as options. Stringification produces a readable
message. Perl argument-count or unknown-tableau errors can instead be plain
Carp exceptions; callback exceptions retain their original value.

## Lint and tests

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

## Example

[perl/examples/example.pl](../perl/examples/example.pl) integrates decay, samples
dense output, locates its half-life, solves a linear system and catches an invalid
adaptive RK4 call. Numeric output has fixed formatting.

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
