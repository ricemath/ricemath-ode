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
sub near  { return ok( abs( $_[0] - $_[1] ) <= $_[2], "$_[3]: $_[0] vs $_[1]" ) }
sub call  { my $name = shift; return Math::RiceMath::Ode->can($name)->(@_) }

# Given exact inputs, when a function runs, then the result matches a closed form (y' = -y, the
# cubic Hermite form, the work-length formulas); the gate replays check the Rust core bits.
for my $sfx ( q{}, '_f32' ) {
    my $o   = $sfx ? { rtol => 1e-5, atol => 1e-6 } : { rtol => 1e-9, atol => 1e-12 };
    my $tol = $sfx ? 5e-4 : 1e-6;
    my $c   = sub { my $name = shift; return call( "$name$sfx", @_ ) };
    my $arc = { t0 => 0, t1 => 1, y0 => [0], y1 => [1], f0 => [0], f1 => [0] };
    near( $c->( 'error_norm', [0.002], [1], [1], 1e-6, 1e-3 ), 2 / 1.001, 1e-5, 'error_norm' );
    near( $c->( 'error_norm', [0.005], [1], [1], 1e-6, 1e-3 ), 5 / 1.001, 1e-5, 'error_norm' );
    for my $y ( 1, 100 ) {
        my $h = $c->( 'initial_step', \&decay, 0, 10, [$y], [ -$y ], 5, undef, zeros(2) );
        ok( $h > 0 && $h < 10, "initial_step$sfx for y $y gives $h" );
    }
    for my $case ( [ 0.25, 0.15625 ], [ 0.5, 0.5 ] ) {
        $c->( 'hermite', $arc, $case->[0], my $out = [0] );
        is( $out->[0], $case->[1], "hermite$sfx at $case->[0]" );
    }
    for my $case ( [ 'dopri5', 7, 1 ], [ 'bs23', 4, 2 ] ) {
        my ( $method, $stages, $y ) = @{$case};
        my ( $k, $y_new, $err ) = ( [ -$y, (0) x ( $stages - 1 ) ], [0], [0] );
        $c->( 'step', $method, \&decay, 0, 0.1, [$y], $k, $y_new, $err );
        near( $y_new->[0], $y * exp(-0.1), 1e-4, "step$sfx $method" );
        ok( abs $err->[0] < 1e-3, "step$sfx $method error estimate" );
    }
    is( [ $c->( 'work_len', 7, 3 ), $c->( 'richardson_work_len', 7, 3 ) ], [ 27, 33 ], "work lengths$sfx" );
    for my $case ( [ 'dopri5', 7, 1 ], [ 'bs23', 4, 2 ] ) {
        my ( $method, $stages, $t1 ) = @{$case};
        my ( $y, $work, $count ) = ( [1], zeros( $c->( 'work_len', $stages, 1 ) ), 0 );
        my $stats = $c->( 'solve', $method, \&decay, 0, $t1, $y, $o, $work );
        near( $y->[0], exp( -$t1 ), $tol, "solve$sfx $method" );
        $c->( 'solve_with', $method, \&decay, 0, $t1, [1], $o, $work, sub { $count++; return 0 } );
        is( $count, $stats->{accepted}, "solve_with$sfx $method observer calls" );
    }
    for my $times ( [ 0.5, 1 ], [0.25] ) {
        my $y_out = zeros( scalar @{$times} );
        $c->( 'solve_dense', 'dopri5', \&decay, 0, [1], $times, $y_out, $o, zeros(9) );
        near( $y_out->[$_], exp( -$times->[$_] ), $tol, "solve_dense$sfx" ) for 0 .. $#{$times};
    }
    for my $t1 ( 1, 2 ) {
        $c->( 'solve_integral', 'dopri5', \&decay, 0, $t1, [1], my $area = [0], $o, zeros(9) );
        near( $area->[0], 1 - exp( -$t1 ), 100 * $tol, "solve_integral$sfx t1 $t1" );
    }
    for my $level ( 0.5, 0.25 ) {
        my $g    = sub { return $_[1][0] - $level };
        my $got  = $c->( 'solve_event', 'dopri5', \&decay, $g, 0, 2, [1], $o, zeros(10) );
        my @dir  = map { +{ %{$o}, direction => $_ } } -1, 1;
        my @find = map { $c->( 'solve_event_dir', 'dopri5', \&decay, $g, 0, 2, [1], $_, zeros(10) )->{found} } @dir;
        near( $got->{t}, -log $level, 100 * $tol, "solve_event$sfx level $level" );
        is( [ $got->{found}, @find ], [ 1, 1, 0 ], "event directions$sfx level $level" );
    }
    for my $case ( [ 10, 1 ], [ 20, 2 ] ) {
        my ( $steps, $t1 ) = @{$case};
        my ( $y, $r, $err ) = ( [1], [1], [0] );
        $c->( 'solve_fixed',            'rk4', \&decay, 0, $t1, $steps, $y, zeros(6) );
        $c->( 'solve_fixed_richardson', 'rk4', \&decay, 0, $t1, $steps, $r, $err, zeros(8) );
        near( $y->[0], exp( -$t1 ), 1e-4, "solve_fixed$sfx t1 $t1" );
        near( $r->[0], exp( -$t1 ), 1e-4, "solve_fixed_richardson$sfx t1 $t1" );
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
for my $name ( sort keys %bad ) {
    isa_ok( dies( sub { call( $name, @{ $bad{$name} } ) } ), ["${base}::InvalidInput"], "$name error" );
}
my $bad = dies( sub { call( 'solve', @{ $bad{solve} } ) } );
is( [ $bad->status, $bad->kind_name, $bad->position, $bad->field, $bad->reason, "$bad" ],
    [ 2049, 'invalid_input', 7, 'rtol', 'must be finite and at least 0',
        'invalid_input: rtol: must be finite and at least 0' ], 'detail of invalid options' );
my $rk4 = dies( sub { call( 'solve', 'rk4', \&decay, 0, 1, [1], undef, zeros(6) ) } );
is( [ $rk4->status, $rk4->field, $rk4->reason ], [ 257, 'tableau', 'has no error estimate' ], 'rk4' );

# Given a set mask, when thrown, then only the marked number field is present.
my $marked = dies( sub { $base->throw( status => 4, set => 16, found_value => 2.5, expected => 7 ) } );
isa_ok( $marked, ["${base}::NonFiniteValue"] );
is( [ $marked->found_value, $marked->expected ], [ 2.5, undef ], 'set mask' );

# Given a callback that dies, when the solver runs, then the exception comes back unchanged.
my $obj = bless {}, 'Local::Failure';
my @die = ( [ 'solve', 'dopri5', sub { die "boom\n" }, 0, 1, [1], undef, zeros(9) ] );
push @die, [ 'solve_event', 'dopri5', \&decay, sub { die $obj }, 0, 1, [1], undef, zeros(10) ];
push @die, [ 'solve_with', 'dopri5', \&decay, 0, 1, [1], undef, zeros(9), sub { die "watch\n" } ];
is( [ map { dies( sub { call( @{$_} ) } ) } @die ], [ "boom\n", exact_ref($obj), "watch\n" ], 'callback exceptions' );

# Given the export list, when read, then every function has POD.
open my $fh, '<', $INC{'Math/RiceMath/Ode.pm'} or croak "Cannot read Ode.pm: $!";
my $pod = do { local $/ = undef; <$fh> };
close $fh or croak "Cannot close Ode.pm: $!";
like( $pod, qr/C<\Q@{[ s{_f32\z}{}msxr ]}\E\(/msx, "$_ has POD" ) for @Math::RiceMath::Ode::EXPORT_OK;

done_testing();

1;
