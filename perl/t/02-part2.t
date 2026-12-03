package main;

use strict;
use warnings;

use Carp qw(croak);
use Math::RiceMath::Ode ();

# Load test-only dependencies at runtime so perl -c also works without them.
require Test2::V0;
Test2::V0->import;

# The library comes from RICEMATH_ODE_LIB or target/release (built by the gate).
my $found = eval { Math::RiceMath::Ode::FFI::library_path(); 1 };
if ( !$found ) { skip_all('the C library is not built') }

sub fn {
    my ($name) = @_;
    return Math::RiceMath::Ode->can($name) // croak "no function $name";
}

sub near {
    my ( $got, $want, $tol, $label ) = @_;
    return ok( abs( $got - $want ) <= $tol, "$label: $got vs $want" );
}

sub decay {
    my ( undef, $y ) = @_;
    return [ -$y->[0] ];
}

# Given an exact input, when a function runs, then the result matches a closed form.
# The expected values come from closed forms of y' = -y, the cubic Hermite form and the
# work-length formulas, not from typed constants of the Rust core (no Rust run was possible
# when this file was written; the bits of the Rust core are checked by the gate replays).
for my $sfx ( q{}, '_f32' ) {
    my $f32   = $sfx ne q{};
    my $tol   = $f32 ? 1e-4 : 1e-8;
    my $opts  = $f32 ? { rtol => 1e-5, atol => 1e-6 } : { rtol => 1e-9, atol => 1e-12 };
    my $loose = $f32 ? 5e-4 : 1e-6;

    # control: error_norm
    for my $case ( [ [ 1e-3, 2e-3 ], [ 1, 1 ], [ 1, 1 ] ], [ [0], [2], [3] ] ) {
        my ( $err, $y0, $y1 ) = @{$case};
        my $sum = 0;
        for my $i ( 0 .. $#{$err} ) {
            my $big = abs $y0->[$i] > abs $y1->[$i] ? abs $y0->[$i] : abs $y1->[$i];
            $sum += ( $err->[$i] / ( 1e-6 + 1e-3 * $big ) )**2;
        }
        my $want = sqrt( $sum / @{$err} );
        near( fn("error_norm$sfx")->( $err, $y0, $y1, 1e-6, 1e-3 ), $want, 1e-5 * $want + 1e-30,
            "error_norm$sfx" );
    }

    # control: initial_step
    for my $y ( 1, 100 ) {
        my $h = fn("initial_step$sfx")->( \&decay, 0, 10, [$y], [ -$y ], 5, undef, [ 0, 0 ] );
        ok( $h > 0 && $h < 10, "initial_step$sfx for y $y gives $h" );
    }

    # hermite
    my $line = { t0 => 0, t1 => 1, y0 => [0], y1 => [1], f0 => [0], f1 => [0] };
    my $lin  = { t0 => 0, t1 => 1, y0 => [1], y1 => [2], f0 => [1], f1 => [1] };
    for my $case ( [ $line, 0.25, 0.15625 ], [ $line, 0.5, 0.5 ], [ $lin, 0.5, 1.5 ] ) {
        my $out = [0];
        fn("hermite$sfx")->( $case->[0], $case->[1], $out );
        is( $out->[0], $case->[2], "hermite$sfx at $case->[1]" );
    }

    # step
    for my $case ( [ 'dopri5', 7, 1, $tol ], [ 'bs23', 4, 2, 1e-5 + $tol ] ) {
        my ( $method, $stages, $y, $bound ) = @{$case};
        my ( $k, $y_new, $err ) = ( [ -$y, (0) x ( $stages - 1 ) ], [0], [0] );
        fn("step$sfx")->( $method, \&decay, 0, 0.1, [$y], $k, $y_new, $err );
        near( $y_new->[0], $y * exp(-0.1), $bound, "step$sfx $method" );
        ok( abs $err->[0] < 1e-3, "step$sfx $method error estimate" );
    }

    # work lengths
    is( fn("work_len$sfx")->( 7, 3 ),            27, "work_len$sfx" );
    is( fn("richardson_work_len$sfx")->( 7, 3 ), 33, "richardson_work_len$sfx" );

    # solve and solve_with
    for my $case ( [ 'dopri5', 7, 1 ], [ 'bs23', 4, 2 ] ) {
        my ( $method, $stages, $t1 ) = @{$case};
        my ( $y, $work ) = ( [1], [ (0) x fn("work_len$sfx")->( $stages, 1 ) ] );
        my $stats = fn("solve$sfx")->( $method, \&decay, 0, $t1, $y, $opts, $work );
        ok( $stats->{accepted} > 0, "solve$sfx $method accepted steps" );
        near( $y->[0], exp( -$t1 ), $loose, "solve$sfx $method" );
        my ( $count, $stop ) = ( 0, $t1 == 1 ? 0 : 1 );
        $y = [1];
        my $seen = sub { $count++; return $stop };
        $stats = fn("solve_with$sfx")->( $method, \&decay, 0, $t1, $y, $opts, $work, $seen );
        is( $count, $stop ? 1 : $stats->{accepted}, "solve_with$sfx $method observer calls" );
    }

    # dense and integral
    for my $times ( [ 0.5, 1 ], [0.25] ) {
        my ( $y, $y_out ) = ( [1], [ (0) x @{$times} ] );
        my $work = [ (0) x fn("work_len$sfx")->( 7, 1 ) ];
        fn("solve_dense$sfx")->( 'dopri5', \&decay, 0, $y, $times, $y_out, $opts, $work );
        near( $y_out->[$_], exp( -$times->[$_] ), $loose, "solve_dense$sfx at $times->[$_]" )
            for 0 .. $#{$times};
    }
    my ( $y, $integral ) = ( [1], [0] );
    fn("solve_integral$sfx")->( 'dopri5', \&decay, 0, 1, $y, $integral, $opts, [ (0) x 9 ] );
    ok( $integral->[0] > 0 && $integral->[0] < 10, "solve_integral$sfx wrote an integral" );

    # event
    for my $level ( 0.5, 0.25 ) {
        my $g    = sub { my ( undef, $v ) = @_; return $v->[0] - $level };
        my $want = -log $level;
        my $got  = fn("solve_event$sfx")->( 'dopri5', \&decay, $g, 0, 2, [1], $opts, [ (0) x 10 ] );
        is( $got->{found}, 1, "solve_event$sfx finds level $level" );
        near( $got->{t}, $want, 100 * $loose, "solve_event$sfx time" );
        my $dir = sub { fn("solve_event_dir$sfx")->( 'dopri5', \&decay, $g, 0, 2, [1], { %{$opts}, direction => shift }, [ (0) x 10 ] ) };
        is( $dir->(-1)->{found}, 1, "solve_event_dir$sfx falling finds level $level" );
        is( $dir->(1)->{found},  0, "solve_event_dir$sfx rising finds nothing" );
    }

    # fixed
    for my $case ( [ 10, 1 ], [ 20, 2 ] ) {
        my ( $steps, $t1 ) = @{$case};
        my $y = [1];
        fn("solve_fixed$sfx")->( 'rk4', \&decay, 0, $t1, $steps, $y, [ (0) x 6 ] );
        near( $y->[0], exp( -$t1 ), 1e-4, "solve_fixed$sfx t1 $t1" );
        my ( $r, $err ) = ( [1], [0] );
        fn("solve_fixed_richardson$sfx")->( 'rk4', \&decay, 0, $t1, $steps, $r, $err, [ (0) x 8 ] );
        near( $r->[0], exp( -$t1 ), 1e-4, "solve_fixed_richardson$sfx t1 $t1" );
        ok( abs $err->[0] < 1e-2, "solve_fixed_richardson$sfx error estimate" );
    }
}

# Given invalid input, when a function runs, then it throws the class of the C kind with its detail.
my $base = 'Math::RiceMath::Ode::Error';
my $bad  = dies( sub { fn('solve')->( 'dopri5', \&decay, 0, 1, [1], { rtol => -1 }, [ (0) x 9 ] ) } );
isa_ok( $bad, ["${base}::InvalidInput"] );
is( $bad->status,    2049,                              'status of invalid options' );
is( $bad->kind_name, 'invalid_input',                   'kind name' );
is( $bad->position,  7,                                 'argument position' );
is( $bad->field,     'rtol',                            'field' );
is( $bad->reason,    'must be finite and at least 0',   'reason' );
is( "$bad",          'invalid_input: rtol: must be finite and at least 0', 'message' );
my $rk4 = dies( sub { fn('solve')->( 'rk4', \&decay, 0, 1, [1], undef, [ (0) x 6 ] ) } );
is( [ $rk4->status, $rk4->field, $rk4->reason ], [ 257, 'tableau', 'has no error estimate' ], 'rk4' );
my $init = dies( sub { fn('initial_step')->( \&decay, 0, 1, [1], [-1], 5, { atol => -1 }, [ 0, 0 ] ) } );
isa_ok( $init, ["${base}::InvalidInput"], 'control error' );
my $herm = dies( sub { fn('hermite')->( { t0 => 0, t1 => 1, y0 => [0], y1 => [1], f0 => [0], f1 => [0] }, 0.5, [] ) } );
isa_ok( $herm, ["${base}::InvalidInput"], 'hermite error' );
my $step = dies( sub { fn('step')->( 'rk4', \&decay, 0, 0.1, [1], [0], [0], [0] ) } );
isa_ok( $step, ["${base}::InvalidInput"], 'step error' );
my $dense = dies( sub { fn('solve_dense')->( 'dopri5', \&decay, 0, [1], [0.5], [], undef, [ (0) x 9 ] ) } );
isa_ok( $dense, ["${base}::InvalidInput"], 'dense error' );
my $event = dies( sub { fn('solve_event')->( 'dopri5', \&decay, \&decay, 0, 1, [1], { rtol => -1 }, [ (0) x 10 ] ) } );
isa_ok( $event, ["${base}::InvalidInput"], 'event error' );
my $fixed = dies( sub { fn('solve_fixed')->( 'rk4', \&decay, 0, 1, 10, [1], [] ) } );
isa_ok( $fixed, ["${base}::InvalidInput"], 'fixed error' );

# Given a number field that the set mask marks, when thrown, then only that field is present.
my $marked = dies( sub { $base->throw( status => 4, set => 16, found_value => 2.5, expected => 7 ) } );
isa_ok( $marked, ["${base}::NonFiniteValue"] );
is( [ $marked->found_value, $marked->expected ], [ 2.5, undef ], 'set mask' );
my $lost = dies( sub { Math::RiceMath::Ode::Error::LibraryNotFound->throw( message => 'nowhere' ) } );
is( "$lost", 'nowhere', 'LibraryNotFound message' );

# Given a callback that dies, when the solver runs, then the exception comes back unchanged.
my $boom = dies( sub { fn('solve')->( 'dopri5', sub { die "boom\n" }, 0, 1, [1], undef, [ (0) x 9 ] ) } );
is( $boom, "boom\n", 'right-hand side exception' );
my $obj = bless {}, 'Local::Failure';
my $thrown = dies( sub { fn('solve_event')->( 'dopri5', \&decay, sub { die $obj }, 0, 1, [1], undef, [ (0) x 10 ] ) } );
is( $thrown, exact_ref($obj), 'event exception is the same object' );
my $watch = dies( sub { fn('solve_with')->( 'dopri5', \&decay, 0, 1, [1], undef, [ (0) x 9 ], sub { die "watch\n" } ) } );
is( $watch, "watch\n", 'observer exception' );

# Given the export list, when read, then every function has POD.
open my $fh, '<', $INC{'Math/RiceMath/Ode.pm'} or croak "Cannot read Ode.pm: $!";
my $pod = do { local $/ = undef; <$fh> };
close $fh or croak "Cannot close Ode.pm: $!";
for my $name (@Math::RiceMath::Ode::EXPORT_OK) {
    my $re = $name =~ /_f32\z/msx ? qr/C<\Q$name\E>/msx : qr/^=head2 \Q$name\E\b/msx;
    like( $pod, $re, "$name has POD" );
}
like( $pod, qr/^=head1 ERRORS/msx, 'ERRORS section' );

done_testing();

1;
