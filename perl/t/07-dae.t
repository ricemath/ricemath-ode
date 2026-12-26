package main;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin             qw($Bin);
use Math::RiceMath::Ode qw(
    dae dae_fd dae_band dae_differential dae_consistent_start dae_consistent_start_fd dae_f32
    dae_work_len dae_fd_work_len dae_band_work_len dae_consistent_start_work_len
    dae_consistent_start_fd_work_len dae_work_len_f32);
require Test2::V0;
Test2::V0->import;

my $live = eval { require FFI::Platypus; Math::RiceMath::Ode::FFI::library_path(); 1 };
plan( skip_all => 'needs FFI::Platypus and the built C library (set RICEMATH_ODE_LIB)' ) if !$live;

# The reference file is read in place.
my $reference
    = File::Spec->catfile( $Bin, ( File::Spec->updir ) x 2, 'tests', 'data', 'dae_reference.tab' );
plan( skip_all => 'repository checkout required (reference file tests/data/dae_reference.tab)' )
    if !-e $reference;
open my $fh, '<', $reference or croak "Cannot read $reference: $!";
my @rows = map { [ split /\t/msx ] } grep { !/\A(?:\#|function)/msx } <$fh>;
close $fh or croak "Cannot close $reference: $!";
@rows = grep { $_->[2] eq 'robertson' } @rows;

sub zeros { my ($n) = @_; return [ (0) x $n ] }

sub close_to {
    my ( $got, $want, $rel, $abs ) = @_;
    return abs( $got - $want ) <= $rel * abs($want) + $abs;
}

sub res {
    my ( $t, $y, $yp ) = @_;
    return [
        $yp->[0] + 0.04 * $y->[0] - 1e4 * $y->[1] * $y->[2],
        $yp->[1] - 0.04 * $y->[0] + 1e4 * $y->[1] * $y->[2] + 3e7 * $y->[1]**2,
        $y->[0] + $y->[1] + $y->[2] - 1,
    ];
}

sub jac {
    my ( $t, $y, $yp, $c ) = @_;
    return [
        0.04 + $c,
        -1e4 * $y->[2],
        -1e4 * $y->[1],
        -0.04,
        1e4 * $y->[2] + 6e7 * $y->[1] + $c,
        1e4 * $y->[1],
        1, 1, 1
    ];
}
my $options = { rtol => 1e-8, atol => 1e-12 };
ok( scalar @rows, 'the reference file has Robertson rows' );
for my $row (@rows) {
    my ( $t, $i, $want ) = @{$row}[ 3, 4, 5 ];
    my ( $y, $z ) = ( [ 1, 0, 0 ], [ 1, 0, 0 ] );
    dae(\&res, \&jac, 0, $t, $y, [ -0.04, 0.04, 0 ],
        $options,
        zeros( dae_work_len(3) ),
        [ 0, 0, 0 ]
    );
    ok( close_to( $y->[$i], $want, 1e-5, 1e-9 ), "dae t=$t i=$i" );
    dae_fd(
        \&res, 0, $t, $z, [ -0.04, 0.04, 0 ],
        $options,
        zeros( dae_fd_work_len(3) ),
        [ 0, 0, 0 ]
    );
    ok( close_to( $z->[$i], $want, 1e-5, 1e-9 ), "dae_fd t=$t i=$i" );
}
my $flags = [ 1, 1, 0 ];
my ( $y1, $y2 ) = ( [ 1, 0, 0 ], [ 1, 0, 0 ] );
dae_differential(
    \&res, \&jac, $flags, 0, 0.4, $y1, [ -0.04, 0.04, 0 ],
    $options,
    zeros( dae_work_len(3) ),
    [ 0, 0, 0 ]
);
dae(\&res, \&jac, 0, 0.4, $y2, [ -0.04, 0.04, 0 ],
    $options,
    zeros( dae_work_len(3) ),
    [ 0, 0, 0 ]
);
ok( close_to( $y1->[0], $y2->[0], 1e-6, 1e-9 ), 'dae_differential agrees with dae' );

# A diagonal problem has the band layout of kl = ku = 0.
my $yb = [ 1, 2 ];
dae_band(
    sub { my ( $t, $y, $yp ) = @_; return [ $yp->[0] + $y->[0], $yp->[1] + $y->[1] ] },
    sub { my ( $t, $y, $yp, $c ) = @_; return [ 1 + $c, 1 + $c ] },
    0, 0, 0, 1, $yb, [ -1, -2 ], $options, zeros( dae_band_work_len( 2, 0, 0 ) ), [ 0, 0 ]
);
ok( close_to( $yb->[0], exp(-1), 0, 1e-6 ), 'dae_band' );

my ( $ys, $yps ) = ( [ 1, 0, 0 ], [ 0, 0, 0 ] );
dae_consistent_start(
    \&res, \&jac, 0, $ys, $yps, $flags, $options,
    zeros( dae_consistent_start_work_len(3) ),
    [ 0, 0, 0 ]
);
ok( close_to( $yps->[0], -0.04, 1e-6, 1e-9 ), 'dae_consistent_start' );
$yps = [ 0, 0, 0 ];
dae_consistent_start_fd(
    \&res, 0, $ys, $yps, $flags, $options,
    zeros( dae_consistent_start_fd_work_len(3) ),
    [ 0, 0, 0 ]
);
ok( close_to( $yps->[0], -0.04, 1e-6, 1e-9 ), 'dae_consistent_start_fd' );

# One invalid input: a negative rtol.
my $err = dies(
    sub {
        dae(\&res, \&jac, 0, 1,
            [  1,    0,    0 ],
            [ -0.04, 0.04, 0 ],
            { rtol => -1 },
            zeros( dae_work_len(3) ),
            [ 0, 0, 0 ]
        );
    }
);
ok( ref $err && $err->isa('Math::RiceMath::Ode::Error'), 'a negative rtol throws' );

# An exception in a callback does not cross the C call; it is thrown again after it.
like(
    dies(
        sub {
            dae(sub { die "res boom\n" },
                \&jac, 0, 1,
                [  1,    0,    0 ],
                [ -0.04, 0.04, 0 ],
                $options,
                zeros( dae_work_len(3) ),
                [ 0, 0, 0 ]
            );
        }
    ),
    qr/res[ ]boom/msx,
    'a residual exception is thrown again'
);
my $f = [ 1, 0 ];
dae_f32(
    sub { my ( $t, $y, $yp ) = @_; return [ $yp->[0] + $y->[0], $y->[1] ] },
    sub { my ( $t, $y, $yp, $c ) = @_; return [ 1 + $c, 0, 0, 1 ] },
    0,
    1,
    $f,
    [ -1, 0 ],
    { rtol => 1e-5, atol => 1e-8 },
    zeros( dae_work_len_f32(2) ),
    [ 0, 0 ]
);
ok( close_to( $f->[0], exp(-1), 0, 1e-3 ), 'dae_f32' );
done_testing();
1;
