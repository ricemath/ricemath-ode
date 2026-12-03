package main;

use strict;
use warnings;

use Carp                qw(croak);
use Math::RiceMath::Ode ();

require Test2::V0;    # runtime load: perl -c works without it
Test2::V0->import;
if ( !eval { Math::RiceMath::Ode::FFI::library_path(); 1 } ) {
    skip_all('the C library is not built');
}

sub decay { my ( $t, $y ) = @_; return [ -$y->[0] ] }
sub zeros { my ($n) = @_; return [ (0) x $n ] }

sub near {
    my ( $got, $want, $tol, $label ) = @_;
    return ok( abs( $got - $want ) <= $tol, "$label: $got vs $want" );
}
sub invoke_perl { my ( $name, @args ) = @_; return Math::RiceMath::Ode->can($name)->(@args) }

# Given exact inputs, when a function runs, then the result matches a closed form (y' = -y, the
# cubic Hermite form, the work-length formulas); the gate replays check the Rust core bits.
for my $sfx ( q{}, '_f32' ) {
    my $o   = $sfx ? { rtol => 1e-5, atol => 1e-6 } : { rtol => 1e-9, atol => 1e-12 };
    my $tol = $sfx ? 5e-4                           : 1e-6;
    my $c   = sub { my $name = shift; return invoke_perl( "$name$sfx", @_ ) };
    my $arc = { t0 => 0, t1 => 1, y0 => [0], y1 => [1], f0 => [0], f1 => [0] };
    near( $c->( 'error_norm', [$_], [1], [1], 1e-6, 1e-3 ), $_ / 1.001e-3, 1e-5, 'error_norm' )
        for 0.002, 0.005;
    for my $y ( 1, 100 ) {
        my $h = $c->( 'initial_step', \&decay, 0, 10, [$y], [ -$y ], 5, undef, zeros(2) );
        ok( $h > 0 && $h < 10, "initial_step$sfx for y $y gives $h" );
    }
    for my $case ( [ 0.25, 0.15625 ], [ 0.5, 0.5 ] ) {
        $c->( 'hermite', $arc, $case->[0], my $out = [0] );
        is( $out->[0], $case->[1], "hermite$sfx at $case->[0]" );
    }
    is( [ $c->( 'work_len', 7, 3 ), $c->( 'richardson_work_len', 7, 3 ) ],
        [ 27,                       33 ],
        "work lengths$sfx"
    );
    for my $case ( [ 'dopri5', 7, 1 ], [ 'bs23', 4, 2 ] ) {
        my ( $method, $stages, $y )   = @{$case};
        my ( $k,      $y_new,  $err ) = ( [ -$y, (0) x ( $stages - 1 ) ], [0], [0] );
        $c->( 'step', $method, \&decay, 0, 0.1, [$y], $k, $y_new, $err );
        near( $y_new->[0], $y * exp(-0.1), 1e-4, "step$sfx $method" );
        my ( $work, $count ) = ( zeros( $c->( 'work_len', $stages, 1 ) ), 0 );
        my $stats = $c->( 'solve', $method, \&decay, 0, $y, my $sol = [1], $o, $work );
        near( $sol->[0], exp( -$y ), $tol, "solve$sfx $method" );
        $c->( 'solve_with', $method, \&decay, 0, $y, [1], $o, $work, sub { $count++; return 0 } );
        is( $count, $stats->{accepted}, "solve_with$sfx $method observer calls" );
    }
    for my $t1 ( 1, 2 ) {
        $c->(
            'solve_dense', 'dopri5', \&decay, 0, [1],
            [ $t1 / 2, $t1 ],
            my $y_out = [ 0, 0 ],
            $o, zeros(9)
        );
        near( $y_out->[$_], exp( -$t1 / ( 2 - $_ ) ), $tol, "solve_dense$sfx" ) for 0, 1;
        $c->( 'solve_integral', 'dopri5', \&decay, 0, $t1, [1], my $area = [0], $o, zeros(9) );
        near( $area->[0], 1 - exp( -$t1 ), 100 * $tol, "solve_integral$sfx t1 $t1" );
        my ( $y, $r, $err ) = ( [1], [1], [0] );
        $c->( 'solve_fixed', 'rk4', \&decay, 0, $t1, 10 * $t1, $y, zeros(6) );
        $c->( 'solve_fixed_richardson', 'rk4', \&decay, 0, $t1, 10 * $t1, $r, $err, zeros(8) );
        near( $_->[0], exp( -$t1 ), 1e-4, "solve_fixed$sfx t1 $t1" ) for $y, $r;
    }
    for my $level ( 0.5, 0.25 ) {
        my $g    = sub { return $_[1][0] - $level };
        my $got  = $c->( 'solve_event', 'dopri5', \&decay, $g, 0, 2, [1], $o, zeros(10) );
        my @find = map {
            $c->(
                'solve_event_dir', 'dopri5', \&decay, $g, 0, 2, [1], { %{$o}, direction => $_ },
                zeros(10)
            )->{found}
        } -1, 1;
        near( $got->{t}, -log $level, 100 * $tol, "solve_event$sfx level $level" );
        is( [ $got->{found}, @find ], [ 1, 1, 0 ], "event directions$sfx level $level" );
    }
}

# Given the native Rust run made by the gate, when replayed through Perl,
# then scalar, state, local error and statistics bits match in both precisions.
sub native_case {
    my ( $number, $suffix, $a ) = @_;
    my $run  = sub { my $name = shift; return invoke_perl( "$name$suffix", @_ ) };
    my $take = sub { my ($n)  = @_;    return [ splice @{$a}, 0, $n ] };
    if ( $number == 0 ) {
        my ( $atol, $rtol, $n ) = splice @{$a}, 0, 3;
        return [ $run->( 'error_norm', $take->($n), $take->($n), $take->($n), $atol, $rtol ) ];
    }
    if ( $number == 2 ) {
        my ( $t, $t0, $t1, $n ) = splice @{$a}, 0, 4;
        my %arc = ( t0 => $t0, t1 => $t1 );
        $arc{$_} = $take->($n) for qw(y0 y1 f0 f1);
        my $out = zeros($n);
        $run->( 'hermite', \%arc, $t, $out );
        return $out;
    }
    my $method  = $number == 1 ? undef : shift @{$a};
    my $problem = shift @{$a};
    return      if $problem != 0;
    shift @{$a} if $number == 6;    # observer id: the native observer continues
    my ( $t0, $t1 ) = splice @{$a}, 0, 2;
    if ( $number == 3 ) {
        my $n = shift @{$a};
        my $y = $take->($n);
        my ( $out, $err ) = ( zeros($n), zeros($n) );
        $run->( 'step', $method, \&decay, $t0, $t1, $y, $a, $out, $err );
        return [ @{$out}, @{$err} ];
    }
    my $q = $number == 1 ? shift @{$a} : undef;
    my %options;
    @options{qw(rtol atol first_step max_step max_steps)} = splice @{$a}, 0, 5;
    my $n = shift @{$a};
    my $y = $take->($n);
    return [ $run->( 'initial_step', \&decay, $t0, $t1, $y, $a, $q, \%options, zeros( 2 * $n ) ) ]
        if $number == 1;
    my $work = zeros( $run->( 'work_len', ( 4, 7, 6, 6, 4 )[$method], $n ) );
    my @args = ( $method, \&decay, $t0, $t1, $y, \%options, $work );
    push @args, sub { return 0 }

        if $number == 6;
    my $stats = $run->( $number == 6 ? 'solve_with' : 'solve', @args );
    return [ @{$y}, @{$stats}{qw(steps accepted rejected evaluations jacobians)} ];
}

sub replay_native {
    my ($path) = @_;
    open my $native_fh, '<', $path or croak "Cannot read native results: $!";
    my @lines = <$native_fh>;
    close $native_fh or croak "Cannot close native results: $!";
    my %seen;
    for my $line (@lines) {
        chomp $line;
        my ( $tag, $type, $number, $label, $args, $out, $status ) = split /\t/msx, $line;
        next if $tag ne 'R' || $status || $number !~ /\A(?:0|1|2|3|5|6)\z/msx;
        my $key = "$type:$number";
        next if ( $seen{$key} // 0 ) >= 2;
        my @a   = map { unpack 'd>', pack 'H*', $_ } split /,/msx, $args;
        my $got = native_case( $number, $type eq 'f32' ? '_f32' : q{}, \@a );
        next if !defined $got;
        my @expected = map { unpack 'd>', pack 'H*', $_ } split /,/msx, $out;
        my $fmt      = $type eq 'f32' ? 'f*' : 'd*';
        is( pack( $fmt, @{$got} ), pack( $fmt, @expected ), "$type Rust bits $number $label" );
        $seen{$key}++;
    }
    return is(
        [ sort values %seen ],
        [ (2) x 12 ],
        'two native inputs per replayed function and precision'
    );
}

replay_native( $ENV{RICEMATH_ODE_RESULTS} ) if $ENV{RICEMATH_ODE_RESULTS};

# Given invalid input, when a function runs, then it throws the class of the C kind with its detail.
my $base = 'Math::RiceMath::Ode::Error';
my %bad  = (
    solve        => [ 'dopri5', \&decay, 0, 1, [1], { rtol => -1 }, zeros(9) ],
    initial_step => [ \&decay, 0, 1, [1], [-1], 5, { atol => -1 }, zeros(2) ],
    step         => [ 'rk4', \&decay, 0, 0.1, [1], [0], [0], [0] ],
    solve_dense  => [ 'dopri5', \&decay, 0, [1], [0.5], [], undef, zeros(9) ],
    solve_event  => [ 'dopri5', \&decay, \&decay, 0, 1, [1], { rtol => -1 }, zeros(10) ],
    solve_fixed  => [ 'rk4', \&decay, 0, 1, 10, [1], [] ],
);
for my $name ( sort keys %bad ) {
    isa_ok( dies( sub { invoke_perl( $name, @{ $bad{$name} } ) } ),
        ["${base}::InvalidInput"], "$name error" );
}
isa_ok( dies( sub { invoke_perl( 'hermite', undef, 0.5, [0] ) } ),
    ["${base}::NullPointer"], 'hermite null step' );
my $bad = dies( sub { invoke_perl( 'solve', @{ $bad{solve} } ) } );
is( [ $bad->status, $bad->kind_name, $bad->position, $bad->field, $bad->reason, "$bad" ],
    [   2049, 'invalid_input', 7, 'rtol',
        'must be finite and at least 0',
        'invalid_input: rtol: must be finite and at least 0'
    ],
    'detail of invalid options'
);

# Given a callback that dies, when the solver runs, then the exception comes back unchanged.
my $obj = bless {}, 'Local::Failure';
## no critic (ErrorHandling::RequireCarping) -- callback failures must be rethrown unchanged
my @die = ( [ 'solve', 'dopri5', sub { die "boom\n" }, 0, 1, [1], undef, zeros(9) ] );
push @die, [ 'solve_event', 'dopri5', \&decay, sub { die $obj }, 0, 1, [1], undef, zeros(10) ];
is( [   map {
            dies( sub { invoke_perl( @{$_} ) } )
        } @die
    ],
    [ "boom\n", exact_ref($obj) ],
    'callback exceptions'
);

# Given the export list, when read, then every function has POD.
open my $fh, '<', $INC{'Math/RiceMath/Ode.pm'} or croak "Cannot read Ode.pm: $!";
my $pod = do { local $/ = undef; <$fh> };
close $fh or croak "Cannot close Ode.pm: $!";
like( $pod, qr/C<\Q@{[ s{_f32\z}{}msxr ]}\E\(/msx, "$_ has POD" )
    for @Math::RiceMath::Ode::EXPORT_OK;

done_testing();

1;
