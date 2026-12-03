package Math::RiceMath::Ode;

use strict;
use warnings;

use Exporter qw(import);
use Math::RiceMath::Ode::Error;
use Math::RiceMath::Ode::FFI;

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# One line per C function: name, C name, Perl arguments, C arguments in C order.
# A C argument "a:b" is derived from Perl argument b; "=kind" names the result.
my $RUN = 'method:tableau f ctx t0 t1 y n:y options work work_len:work';
my @TABLE = (
    [ qw(error_norm rm_ode_error_norm), 'err y0 y1 atol rtol', 'err y0 y1 n:err atol rtol =real' ],
    [ qw(initial_step rm_ode_initial_step), 'f t0 t1 y0 f0 q options work',
        'f ctx t0 t1 y:y0 f0 n:y0 q options work work_len:work =real' ],
    [ qw(hermite rm_ode_hermite), 'step t out', 'step t out out_len:out' ],
    [ qw(step rm_ode_step), 'tableau f t h y k y_new err', 'method:tableau f ctx t h y n:y k k_len:k y_new err' ],
    [ qw(work_len rm_ode_work_len), 'stages n', 'stages n =size' ],
    [ qw(solve rm_ode_solve), 'tableau f t0 t1 y options work', "$RUN =stats" ],
    [ qw(solve_with rm_ode_solve_with), 'tableau f t0 t1 y options work observe',
        'method:tableau f observe ctx t0 t1 y n:y options work work_len:work =stats' ],
    [ qw(solve_dense rm_ode_solve_dense), 'tableau f t0 y t_out y_out options work',
        'method:tableau f ctx t0 y n:y t_out t_out_len:t_out y_out y_out_len:y_out options work work_len:work =stats' ],
    [ qw(solve_integral rm_ode_solve_integral), 'tableau f t0 t1 y integral options work',
        'method:tableau f ctx t0 t1 y n:y integral integral_len:integral options work work_len:work =stats' ],
    [ qw(solve_event rm_ode_solve_event), 'tableau f g t0 t1 y options work',
        'method:tableau f g ctx t0 t1 y n:y options work work_len:work =event' ],
    [ qw(solve_event_dir rm_ode_solve_event_dir), 'tableau f g t0 t1 y event_options work',
        'method:tableau f g ctx t0 t1 y n:y options:event_options direction:event_options work work_len:work =event' ],
    [ qw(solve_fixed rm_ode_solve_fixed), 'tableau f t0 t1 steps y work',
        'method:tableau f ctx t0 t1 steps y n:y work work_len:work =stats' ],
    [ qw(richardson_work_len rm_ode_richardson_work_len), 'stages n', 'stages n =size' ],
    [ qw(solve_fixed_richardson rm_ode_solve_fixed_richardson), 'tableau f t0 t1 steps y err work',
        'method:tableau f ctx t0 t1 steps y n:y err err_len:err work work_len:work =stats' ],
);

for my $line (@TABLE) {
    my ( $name, $cname, $perl, $c ) = @{$line};
    my $spec = { name => $name, cname => $cname, perl => [ split q{ }, $perl ], c => [ split q{ }, $c ] };
    $spec->{shared} = $name =~ /work_len\z/msx;
    for my $f32 ( 0, 1 ) {
        my $public = $name . ( $f32 ? '_f32' : q{} );
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- subs are made from the table
        no strict 'refs';
        *{ __PACKAGE__ . q{::} . $public } = sub { return Math::RiceMath::Ode::FFI::invoke( $spec, $f32, @_ ) };
        push @EXPORT_OK, $public;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Ode - Perl bindings for RiceMath ordinary differential equation solvers

=head1 SYNOPSIS

    use Math::RiceMath::Ode qw(solve work_len);
    my $y     = [1];
    my $work  = [ (0) x work_len( 7, 1 ) ];
    my $stats = solve( 'dopri5', sub { [ -$_[1][0] ] }, 0, 1, $y, undef, $work );

=head1 DESCRIPTION

The functions call the RiceMath ODE C library through FFI::Platypus. Each function has an
C<_f32> twin (C float). Arrays are array references; the arrays that C writes (C<y>, C<k>,
C<y_new>, C<err> of C<step> and the Richardson solve, C<work>, C<y_out>, C<integral>, C<out>)
change in place. A tableau is a name (C<bs23>, C<dopri5>, C<rkf45>, C<cash_karp>, C<rk4>) or
0 to 4. Options are a hash reference (C<rtol>, C<atol>, C<first_step>, C<max_step>,
C<max_steps>) or undef; C<event_options> adds C<direction>. A right-hand side is
C<sub { my ( $t, $y ) = @_; return \@dy }>, an event function returns a number, an observer
gets a hash reference (C<t0 t1 y0 y1 f0 f1 n>) and returns true to stop. A callback that dies
does not unwind through the library: its exception is thrown again after the C call. A
result struct is a hash reference.

=head1 FUNCTIONS

=over

=item C<error_norm( $err, $y0, $y1, $atol, $rtol )>, C<error_norm_f32>: the scaled RMS error.

=item C<initial_step( $f, $t0, $t1, $y0, $f0, $q, $options, $work )>, C<initial_step_f32>: a first step.

=item C<hermite( $step, $t, $out )>, C<hermite_f32>: the cubic Hermite value of an accepted step.

=item C<step( $tableau, $f, $t, $h, $y, $k, $y_new, $err )>, C<step_f32>: one step.

=item C<work_len( $stages, $n )>, C<work_len_f32>: the work length.

=item C<solve( $tableau, $f, $t0, $t1, $y, $options, $work )>, C<solve_f32>: adaptive solve, stats hash.

=item C<solve_with( ..., $work, $observe )>, C<solve_with_f32>: solve with an observer.

=item C<solve_dense( $tableau, $f, $t0, $y, $t_out, $y_out, $options, $work )>, C<solve_dense_f32>: states at C<$t_out>.

=item C<solve_integral( $tableau, $f, $t0, $t1, $y, $integral, $options, $work )>, C<solve_integral_f32>: solve with an integral.

=item C<solve_event( $tableau, $f, $g, $t0, $t1, $y, $options, $work )>, C<solve_event_f32>: first sign change of C<$g>, C<{ t, found, stats }>.

=item C<solve_event_dir( ..., $event_options, $work )>, C<solve_event_dir_f32>: the same with a direction.

=item C<solve_fixed( $tableau, $f, $t0, $t1, $steps, $y, $work )>, C<solve_fixed_f32>: fixed step solve.

=item C<richardson_work_len( $stages, $n )>, C<richardson_work_len_f32>: the work length of the Richardson solve.

=item C<solve_fixed_richardson( $tableau, $f, $t0, $t1, $steps, $y, $err, $work )>, C<solve_fixed_richardson_f32>: fixed step solve with an error estimate.

=back

=head1 ERRORS

A non-zero C status throws a subclass of L<Math::RiceMath::Ode::Error> with the fields of the
C error detail. A missing library throws C<Math::RiceMath::Ode::Error::LibraryNotFound>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
