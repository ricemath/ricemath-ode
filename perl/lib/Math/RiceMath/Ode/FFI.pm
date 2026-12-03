## no critic (Modules::ProhibitMultiplePackages) -- each C record needs a package of its own
package Math::RiceMath::Ode::FFI::Detail;

use strict;
use warnings;
use FFI::Platypus::Record;

record_layout_1(
    int32        => 'code',
    uint32       => 'set',
    uint64       => 'expected',
    uint64       => 'found',
    uint64       => 'index',
    double       => 'expected_value',
    double       => 'found_value',
    'string(32)' => 'field',
    'string(128)' => 'reason',
);

package Math::RiceMath::Ode::FFI::Stats;

use FFI::Platypus::Record;

record_layout_1( uint32 => 'steps', uint32 => 'accepted', uint32 => 'rejected', uint32 => 'evaluations', uint32 => 'jacobians' );

package Math::RiceMath::Ode::FFI::Event;

use FFI::Platypus::Record;

record_layout_1( double => 't', int32 => 'found', ( uint32 => 'steps', uint32 => 'accepted', uint32 => 'rejected', uint32 => 'evaluations', uint32 => 'jacobians' ) );

package Math::RiceMath::Ode::FFI::EventF32;

use FFI::Platypus::Record;

record_layout_1( float => 't', int32 => 'found', ( uint32 => 'steps', uint32 => 'accepted', uint32 => 'rejected', uint32 => 'evaluations', uint32 => 'jacobians' ) );

package Math::RiceMath::Ode::FFI;

use strict;
use warnings;

use English qw(-no_match_vars);
use Carp    qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer buffer_to_scalar);
use FFI::Platypus::Memory qw(memcpy);
use Math::RiceMath::Ode::Error;

our $VERSION = '0.1.0';

my $NAN     = 'NaN' + 0;
my $PAD     = "\0" x 8;
my $DETAIL  = 'Math::RiceMath::Ode::FFI::Detail';
my @REAL    = ( { fmt => 'd', size => 8, type => 'double' }, { fmt => 'f', size => 4, type => 'float' } );
my %METHOD  = ( bs23 => 0, dopri5 => 1, rkf45 => 2, cash_karp => 3, rk4 => 4 );
my %WRITTEN = map { $_ => 1 } qw(y k y_new work y_out integral out err);
my %CALLBACK_TYPE = ( f => 'rm_rhs', g => 'rm_event', observe => 'rm_observer' );
my ( $PLATYPUS, %FUNCTION );

sub library_path {
    my $env  = $ENV{RICEMATH_ODE_LIB};
    my $ext  = $OSNAME eq 'darwin' ? 'dylib' : 'so';
    my $root = File::Spec->catdir( dirname( File::Spec->rel2abs(__FILE__) ), ( q{..} ) x 5 );
    my $file = File::Spec->catfile( $root, 'target', 'release', "libricemath_ode_capi.$ext" );
    return $env  if defined $env && -f $env;
    return $file if -f $file;
    my $message = 'library not found: RICEMATH_ODE_LIB=' . ( $env // 'unset' ) . " and $file";
    Math::RiceMath::Ode::Error::LibraryNotFound->throw( message => $message );
    return;
}

sub platypus {
    return $PLATYPUS if $PLATYPUS;
    my $ffi   = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    my %alias = (
        rm_rhs        => '(double,opaque,opaque,size_t,opaque)->void',
        rm_rhs_f32    => '(float,opaque,opaque,size_t,opaque)->void',
        rm_event      => '(double,opaque,size_t,opaque)->double',
        rm_event_f32  => '(float,opaque,size_t,opaque)->float',
        rm_observer   => '(opaque,opaque)->int',
    );
    for my $name ( sort keys %alias ) { $ffi->type( $alias{$name} => $name ) }
    $PLATYPUS = $ffi;
    return $ffi;
}

sub guarded {
    my ( $st, $run ) = @_;
    return if $st->{failed};
    my $result;
    my $ok = eval { $result = $run->(); 1 };
    if ( !$ok ) {
        $st->{failed} = 1;
        $st->{error}  = $EVAL_ERROR;
        return;
    }
    return $result;
}

sub read_reals {
    my ( $st, $ptr, $n ) = @_;
    my $real = $st->{real};
    return [ unpack $real->{fmt} . q{*}, buffer_to_scalar( $ptr, $n * $real->{size} ) ];
}

sub rhs_closure {
    my ( $st, $code ) = @_;
    my ( $fmt, $size ) = @{ $st->{real} }{qw(fmt size)};
    return sub {
        my ( $t, $yp, $dyp, $n ) = @_;
        my $bytes = guarded(
            $st,
            sub {
                my $packed = pack "$fmt*", @{ $code->( $t, read_reals( $st, $yp, $n ) ) };
                length($packed) == $n * $size or die "derivative has the wrong length\n";
                return $packed;
            }
        ) // pack "$fmt*", ($NAN) x $n;
        memcpy( $dyp, ( scalar_to_buffer $bytes )[0], $n * $size );
        return;
    };
}

sub event_closure {
    my ( $st, $code ) = @_;
    return sub {
        my ( $t, $yp, $n ) = @_;
        my $value = guarded( $st, sub { $code->( $t, read_reals( $st, $yp, $n ) ) } );
        return defined $value ? 0 + $value : $NAN;
    };
}

sub accepted_hash {
    my ( $st, $ptr ) = @_;
    my ( $fmt, $size ) = @{ $st->{real} }{qw(fmt size)};
    my ( $t0, $t1, @rest ) = unpack "${fmt}2 J5", buffer_to_scalar( $ptr, 2 * $size + 40 );
    my $n    = pop @rest;
    my %step = ( t0 => $t0, t1 => $t1, n => $n );
    @step{qw(y0 y1 f0 f1)} = map { read_reals( $st, $_, $n ) } @rest;
    return \%step;
}

sub observer_closure {
    my ( $st, $code ) = @_;
    return sub {
        my ($ptr) = @_;
        my $stop = guarded( $st, sub { $code->( accepted_hash( $st, $ptr ) ) ? 1 : 0 } );
        return defined $stop ? $stop : 1;
    };
}

sub pack_options {
    my ( $st, $given ) = @_;
    my %o = (
        rtol => 1e-3, atol => 1e-6, first_step => 0, max_step => 9**9**9, max_steps => 100_000,
        %{ $given // {} },
    );
    my @real = @o{qw(rtol atol first_step max_step)};
    return $st->{f32} ? pack( 'f4 L', @real, $o{max_steps} ) : pack( 'd4 L x4', @real, $o{max_steps} );
}

sub pointer_of {
    my ( $st, $name ) = @_;
    return ( scalar_to_buffer $st->{bufs}{$name} )[0];
}

sub real_arg {
    my ( $st, $name, $src, $val ) = @_;
    return ( $st->{real}{type}, $val->{$src} );
}

sub uint_arg {
    my ( $st, $name, $src, $val ) = @_;
    return ( 'uint32', $val->{$src} );
}

sub ctx_arg {
    return ( 'opaque', undef );
}

sub int_arg {
    my ( $st, $name, $src, $val ) = @_;
    return ( 'int', $val->{$src}{direction} // 0 ) if $name eq 'direction';
    my $method = $val->{$src};
    $method = $METHOD{$method} // croak("unknown tableau $method") if $method !~ /\A[0-4]\z/msx;
    return ( 'int', $method );
}

sub size_arg {
    my ( $st, $name, $src, $val, $derived ) = @_;
    return ( 'size_t', $derived ? scalar @{ $val->{$src} } : $val->{$src} );
}

sub array_arg {
    my ( $st, $name, $src, $val ) = @_;
    $st->{bufs}{$src} = pack( $st->{real}{fmt} . q{*}, @{ $val->{$src} } ) . $PAD;
    return ( 'opaque', pointer_of( $st, $src ) );
}

sub options_arg {
    my ( $st, $name, $src, $val ) = @_;
    $st->{bufs}{$src} = pack_options( $st, $val->{$src} );
    return ( 'opaque', pointer_of( $st, $src ) );
}

sub accepted_arg {
    my ( $st, $name, $src, $val ) = @_;
    my $step = $val->{$src};
    my @bufs = map { pack( $st->{real}{fmt} . q{*}, @{ $step->{$_} } ) . $PAD } qw(y0 y1 f0 f1);
    push @{ $st->{keep} }, @bufs;
    my @pointers = map { +( scalar_to_buffer $_ )[0] } @bufs;
    my $n        = scalar @{ $step->{y0} };
    $st->{bufs}{$src} = pack $st->{real}{fmt} . '2 J5', @{$step}{qw(t0 t1)}, @pointers, $n;
    return ( 'opaque', pointer_of( $st, $src ) );
}

sub callback_arg {
    my ( $st, $name, $src, $val ) = @_;
    my %make = ( f => \&rhs_closure, g => \&event_closure, observe => \&observer_closure );
    my $type = $CALLBACK_TYPE{$name} . ( $st->{f32} && $name ne 'observe' ? '_f32' : q{} );
    my $closure = platypus()->closure( $make{$name}->( $st, $val->{$src} ) );
    push @{ $st->{keep} }, $closure;
    return ( $type, $closure );
}

sub out_arg {
    my ( $st, $kind ) = @_;
    $st->{out} = $kind;
    if ( $kind eq 'stats' || $kind eq 'event' ) {
        my $class = $kind eq 'stats' ? 'Stats' : $st->{f32} ? 'EventF32' : 'Event';
        $class = "Math::RiceMath::Ode::FFI::$class";
        $st->{rec} = $class->new;
        return ( "record($class)", $st->{rec} );
    }
    $st->{bufs}{q{@out}} = "\0" x 16;
    return ( 'opaque', pointer_of( $st, q{@out} ) );
}

my %KIND = (
    ( map { $_ => 'real' } qw(t t0 t1 h atol rtol) ),
    ( map { $_ => 'uint' } qw(steps q) ),
    ( map { $_ => 'int' } qw(method direction) ),
    ( map { $_ => 'size' } qw(stages n) ),
    ( map { $_ => 'array' } qw(err y0 y1 f0 y k y_new work t_out y_out integral out) ),
    ( map { $_ => 'callback' } qw(f g observe) ),
    options => 'options',
    step    => 'accepted',
    ctx     => 'ctx',
);
my %HANDLER = (
    real     => \&real_arg,
    uint     => \&uint_arg,
    int      => \&int_arg,
    size     => \&size_arg,
    array    => \&array_arg,
    callback => \&callback_arg,
    options  => \&options_arg,
    accepted => \&accepted_arg,
    ctx      => \&ctx_arg,
);

sub marshal {
    my ( $st, $token, $val ) = @_;
    return out_arg( $st, substr $token, 1 ) if index( $token, q{=} ) == 0;
    my ( $name, $src ) = split /:/msx, $token;
    my $derived = defined $src;
    $src //= $name;
    my $kind = $KIND{$name} // ( $name =~ /_len\z/msx ? 'size' : croak("unknown token $name") );
    return $HANDLER{$kind}->( $st, $name, $src, $val, $derived );
}

sub call_c {
    my ( $spec, $st, $types, $values ) = @_;
    my $name = $spec->{cname} . ( $st->{f32} && !$spec->{shared} ? '_f32' : q{} );
    $FUNCTION{$name} //= platypus()->function( $name => [ @{$types}, "record($DETAIL)" ] => 'int' );
    return $FUNCTION{$name}->call( @{$values} );
}

sub write_back {
    my ( $spec, $st, $val ) = @_;
    return if $spec->{name} eq 'error_norm';
    for my $name ( grep { $WRITTEN{$_} } keys %{ $st->{bufs} } ) {
        my $count = scalar @{ $val->{$name} };
        @{ $val->{$name} } = unpack $st->{real}{fmt} . q{*}, $st->{bufs}{$name};
        splice @{ $val->{$name} }, $count;
    }
    return;
}

sub result {
    my ($st) = @_;
    my $kind = $st->{out} // q{};
    return unpack( 'J', $st->{bufs}{q{@out}} ) if $kind eq 'size';
    return unpack( $st->{real}{fmt}, $st->{bufs}{q{@out}} ) if $kind eq 'real';
    return 1 if !$st->{rec};
    my %stats = map { $_ => $st->{rec}->$_ } qw(steps accepted rejected evaluations jacobians);
    return \%stats if $kind eq 'stats';
    return { t => $st->{rec}->t, found => $st->{rec}->found, stats => \%stats };
}

sub detail_fields {
    my ($detail) = @_;
    my %fields = map { $_ => $detail->$_ } qw(set expected found index expected_value found_value field reason);
    s/\0.*//msx for @fields{qw(field reason)};
    return %fields;
}

sub invoke {
    my ( $spec, $f32, @args ) = @_;
    my @names = @{ $spec->{perl} };
    croak "$spec->{name}: expected " . scalar(@names) . ' arguments' if @args != @names;
    my %val;
    @val{@names} = @args;
    my $st = { f32 => $f32, real => $REAL[ $f32 ? 1 : 0 ], bufs => {}, keep => [] };
    my ( @types, @values );
    for my $token ( @{ $spec->{c} } ) {
        my ( $type, $value ) = marshal( $st, $token, \%val );
        push @types,  $type;
        push @values, $value;
    }
    my $detail = $DETAIL->new;
    my $code = call_c( $spec, $st, \@types, [ @values, $detail ] );
    write_back( $spec, $st, \%val );
    die $st->{error} if $st->{failed};
    Math::RiceMath::Ode::Error->throw( status => $code, detail_fields($detail) ) if $code;
    return result($st);
}

1;

__END__

=head1 NAME

Math::RiceMath::Ode::FFI - internal FFI::Platypus layer of Math::RiceMath::Ode

=head1 DESCRIPTION

This module is internal. It finds the C library (the path in C<RICEMATH_ODE_LIB>,
else C<target/release/libricemath_ode_capi.so> under the repository root), defines the
C records, and calls one C function for one table line of L<Math::RiceMath::Ode>.
A callback that dies is caught, the library gets NaN (or a stop request), and the
saved exception is thrown again after the C call.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
