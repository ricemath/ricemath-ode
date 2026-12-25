package main;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin             qw($Bin);
use Math::RiceMath::Ode qw(
    radau5 radau5_fd radau5_mass radau5_mass_fd radau5_interp radau5_work_len radau5_fd_work_len
    bdf bdf_fd bdf_band bdf_interp bdf_fixed bdf_work_len bdf_fd_work_len bdf_band_work_len);
require Test2::V0;
Test2::V0->import;

my $live = eval { require FFI::Platypus; Math::RiceMath::Ode::FFI::library_path(); 1 };
plan( skip_all => 'needs FFI::Platypus and the built C library (set RICEMATH_ODE_LIB)' ) if !$live;

# The reference files are read in place.
my $reference
    = File::Spec->catfile( $Bin, ( File::Spec->updir ) x 2, 'tests', 'data', 'radau5.tsv' );
plan( skip_all => 'repository checkout required (reference file tests/data/radau5.tsv)' )
    if !-e $reference;

sub rows {
    my ( $file, $problem ) = @_;
    my $path = File::Spec->catfile( $Bin, ( File::Spec->updir ) x 2, 'tests', 'data', $file );
    open my $fh, '<', $path or croak "Cannot read $path: $!";
    my @lines = <$fh>;
    close $fh or croak "Cannot close $path: $!";
    chomp @lines;
    my @rows = grep { $_->[2] eq $problem }
        map { [ split /\t/msx ] } grep { !/\A(?:\#|function)/msx } @lines;
    return @rows;
}
sub zeros { my ($n) = @_; return [ (0) x $n ] }

sub close_to {
    my ( $got, $want, $rel, $abs ) = @_;
    return abs( $got - $want ) <= $rel * abs($want) + $abs;
}
sub stiff   { my ( $t, $y ) = @_; return [ -1000 * $y->[0] + $y->[1], $y->[0] - 2 * $y->[1] ] }
sub stiff_j { return [ -1000, 1, 1, -2 ] }

sub rob {
    my ( $t, $y ) = @_;
    my ( $r1, $r2, $r3 ) = ( 0.04 * $y->[0], 1e4 * $y->[1] * $y->[2], 3e7 * $y->[1]**2 );
    return [ -$r1 + $r2, $r1 - $r2 - $r3, $r3 ];
}

sub rob_j {
    my ( $t, $y ) = @_;
    my ( $b, $c ) = @{$y}[ 1, 2 ];
    return [ -0.04, 1e4 * $c, 1e4 * $b, 0.04, -1e4 * $c - 6e7 * $b, -1e4 * $b, 0, 6e7 * $b, 0 ];
}
sub lin { my ( $t, $y ) = @_; return [ -$y->[0] + $y->[1], 0.5 * $y->[0] - 2 * $y->[1] ] }
sub lin_j { my ( $t, $y ) = @_; return [ -1, 1, 0.5, -2 ] }
my $inf = 9**9**9;

sub opts {
    my ( $rtol, $atol ) = @_;
    return { rtol => $rtol, atol => $atol, max_step => $inf, max_steps => 100_000 };
}

# Given n, when the work lengths are asked, then they are the Rust ones.
is( radau5_work_len(2), 56, 'radau5_work_len' );
is( bdf_work_len(1),    25, 'bdf_work_len' );
ok( radau5_fd_work_len(2) > radau5_work_len(2), 'radau5_fd_work_len' );
ok( bdf_fd_work_len(1) > bdf_work_len(1),       'bdf_fd_work_len' );
ok( bdf_band_work_len( 3, 1, 1 ) > 0,           'bdf_band_work_len' );

# Given the reference rows, when the functions replay them, then they agree.
for my $r ( rows( 'radau5.tsv', 'stiff_linear' ) ) {
    my ( undef, undef, undef, $t, $i, $v ) = @{$r};
    my ( $y, $z ) = ( [ 1, 1 ], [ 1, 1 ] );
    radau5( \&stiff, \&stiff_j, 0, $t, $y, opts( 1e-10, 1e-13 ), zeros(56), zeros(6) );
    ok( close_to( $y->[$i], $v, 1e-7, 1e-9 ), "radau5 t=$t i=$i" );
    radau5_fd( \&stiff, 0, $t, $z, opts( 1e-10, 1e-13 ), zeros( radau5_fd_work_len(2) ), zeros(6) );
    ok( close_to( $z->[$i], $v, 1e-6, 1e-8 ), "radau5_fd t=$t i=$i" );
}
for my $r ( rows( 'radau5.tsv', 'robertson' ) ) {
    my ( undef, undef, undef, $t, $i, $v ) = @{$r};
    my $y = [ 1, 0, 0 ];
    radau5( \&rob, \&rob_j, 0, $t, $y, opts( 1e-10, 1e-14 ), zeros( radau5_work_len(3) ),
        zeros(9) );
    ok( close_to( $y->[$i], $v, 1e-6, 1e-12 ), "robertson t=$t i=$i" );
}
my $g  = sub { my ( $t, $y ) = @_; return [ -$y->[0] + $y->[1], $y->[0] + 2 * $y->[1] ] };
my $gj = sub { return [ -1, 1, 1, 2 ] };
for my $r ( rows( 'radau5.tsv', 'index1' ) ) {
    my ( undef, undef, undef, $t, $i, $v ) = @{$r};
    my ( $y, $z, $mass ) = ( [ 1, -0.5 ], [ 1, -0.5 ], [ 1, 0, 0, 0 ] );
    radau5_mass(
        $g, $gj, $mass, 0, $t, $y,
        opts( 1e-10, 1e-12 ),
        zeros( radau5_fd_work_len(2) ),
        zeros(6)
    );
    ok( close_to( $y->[$i], $v, 1e-7, 1e-9 ), "radau5_mass t=$t i=$i" );
    radau5_mass_fd(
        $g, $mass, 0, $t, $z,
        opts( 1e-10, 1e-12 ),
        zeros( radau5_fd_work_len(2) ),
        zeros(6)
    );
    ok( close_to( $z->[$i], $v, 1e-6, 1e-8 ), "radau5_mass_fd t=$t i=$i" );
}
for my $r ( rows( 'bdf_reference.tab', 'robertson' ) ) {
    my ( undef, undef, undef, $t, $i, $v ) = @{$r};
    my $y = [ 1, 0, 0 ];
    bdf( \&rob, \&rob_j, 0, $t, $y, opts( 1e-8, 1e-12 ), zeros( bdf_fd_work_len(3) ), zeros(3) );
    ok( close_to( $y->[$i], $v, 1e-5, 1e-10 ), "bdf t=$t i=$i" );
}
for my $r ( rows( 'bdf_reference.tab', 'robertson_x' ) ) {
    my ( undef, undef, undef, $t, $i, $v ) = @{$r};
    my $y = [ 1, 0, 0 ];
    bdf_fd( \&rob, 0, $t, $y, opts( 1e-8, 1e-12 ), zeros( bdf_fd_work_len(3) ), zeros(3) );
    ok( close_to( $y->[$i], $v, 1e-3, 1e-8 ), "bdf_fd t=$t i=$i" );
}

# Given a full band, when bdf_band runs, then it equals bdf.
my ( $dense, $band ) = ( [ 1, 1 ], [ 1, 1 ] );
bdf( \&lin, \&lin_j, 0, 1, $dense, opts( 1e-9, 1e-12 ), zeros( bdf_fd_work_len(2) ), zeros(2) );
bdf_band(
    \&lin, \&lin_j, 1, 1, 0, 1, $band,
    opts( 1e-9, 1e-12 ),
    zeros( bdf_band_work_len( 2, 1, 1 ) ),
    zeros(2)
);
ok( close_to( $band->[$_], $dense->[$_], 1e-6, 1e-9 ), "band equals dense $_" ) for 0 .. 1;

# Given theta or s of 0, when the interpolants run, then they return the start.
my $out = [0];
radau5_interp( 0, [2], [ 0.1, 0.2, 0.3 ], $out );
is( $out, [2], 'radau5_interp at the start' );
bdf_interp( 0, 1, [ 5, 4 ], $out );
is( $out, [5], 'bdf_interp at the start' );

# Given a history, when bdf_fixed steps, then it follows exp(-t).
my $yf = [1];
bdf_fixed(
    1, 9,
    sub { [ -$_[1][0] ] },
    sub { [-1] },
    0,   0.1,       [ 1, exp(-0.1) ],
    $yf, zeros(25), zeros(1)
);
ok( abs( $yf->[0] - exp(-1) ) < 3e-2, 'bdf_fixed' );

# Given an invalid input or a failing callback, when called, then an exception is thrown.
ok( dies(
        sub { radau5( \&stiff, \&stiff_j, 0, 1, [ 1, 1 ], { rtol => -1 }, zeros(56), zeros(6) ) }
    ),
    'radau5: bad rtol dies'
);
ok( dies( sub { bdf( \&stiff, \&stiff_j, 0, 1, [ 1, 1 ], { rtol => -1 }, zeros(25), zeros(2) ) } ),
    'bdf: bad rtol dies'
);
ok( dies(
        sub {
            bdf_fixed( 0, 1, \&stiff, \&stiff_j, 0, 0.1, [ 1, 1 ], [ 1, 1 ], zeros(100), zeros(2) );
        }
    ),
    'bdf_fixed: order 0 dies'
);
like(
    dies(
        sub {
            radau5_fd( sub { die "boom\n" }, 0, 1, [1], opts( 1e-6, 1e-9 ), zeros(100), zeros(3) );
        }
    ),
    qr/boom/,
    'callback error reaches the caller'
);
done_testing();
1;
