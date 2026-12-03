package Math::RiceMath::Ode::FFI;
## no critic (Modules::ProhibitMultiplePackages) -- the C detail record needs a package of its own
package Math::RiceMath::Ode::FFI::Detail;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(
    sint32        => 'code',
    uint32        => 'set',
    uint64        => 'expected',
    uint64        => 'found',
    uint64        => 'index',
    double        => 'expected_value',
    double        => 'found_value',
    'string(32)'  => 'field',
    'string(128)' => 'reason',
);

package Math::RiceMath::Ode::FFI;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer buffer_to_scalar);
use FFI::Platypus::Memory qw(memcpy);
use Math::RiceMath::Ode::Error;
our $VERSION = '0.1.0';
my $NAN    = 'NaN' + 0;
my $DETAIL = 'Math::RiceMath::Ode::FFI::Detail';
my @REAL
    = ( { fmt => 'd', size => 8, type => 'double' }, { fmt => 'f', size => 4, type => 'float' } );
my %METHOD  = ( bs23 => 0, dopri5 => 1, rkf45 => 2, cash_karp => 3, rk4 => 4 );
my %WRITTEN = map { $_ => 1 } qw(y k y_new work y_out integral out err);
my @STATS   = qw(steps accepted rejected evaluations jacobians);
my ( $PLATYPUS, %FUNCTION );
END { %FUNCTION = (); $PLATYPUS = undef; }

sub library_path {
    my $env  = $ENV{RICEMATH_ODE_LIB};
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $root = File::Spec->catdir( dirname( File::Spec->rel2abs(__FILE__) ), (q{..}) x 5 );
    my $file = File::Spec->catfile( $root, 'target', 'release', "libricemath_ode_capi.$ext" );
    return $env  if defined $env && -f $env;
    return $file if -f $file;
    return Math::RiceMath::Ode::Error::LibraryNotFound->throw(
        message => 'library not found: RICEMATH_ODE_LIB=' . ( $env // 'unset' ) . " and $file" );
}

sub platypus {
    return $PLATYPUS if $PLATYPUS;
    my $ffi = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    for my $f32 ( q{}, '_f32' ) {
        my $real = $f32 ? 'float' : 'double';
        $ffi->type( "($real,opaque,opaque,size_t,opaque)->void" => "rm_rhs$f32" );
        $ffi->type( "($real,opaque,size_t,opaque)->$real"       => "rm_event$f32" );
    }
    $ffi->type( '(opaque,opaque)->int' => 'rm_observe' );
    return $PLATYPUS = $ffi;
}

# Run a Perl callback; after a die, keep the exception and answer undef from then on.
sub guarded {
    my ( $st, $run ) = @_;
    return if $st->{failed};
    my $result;
    return $result if eval { $result = $run->(); 1 };
    @{$st}{qw(failed error)} = ( 1, $@ );
    return;
}

sub read_reals {
    my ( $st, $ptr, $n ) = @_;
    return [ unpack $st->{real}{fmt} . q{*}, buffer_to_scalar( $ptr, $n * $st->{real}{size} ) ];
}

sub accepted_hash {
    my ( $st, $ptr ) = @_;
    my $fmt = $st->{real}{fmt};
    my ( $t0, $t1, @rest ) = unpack "${fmt}2 J5",
        buffer_to_scalar( $ptr, 2 * $st->{real}{size} + 40 );
    my $n    = pop @rest;
    my %step = ( t0 => $t0, t1 => $t1, n => $n );
    @step{qw(y0 y1 f0 f1)} = map { read_reals( $st, $_, $n ) } @rest;
    return \%step;
}

my %CLOSURE = (
    f => sub {
        my ( $st,  $code ) = @_;
        my ( $fmt, $size ) = @{ $st->{real} }{qw(fmt size)};
        return sub {
            my ( $t, $yp, $dyp, $n ) = @_;
            my $out = guarded( $st,
                sub { pack "$fmt*", @{ $code->( $t, read_reals( $st, $yp, $n ) ) } } );
            $out = pack "$fmt*", ($NAN) x $n if !defined $out || length $out != $n * $size;
            memcpy( $dyp, ( scalar_to_buffer $out )[0], $n * $size );
            return;
        };
    },
    g => sub {
        my ( $st, $code ) = @_;
        return sub {
            my ( $t, $yp, $n ) = @_;
            return guarded( $st, sub { 0 + $code->( $t, read_reals( $st, $yp, $n ) ) } ) // $NAN;
        };
    },
    observe => sub {
        my ( $st, $code ) = @_;
        return sub {
            my ($ptr) = @_;
            return guarded( $st, sub { $code->( accepted_hash( $st, $ptr ) ) ? 1 : 0 } ) // 1;
        };
    },
);

# Keep packed bytes alive in the call state and answer their address.
sub buffer_arg {
    my ( $st, $name, $bytes ) = @_;
    $st->{bufs}{$name} = $bytes . "\0" x 8;
    return ( 'opaque', ( scalar_to_buffer $st->{bufs}{$name} )[0] );
}

sub options_arg {
    my ( $st, $name, $given ) = @_;
    my %o = (
        rtol       => 1e-3,
        atol       => 1e-6,
        first_step => 0,
        max_step   => 9**9**9,
        max_steps  => 100_000,
        %{ $given // {} }
    );
    my $layout = $st->{real}{fmt} . '4 L' . ( $st->{f32} ? q{} : ' x4' );
    return buffer_arg( $st, $name, pack $layout, @o{qw(rtol atol first_step max_step max_steps)} );
}

sub accepted_arg {
    my ( $st, $name, $step ) = @_;
    return ( 'opaque', undef ) if !defined $step;
    my $fmt  = $st->{real}{fmt};
    my @bufs = map { pack( "$fmt*", @{ $step->{$_} } ) . "\0" x 8 } qw(y0 y1 f0 f1);
    push @{ $st->{keep} }, @bufs;
    my @pointers = map { ( scalar_to_buffer $_ )[0] } @bufs;
    return buffer_arg(
        $st, $name,
        pack "${fmt}2 J5",
        @{$step}{qw(t0 t1)},
        @pointers, scalar @{ $step->{y0} }
    );
}

sub callback_arg {
    my ( $st, $name, $code ) = @_;
    my $type = $name eq 'f' ? 'rm_rhs' : $name eq 'g' ? 'rm_event' : 'rm_observe';
    $type .= '_f32' if $st->{f32} && $name ne 'observe';
    my $closure = platypus()->closure( $CLOSURE{$name}->( $st, $code ) );
    push @{ $st->{keep} }, $closure;
    return ( $type, $closure );
}

# Each handler gets ( $st, $name, $value, $is_derived ) and answers ( C type, C value ).
my %HANDLER = (
    real      => sub { ( $_[0]{real}{type}, $_[2] ) },
    uint      => sub { ( 'uint32',          $_[2] ) },
    ctx       => sub { ( 'opaque',          undef ) },
    size      => sub { ( 'size_t',          $_[3] ? scalar @{ $_[2] } : $_[2] ) },
    direction => sub { ( 'int',             $_[2]{direction} // 0 ) },
    method    => sub {
        (   'int',
            $METHOD{ $_[2] } // ( $_[2] =~ /\A[0-4]\z/msx ? $_[2] : croak "unknown tableau $_[2]" )
        )
    },
    array    => sub { buffer_arg( $_[0], $_[1], pack( $_[0]{real}{fmt} . q{*}, @{ $_[2] } ) ) },
    options  => \&options_arg,
    accepted => \&accepted_arg,
    callback => \&callback_arg,
);
my %KIND = (
    ( map { $_ => 'real' } qw(t t0 t1 h atol rtol) ),
    ( map { $_ => 'uint' } qw(steps q) ),
    ( map { $_ => 'size' } qw(stages n) ),
    ( map { $_ => 'array' } qw(err y0 y1 f0 y k y_new work t_out y_out integral out) ),
    ( map { $_ => 'callback' } qw(f g observe) ),
    ( map { $_ => $_ } qw(method direction options ctx) ),
    step => 'accepted',
);

sub marshal {
    my ( $st, $token, $val ) = @_;
    if ( index( $token, q{=} ) == 0 ) {    # the result: a buffer that the C function fills
        $st->{out} = substr $token, 1;
        return buffer_arg( $st, q{@out}, "\0" x 32 );
    }
    my ( $name, $src ) = split /:/msx, $token;
    my $kind = $KIND{$name} // ( $name =~ /_len\z/msx ? 'size' : croak "unknown token $name" );
    return $HANDLER{$kind}->( $st, $src // $name, $val->{ $src // $name }, defined $src );
}

sub result {
    my ($st) = @_;
    return if !defined $st->{out};
    my ( $kind, $fmt, $buf ) = ( $st->{out}, $st->{real}{fmt}, $st->{bufs}{q{@out}} );
    return unpack $kind eq 'size' ? 'J' : $fmt, $buf if $kind eq 'size' || $kind eq 'real';
    my ( $t, $found, @n )
        = $kind eq 'stats' ? ( undef, undef, unpack 'L5', $buf ) : unpack "$fmt l L5", $buf;
    my %stats;
    @stats{@STATS} = @n;
    return $kind eq 'stats' ? \%stats : { t => $t, found => $found, stats => \%stats };
}

sub invoke {
    my ( $spec, $f32, @args ) = @_;
    my %val;
    croak "$spec->{name}: expected " . scalar @{ $spec->{perl} } . ' arguments'
        if @args != @{ $spec->{perl} };
    @val{ @{ $spec->{perl} } } = @args;
    my $st     = { f32 => $f32, real => $REAL[ $f32 ? 1 : 0 ], bufs => {}, keep => [] };
    my @pairs  = map { [ marshal( $st, $_, \%val ) ] } @{ $spec->{c} };
    my $detail = $DETAIL->new;
    my $cname  = $spec->{cname} . ( $f32 && !$spec->{shared} ? '_f32' : q{} );
    $FUNCTION{$cname} //= platypus()
        ->function( $cname => [ ( map { $_->[0] } @pairs ), "record($DETAIL)*" ] => 'int' );
    my $code = $FUNCTION{$cname}->call( ( map { $_->[1] } @pairs ), $detail );

    for my $name ( grep { $WRITTEN{$_} && $spec->{name} ne 'error_norm' } keys %{ $st->{bufs} } ) {
        @{ $val{$name} }
            = ( unpack $st->{real}{fmt} . q{*}, $st->{bufs}{$name} )[ 0 .. $#{ $val{$name} } ];
    }
    ## no critic (ErrorHandling::RequireCarping) -- rethrow the callback exception unchanged
    die $st->{error} if $st->{failed};
    my %field = map { $_ => $detail->$_ }
        qw(set expected found index expected_value found_value field reason);
    s/\0.*//msx for @field{qw(field reason)};
    Math::RiceMath::Ode::Error->throw( status => $code, %field ) if $code;
    return result($st);
}

1;

__END__

=head1 NAME

Math::RiceMath::Ode::FFI - internal FFI::Platypus layer of Math::RiceMath::Ode

=cut
