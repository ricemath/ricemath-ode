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
sub decay       { my ( $t,    $y )    = @_; return [ -$y->[0] ] }
sub invoke_perl { my ( $name, @args ) = @_; return Math::RiceMath::Ode->can($name)->(@args) }
sub zeros       { my ($n) = @_; return [ (0) x $n ] }

# Given two inputs per precision, compare every function to a single fresh Rust core run.
# No numeric expected value is typed here; pack 'f' rounds the f32 results.
my $native = 'target/perl/part2';
mkdir 'target/perl' if !-d 'target/perl';

sub native_reference {
    my $source = <<'RUST';
use ricemath_ode::*;
fn run<T: Float>() {
    let c = T::from_f64;
    let f = |_: T, y: &[T], dy: &mut [T]| dy[0] = -y[0];
    let o = Options::<T>::default();
    for v in [1.0, 2.0] {
        let mut results = Vec::new();
        let emit = |name: &str, xs: &[T]| { print!("{} {}", if T::MANTISSA_DIGITS == 24 {"f"} else {"d"}, name); for x in xs { print!(" {:016x}", x.to_f64().to_bits()); } println!(); };
        emit("error_norm", &[control::error_norm(&[c(v)], &[c(1.0)], &[c(1.0)], c(1e-6), c(1e-3))]);
        emit("initial_step", &[control::initial_step(&mut {f}, c(0.0), c(v), &[c(1.0)], &[c(-1.0)], 2, &o, &mut [T::ZERO;2]).unwrap()]);
        let arc = Accepted {t0:c(0.0),t1:c(2.0),y0:&[c(1.0)],y1:&[c(2.0)],f0:&[c(-1.0)],f1:&[c(-2.0)]};
        let mut out = [T::ZERO]; hermite(&arc,c(v/2.0),&mut out); emit("hermite", &out);
        let (mut k, mut y, mut err) = ([T::ZERO;4], [c(1.0)], [T::ZERO]); k[0]=c(-1.0);
        step(&BS23,&mut {f},c(0.0),c(v/10.0),&y,&mut k,&mut out,&mut err).unwrap(); emit("step", &[out[0],err[0]]);
        emit("work_len", &[c(work_len(4,v as usize) as f64)]); emit("richardson_work_len", &[c(fixed::richardson_work_len(4,v as usize) as f64)]);
        for name in ["solve","solve_with","solve_dense","solve_integral","solve_event","solve_event_dir","solve_fixed","solve_fixed_richardson"] {
            y[0]=c(1.0); err[0]=T::ZERO; let mut w=[T::ZERO;9]; let g=|_:T,y:&[T]|y[0]-c(0.5);
            let stats = match name {
                "solve" => solve(&BS23,f,c(0.0),c(v),&mut y,&o,&mut w).unwrap(),
                "solve_with" => solve_with(&BS23,f,c(0.0),c(v),&mut y,&o,&mut w, |_|false).unwrap(),
                "solve_dense" => { let s=dense::solve_dense(&BS23,f,c(0.0),&mut y,&[c(v)],&mut out,&o,&mut w).unwrap(); results.push(out[0]); s },
                "solve_integral" => { let s=dense::solve_integral(&BS23,f,c(0.0),c(v),&mut y,&mut err,&o,&mut w).unwrap(); results.push(err[0]); s },
                "solve_event" | "solve_event_dir" => { let e=event::solve_event_dir(&BS23,f,g,c(0.0),c(v),&mut y,&event::EventOptions::new(&o),&mut w).unwrap(); results.extend([c(f64::from(u8::from(e.found))),e.t]); e.stats },
                "solve_fixed" => fixed::solve_fixed(&RK4,f,c(0.0),c(v),10,&mut y,&mut w).unwrap(),
                _ => { let s=fixed::solve_fixed_richardson(&RK4,f,c(0.0),c(v),10,&mut y,&mut err,&mut w).unwrap(); results.push(err[0]); s }
            };
            results.insert(0,y[0]); results.extend([stats.steps,stats.accepted,stats.rejected,stats.evaluations,stats.jacobians].map(|n|c(f64::from(n)))); emit(name,&results); results.clear();
        }
    }
}
fn main() {run::<f64>();run::<f32>();}
RUST
    open my $rs, '>', "$native.rs" or croak "Cannot write Rust reference: $!";
    print {$rs} $source or croak "Cannot write Rust reference: $!";
    return close $rs    or croak "Cannot close Rust reference: $!";
}
native_reference();
my @rlib = glob 'target/debug/libricemath_ode.rlib';
my @libs = map { ( '-L', $_ ) } 'target/debug/deps', glob 'target/debug/build/*/*/out';
system 'nice', '-n', '10', 'rustc', '--edition=2024', "$native.rs", @libs,
    '--extern', "ricemath_ode=$rlib[0]", '-o', $native;
is( $?, 0, 'Rust reference compiled' );
open my $ref, '-|', "./$native" or croak "Cannot run Rust reference: $!";
my @lines = <$ref>;
close $ref or croak "Rust reference failed: $!";
my %count;

sub numeric_case {
    my ( $fmt, $name, $v ) = @_;

    my $call = sub { return invoke_perl( $name . ( $fmt eq 'f' ? '_f32' : q{} ), @_ ) };
    my ( $y, $out, $err, $work ) = ( [1], [0], [0], zeros(9) );
    my @got;
    if ( $name eq 'error_norm' ) { return $call->( [$v], [1], [1], 1e-6, 1e-3 ) }
    if ( $name eq 'initial_step' ) {
        return $call->( \&decay, 0, $v, $y, [-1], 2, undef, zeros(2) );
    }
    if ( $name eq 'hermite' ) {
        $call->( { t0 => 0, t1 => 2, y0 => [1], y1 => [2], f0 => [-1], f1 => [-2] }, $v / 2, $out );
        return @{$out};
    }
    if ( $name eq 'step' ) {
        $call->( 'bs23', \&decay, 0, $v / 10, $y, [ -1, 0, 0, 0 ], $out, $err );
        return ( @{$out}, @{$err} );
    }
    if ( $name =~ /work_len\z/msx ) { return $call->( 4, $v ) }
    {
        my @args = ( 'bs23', \&decay, 0, $v, $y, undef, $work );
        @args = ( 'bs23', \&decay, 0, $y, [$v], $out, undef, $work ) if $name eq 'solve_dense';
        splice @args, 5, 0, $err if $name eq 'solve_integral';
        splice @args, 2, 0, sub { return $_[1][0] - 0.5 }
            if $name =~ /solve_event/msx;
        @args = ( 'rk4', \&decay, 0, $v, 10, $y, $work ) if $name =~ /solve_fixed/msx;
        splice @args, 6, 0, $err if $name eq 'solve_fixed_richardson';
        push @args, sub { return 0 }

            if $name eq 'solve_with';
        my $stats = $call->(@args);
        @got = @{$y};
        push @got, @{$out} if $name eq 'solve_dense';
        push @got, @{$err} if $name eq 'solve_integral' || $name eq 'solve_fixed_richardson';
        push @got, @{$stats}{qw(found t)} if $name =~ /solve_event/msx;
        $stats = $stats->{stats} if $name =~ /solve_event/msx;
        push @got, @{$stats}{qw(steps accepted rejected evaluations jacobians)};
    }
    return @got;
}
for my $line (@lines) {
    my ( $fmt, $name, @hex ) = split /\s+/msx, $line;
    my $v = ++$count{"$fmt:$name"};
    is( pack( "$fmt*", numeric_case( $fmt, $name, $v ) ),
        pack( "$fmt*", map { unpack 'd>', pack 'H*', $_ } @hex ),
        "$fmt $name input $v Rust bits"
    );
}
is( [ sort values %count ], [ (2) x 28 ], 'two inputs for all 14 functions in both precisions' );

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
