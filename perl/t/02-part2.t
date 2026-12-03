package main;

use strict;
use warnings;

use Carp qw(croak);
use Math::RiceMath::Ode ();

# Load test-only dependencies at runtime so perl -c also works without them.
require Test2::V0;
Test2::V0->import;

# The library comes from RICEMATH_ODE_LIB or target/release (built by the gate).
if ( !eval { Math::RiceMath::Ode::FFI::library_path(); 1 } ) { skip_all('the C library is not built') }

sub decay { return [ -$_[1][0] ] }
sub zeros { return [ (0) x $_[0] ] }

sub near {
    my ( $got, $want, $tol, $label ) = @_;
    return ok( abs( $got - $want ) <= $tol, "$label: $got vs $want" );
}

# Given exact inputs, when a function runs, then the result matches a closed form (y' = -y, the
# cubic Hermite form, the work-length formulas); the bits of the Rust core are checked by the gate.
for my $sfx ( q{}, '_f32' ) {
    my $f32   = $sfx ne q{};
    my $o     = $f32 ? { rtol => 1e-5, atol => 1e-6 } : { rtol => 1e-9, atol => 1e-12 };
    my $loose = $f32 ? 5e-4 : 1e-6;
    my $call  = sub { my $name = shift; return Math::RiceMath::Ode->can("$name$sfx")->(@_) };
    my $line  = { t0 => 0, t1 => 1, y0 => [0], y1 => [1], f0 => [0], f1 => [0] };
    for my $e ( 2, 5 ) {
        near( $call->( 'error_norm', [ $e * 1e-3 ], [1], [1], 1e-6, 1e-3 ), $e * 1e-3 / 1.001e-3, 1e-5, 'error_norm' );
    }
    for my $y ( 1, 100 ) {
        my $h = $call->( 'initial_step', \&decay, 0, 10, [$y], [ -$y ], 5, undef, zeros(2) );
        ok( $h > 0 && $h < 10, "initial_step$sfx for y $y gives $h" );
    }
    for my $case ( [ 0.25, 0.15625 ], [ 0.5, 0.5 ] ) {
        my $out = [0];
        $call->( 'hermite', $line, $case->[0], $out );
        is( $out->[0], $case->[1], "hermite$sfx at $case->[0]" );
    }
    for my $case ( [ 'dopri5', 7, 1 ], [ 'bs23', 4, 2 ] ) {
        my ( $method, $stages, $y ) = @{$case};
        my ( $k, $y_new, $err ) = ( [ -$y, (0) x ( $stages - 1 ) ], [0], [0] );
        $call->( 'step', $method, \&decay, 0, 0.1, [$y], $k, $y_new, $err );
        near( $y_new->[0], $y * exp(-0.1), 1e-4, "step$sfx $method" );
        ok( abs $err->[0] < 1e-3, "step$sfx $method error estimate" );
    }
    is( $call->( 'work_len',            7, 3 ), 27, "work_len$sfx" );
    is( $call->( 'richardson_work_len', 7, 3 ), 33, "richardson_work_len$sfx" );
    for my $case ( [ 'dopri5', 7, 1 ], [ 'bs23', 4, 2 ] ) {
        my ( $method, $stages, $t1 ) = @{$case};
        my ( $y, $work ) = ( [1], zeros( $call->( 'work_len', $stages, 1 ) ) );
        my $stats = $call->( 'solve', $method, \&decay, 0, $t1, $y, $o, $work );
        near( $y->[0], exp( -$t1 ), $loose, "solve$sfx $method" );
        my $count = 0;
        $call->( 'solve_with', $method, \&decay, 0, $t1, [1], $o, $work, sub { $count++; return 0 } );
        is( $count, $stats->{accepted}, "solve_with$sfx $method observer calls" );
    }
    for my $times ( [ 0.5, 1 ], [0.25] ) {
        my $y_out = zeros( scalar @{$times} );
        $call->( 'solve_dense', 'dopri5', \&decay, 0, [1], $times, $y_out, $o, zeros(9) );
        near( $y_out->[$_], exp( -$times->[$_] ), $loose, "solve_dense$sfx at $times->[$_]" ) for 0 .. $#{$times};
    }
    for my $t1 ( 1, 2 ) {
        my $integral = [0];
        $call->( 'solve_integral', 'dopri5', \&decay, 0, $t1, [1], $integral, $o, zeros(9) );
        near( $integral->[0], 1 - exp( -$t1 ), 100 * $loose, "solve_integral$sfx t1 $t1" );
    }
    for my $level ( 0.5, 0.25 ) {
        my $g   = sub { return $_[1][0] - $level };
        my $got = $call->( 'solve_event', 'dopri5', \&decay, $g, 0, 2, [1], $o, zeros(10) );
        is( $got->{found}, 1, "solve_event$sfx finds level $level" );
        near( $got->{t}, -log $level, 100 * $loose, "solve_event$sfx time" );
        my $dir = sub { $call->( 'solve_event_dir', 'dopri5', \&decay, $g, 0, 2, [1], { %{$o}, direction => shift }, zeros(10) ) };
        is( [ $dir->(-1)->{found}, $dir->(1)->{found} ], [ 1, 0 ], "solve_event_dir$sfx directions" );
    }
    for my $case ( [ 10, 1 ], [ 20, 2 ] ) {
        my ( $steps, $t1 ) = @{$case};
        my ( $y, $r, $err ) = ( [1], [1], [0] );
        $call->( 'solve_fixed',            'rk4', \&decay, 0, $t1, $steps, $y,    zeros(6) );
        $call->( 'solve_fixed_richardson', 'rk4', \&decay, 0, $t1, $steps, $r, $err, zeros(8) );
        near( $y->[0], exp( -$t1 ), 1e-4, "solve_fixed$sfx t1 $t1" );
        near( $r->[0], exp( -$t1 ), 1e-4, "solve_fixed_richardson$sfx t1 $t1" );
        ok( abs $err->[0] < 1e-2, "solve_fixed_richardson$sfx error estimate" );
    }
}

# Given invalid input, when a function runs, then it throws the class of the C kind with its detail.
my $base = 'Math::RiceMath::Ode::Error';
my %bad  = (
    solve        => [ 'dopri5', \&decay, 0, 1, [1], { rtol => -1 }, zeros(9) ],
    initial_step => [ \&decay, 0, 1, [1], [-1], 5, { atol => -1 }, zeros(2) ],
    hermite      => [ { t0 => 0, t1 => 1, y0 => [0], y1 => [1], f0 => [0], f1 => [0] }, 0.5, [] ],
    step         => [ 'rk4', \&decay, 0, 0.1, [1], [0], [0], [0] ],
    solve_dense  => [ 'dopri5', \&decay, 0, [1], [0.5], [], undef, zeros(9) ],
    solve_event  => [ 'dopri5', \&decay, \&decay, 0, 1, [1], { rtol => -1 }, zeros(10) ],
    solve_fixed  => [ 'rk4', \&decay, 0, 1, 10, [1], [] ],
);
my %thrown = map { my $n = $_; $n => dies( sub { Math::RiceMath::Ode->can($n)->( @{ $bad{$n} } ) } ) } keys %bad;
isa_ok( $thrown{$_}, ["${base}::InvalidInput"], "$_ error" ) for sort keys %bad;
my $bad = $thrown{solve};
is( [ $bad->status, $bad->kind_name, $bad->position, $bad->field, $bad->reason ],
    [ 2049, 'invalid_input', 7, 'rtol', 'must be finite and at least 0' ], 'detail of invalid options' );
is( "$bad", 'invalid_input: rtol: must be finite and at least 0', 'message' );
my $rk4 = dies( sub { Math::RiceMath::Ode::solve( 'rk4', \&decay, 0, 1, [1], undef, zeros(6) ) } );
is( [ $rk4->status, $rk4->field, $rk4->reason ], [ 257, 'tableau', 'has no error estimate' ], 'rk4' );

# Given a number field that the set mask marks, when thrown, then only that field is present.
my $marked = dies( sub { $base->throw( status => 4, set => 16, found_value => 2.5, expected => 7 ) } );
isa_ok( $marked, ["${base}::NonFiniteValue"] );
is( [ $marked->found_value, $marked->expected ], [ 2.5, undef ], 'set mask' );
is( dies( sub { Math::RiceMath::Ode::Error::LibraryNotFound->throw( message => 'nowhere' ) } ) . q{}, 'nowhere', 'LibraryNotFound' );

# Given a callback that dies, when the solver runs, then the exception comes back unchanged.
my $obj = bless {}, 'Local::Failure';
is( dies( sub { Math::RiceMath::Ode::solve( 'dopri5', sub { die "boom\n" }, 0, 1, [1], undef, zeros(9) ) } ), "boom\n", 'rhs exception' );
is( dies( sub { Math::RiceMath::Ode::solve_event( 'dopri5', \&decay, sub { die $obj }, 0, 1, [1], undef, zeros(10) ) } ), exact_ref($obj), 'event exception' );
is( dies( sub { Math::RiceMath::Ode::solve_with( 'dopri5', \&decay, 0, 1, [1], undef, zeros(9), sub { die "watch\n" } ) } ), "watch\n", 'observer exception' );

# Given the export list, when read, then every function has POD.
open my $fh, '<', $INC{'Math/RiceMath/Ode.pm'} or croak "Cannot read Ode.pm: $!";
my $pod = do { local $/ = undef; <$fh> };
close $fh or croak "Cannot close Ode.pm: $!";
like( $pod, qr/C<\Q$_\E[(>]/msx, "$_ has POD" ) for @Math::RiceMath::Ode::EXPORT_OK;
like( $pod, qr/^=head1 ERRORS/msx, 'ERRORS section' );

done_testing();

1;
