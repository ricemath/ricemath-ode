package main;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin             qw($Bin);
use Math::RiceMath::Ode qw(
    dop853_work_len dop853_step dop853_error_norm dop853_dense_prepare dop853_dense_eval
    dop853_solve dop853_solve_dense dop853_solve_event);
require Test2::V0;
Test2::V0->import;

my $live = eval { require FFI::Platypus; Math::RiceMath::Ode::FFI::library_path(); 1 };
plan( skip_all => 'needs FFI::Platypus and the built C library (set RICEMATH_ODE_LIB)' ) if !$live;

# The reference file is read in place (mpmath, 40 digits).
my $path = File::Spec->catfile( $Bin, ( File::Spec->updir ) x 2, 'tests', 'data', 'dop853.tsv' );
plan( skip_all => 'repository checkout required (reference file tests/data/dop853.tsv)' )
    if !-e $path;
open my $fh, '<', $path or croak "Cannot read $path: $!";
my @lines = <$fh>;
close $fh or croak "Cannot close $path: $!";
chomp @lines;
my @rows = map { [ split /\t/msx ] } grep { !/\A(?:\#|function)/msx } @lines;

sub decay      { my ( $t, $y ) = @_; return [ -$y->[0] ] }
sub oscillator { my ( $t, $y ) = @_; return [ $y->[1], -$y->[0] ] }
sub zeros      { my ($n) = @_; return [ (0) x $n ] }
my $tight = { rtol => 1e-13, atol => 1e-14 };

# Given the mpmath rows, when dop853_solve runs, then each value agrees to 1e-11.
is( scalar @rows, 18, 'the reference file has 18 rows' );
for my $r (@rows) {
    my ( undef, undef, $problem, $t, $index, $value ) = @{$r};
    my $y = $problem eq 'decay' ? [1] : [ 1, 0 ];
    dop853_solve( $problem eq 'decay' ? \&decay : \&oscillator,
        0, $t, $y, $tight, zeros( dop853_work_len( scalar @{$y} ) + 0 ) );
    ok( abs( $y->[$index] - $value ) < 1e-11, "$problem t=$t index=$index" );
}

# Given a step, when the dense output is prepared, then its ends match the step.
my ( $y, $k, $yn, $e5, $e3, $rc )
    = ( [ 1, 0 ], zeros(26), zeros(2), zeros(2), zeros(2), zeros(14) );
$k->[0] = 0;    # f(0, y) = (0, -1)
$k->[1] = -1;
dop853_step( \&oscillator, 0, 0.3, $y, $k, $yn, $e5, $e3 );
my $k16 = zeros(32);
@{$k16}[ 0 .. 25 ] = @{$k};
dop853_dense_prepare( \&oscillator, 0, 0.3, $y, $yn, $k16, $rc );
my ( $a, $b ) = ( zeros(2), zeros(2) );
dop853_dense_eval( 0, 0.3, $y, $rc, 0,   $a );
dop853_dense_eval( 0, 0.3, $y, $rc, 0.3, $b );
is( $a, $y, 'dense output at t0 is y0' );
ok( abs( $b->[0] - $yn->[0] ) < 1e-14 && abs( $b->[1] - $yn->[1] ) < 1e-14, 'dense end is y_new' );

# Given known errors, when the norm is taken, then it follows the combined rule.
my ( $ea, $eb, $sc ) = ( 3e-9, 4e-9, 2e-6 );
my ( $q5, $q3 ) = ( ( $ea / $sc )**2, ( $eb / $sc )**2 );
my $norm = dop853_error_norm( [$ea], [$eb], [1], [0.5], 1e-6, 1e-6 );
ok( abs( $norm - $q5 / sqrt( $q5 + 0.01 * $q3 ) ) < 1e-13, 'error norm' );
is( dop853_error_norm( [0], [0], [1], [1], 1e-6, 1e-6 ), 0, 'zero error gives zero' );

# Given dense times and an event, when solved, then the result matches the exact answer.
my $yd   = [ 1,   0 ];
my $tout = [ 0.5, 1, 2 ];
my $yout = zeros(6);
dop853_solve_dense( \&oscillator, 0, $yd, $tout, $yout, $tight, zeros(52) );
ok( abs( $yout->[ 2 * $_ ] - cos( $tout->[$_] ) ) < 1e-10, "dense row $_" ) for 0 .. 2;
my $ye = [ 1, 0 ];
my $ev = dop853_solve_event( \&oscillator, sub { $_[1][0] }, 0, 3, $ye, $tight, zeros(78) );
ok( $ev->{found} && abs( $ev->{t} - atan2( 1, 0 ) ) < 1e-9, 'event at pi/2' );

# Given invalid input or a failing callback, when called, then an exception is thrown.
ok( dies( sub { dop853_solve( \&decay, 0, 1, [1], { rtol => -1 }, zeros(52) ) } ),
    'bad rtol dies' );
ok( dies( sub { dop853_solve( \&decay, 0, 1, [1], $tight, zeros(1) ) } ), 'short work dies' );
like(
    dies(
        sub {
            dop853_solve( sub { die "boom\n" }, 0, 1, [1], $tight, zeros(52) );
        }
    ),
    qr/boom/,
    'callback error reaches the caller'
);
done_testing();
1;
