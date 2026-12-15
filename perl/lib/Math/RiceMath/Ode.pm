package Math::RiceMath::Ode;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Ode::FFI;
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = ();

# A C argument "a:b" is derived from Perl argument b; "=kind" names the result.
my ( $M, $W, $S, $E ) = ( 'method:tableau f', 'work work_len:work', '=stats', 'ctx t0 t1 y n:y' );
my $P      = 'pivots pivots_len:pivots';
my $A      = 'a a_len:a n';
my $B      = 'ab ab_len:ab n kl ku';
my @LINALG = (
    "lu_factor|a n pivots|$A $P",
    "lu_solve|a n pivots b|$A $P b b_len:b",
    "band_len|n kl ku|n kl ku =size",
    "band_lu_factor|ab n kl ku pivots|$B $P",
    "band_lu_solve|ab n kl ku pivots b|$B $P b b_len:b",
    "lu_det|a n pivots|$A $P =real",
    "lu_solve_transpose|a n pivots b|$A $P b b_len:b",
    "band_lu_det|ab n kl ku pivots|$B $P =real",
    "matrix_norm1|a n|$A =real",
    "lu_rcond1|a n pivots anorm work|$A $P anorm work work_len:work =real",
    "rosenbrock23_work_len|n|n =size",
    "fd_jacobian|f t y f0 jy jt work|f ctx t y n:y f0 f0_len:f0 jy jy_len:jy jt jt_len:jt work work_len:work",
    "rosenbrock23_step|f jac t h y out work pivots|f jac ctx t h y n:y out out_len:out $W $P",
    "rosenbrock23|f jac t0 t1 y options work pivots|f jac $E options $W $P $S",
    "rosenbrock23_fd_work_len|n|n =size",
    "rosenbrock23_fd|f t0 t1 y options work pivots|f $E options $W $P $S",
);
my @TABLE = (
    "error_norm|err y0 y1 atol rtol|err y0 y1 n:err atol rtol =real",
    "initial_step|f t0 t1 y0 f0 q options work|f ctx t0 t1 y:y0 f0 n:y0 q options $W =real",
    "hermite|step t out|step t out out_len:out",
    "step|tableau f t h y k y_new err|$M ctx t h y n:y k k_len:k y_new err",
    "work_len|stages n|stages n =size",
    "solve|tableau f t0 t1 y options work|$M $E options $W $S",
    "solve_with|tableau f t0 t1 y options work observe|$M observe $E options $W $S",
    "solve_dense|tableau f t0 y t_out y_out options work|$M ctx t0 y n:y t_out t_out_len:t_out y_out y_out_len:y_out options $W $S",
    "solve_integral|tableau f t0 t1 y integral options work|$M $E integral integral_len:integral options $W $S",
    "solve_event|tableau f g t0 t1 y options work|$M g $E options $W =event",
    "solve_event_dir|tableau f g t0 t1 y event_options work|$M g $E options:event_options direction:event_options $W =event",
    "solve_fixed|tableau f t0 t1 steps y work|$M ctx t0 t1 steps y n:y $W $S",
    "richardson_work_len|stages n|stages n =size",
    "solve_fixed_richardson|tableau f t0 t1 steps y err work|$M ctx t0 t1 steps y n:y err err_len:err $W $S",
    @LINALG,
);
for my $line (@TABLE) {
    my ( $name, $perl, $c ) = split /\|/msx, $line;
    my @perl = split q{ }, $perl;
    my @c    = split q{ }, $c;
    for my $f32 ( 0, 1 ) {
        my $public = $name . ( $f32 ? '_f32' : q{} );
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- subs are made from the table
        no strict 'refs';
        *{ __PACKAGE__ . q{::} . $public }
            = sub { Math::RiceMath::Ode::FFI::invoke( $name, $f32, \@perl, \@c, @_ ) };
        push @EXPORT_OK, $public;
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::Ode - Perl bindings for RiceMath ordinary differential equation solvers

=head1 DESCRIPTION

Each function has a C<_f32> twin. Array references hold inputs and writable outputs; result structs are hash references. Tableaux are C<bs23>, C<dopri5>, C<rkf45>, C<cash_karp>, C<rk4> or 0 to 4. Options are hash references or undef.
Callbacks receive time and state and return derivatives; their exceptions are rethrown after the C call.

=head1 FUNCTIONS

C<error_norm(err, y0, y1, atol, rtol)>, C<initial_step(f, t0, t1, y0, f0, q, options, work)>. C<hermite(step, t, out)>, C<step(tableau, f, t, h, y, k, y_new, err)>, C<work_len(stages, n)>.
C<solve(tableau, f, t0, t1, y, options, work)>, C<solve_with(..., work, observe)>. C<solve_dense(tableau, f, t0, y, t_out, y_out, options, work)>, C<solve_integral(..., y, integral, options, work)>.
C<solve_event(tableau, f, g, ...)>, C<solve_event_dir(..., y, event_options, work)>. C<solve_fixed(..., steps, y, work)>, C<richardson_work_len(stages, n)> and C<solve_fixed_richardson(..., steps, y, err, work)>.

C<lu_factor(a, n, pivots)>, C<lu_solve(a, n, pivots, b)>, C<band_len(n, kl, ku)>, C<band_lu_factor(ab, n, kl, ku, pivots)>, C<band_lu_solve(ab, n, kl, ku, pivots, b)>, C<lu_det(a, n, pivots)>, C<lu_solve_transpose(a, n, pivots, b)>, C<band_lu_det(ab, n, kl, ku, pivots)>, C<matrix_norm1(a, n)> and C<lu_rcond1(a, n, pivots, anorm, work)>.
C<rosenbrock23_work_len(n)>, C<fd_jacobian(f, t, y, f0, jy, jt, work)>, C<rosenbrock23_step(f, jac, t, h, y, out, work, pivots)>, C<rosenbrock23(f, jac, t0, t1, y, options, work, pivots)>, C<rosenbrock23_fd_work_len(n)> and C<rosenbrock23_fd(f, t0, t1, y, options, work, pivots)>.
A C<jac> callback receives time and state and returns an array reference of the C<n * n> row-major partial derivatives followed by the C<n> time derivatives. Pivots are array references of integers.

=head1 ERRORS

C errors throw L<Math::RiceMath::Ode::Error> subclasses with C detail fields; a missing library throws C<Math::RiceMath::Ode::Error::LibraryNotFound>.

=cut
