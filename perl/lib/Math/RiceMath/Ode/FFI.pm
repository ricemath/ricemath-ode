## no critic (Modules::ProhibitMultiplePackages) -- the C detail record needs a package of its own
package Math::RiceMath::Ode::FFI::Detail;

use strict;
use warnings;
use FFI::Platypus::Record;

record_layout_1(
    int32 => 'code', uint32 => 'set', uint64 => 'expected', uint64 => 'found', uint64 => 'index',
    double => 'expected_value', double => 'found_value', 'string(32)' => 'field',
    'string(128)' => 'reason',
);

package Math::RiceMath::Ode::FFI;

use English qw(-no_match_vars);
use Carp    qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer buffer_to_scalar);
use FFI::Platypus::Memory qw(memcpy);
use Math::RiceMath::Ode::Error;

our $VERSION = '0.1.0';

my $NAN    = 'NaN' + 0;
my $PAD    = "\0" x 8;
my $DETAIL = 'Math::RiceMath::Ode::FFI::Detail';
my @REAL   = ( { fmt => 'd', size => 8, type => 'double' }, { fmt => 'f', size => 4, type => 'float' } );
my %METHOD = ( bs23 => 0, dopri5 => 1, rkf45 => 2, cash_karp => 3, rk4 => 4 );
my %WRITTEN = map { $_ => 1 } qw(y k y_new work y_out integral out err);
my %CALLBACK_TYPE = ( f => 'rm_rhs', g => 'rm_event', observe => 'rm_observer' );
my ( $PLATYPUS, %FUNCTION );

sub library_path {
    my $env  = $ENV{RICEMATH_ODE_LIB};
    my $ext  = $OSNAME eq 'darwin' ? 'dylib' : 'so';
    my $root = File::Spec->catdir( dirname( File::Spec->rel2abs(__FILE__) ), (q{..}) x 5 );
    my $file = File::Spec->catfile( $root, 'target', 'release', "libricemath_ode_capi.$ext" );
    return $env  if defined $env && -f $env;
    return $file if -f $file;
    my $message = 'library not found: RICEMATH_ODE_LIB=' . ( $env // 'unset' ) . " and $file";
    return Math::RiceMath::Ode::Error::LibraryNotFound->throw( message => $message );
}

sub platypus {
    return $PLATYPUS if $PLATYPUS;
    my $ffi = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    my %alias = (
        rm_rhs       => '(double,opaque,opaque,size_t,opaque)->void',
        rm_rhs_f32   => '(float,opaque,opaque,size_t,opaque)->void',
        rm_event     => '(double,opaque,size_t,opaque)->double',
        rm_event_f32 => '(float,opaque,size_t,opaque)->float',
        rm_observer  => '(opaque,opaque)->int',
    );
    $ffi->type( $alias{$_} => $_ ) for sort keys %alias;
    return $PLATYPUS = $ffi;
}

# Run a Perl callback once; after a die, keep the exception and answer undef from then on.
sub guarded {
    my ( $st, $run ) = @_;
    return if $st->{failed};
    my $result;
    return $result if eval { $result = $run->(); 1 };
    @{$st}{qw(failed error)} = ( 1, $EVAL_ERROR );
    return;
}

sub read_reals {
    my ( $st, $ptr, $n ) = @_;
    return [ unpack $st->{real}{fmt} . q{*}, buffer_to_scalar( $ptr, $n * $st->{real}{size} ) ];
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

my %CLOSURE = (
    f => sub {
        my ( $st, $code ) = @_;
        my ( $fmt, $size ) = @{ $st->{real} }{qw(fmt size)};
        return sub {
            my ( $t, $yp, $dyp, $n ) = @_;
            my $bytes = guarded( $st, sub { pack "$fmt*", @{ $code->( $t, read_reals( $st, $yp, $n ) ) } } );
            $bytes = pack "$fmt*", ($NAN) x $n if !defined $bytes || length $bytes != $n * $size;
            memcpy( $dyp, ( scalar_to_buffer $bytes )[0], $n * $size );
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
        return sub { guarded( $st, sub { $code->( accepted_hash( $st, $_[0] ) ) ? 1 : 0 } ) // 1 };
    },
);

sub pack_options {
    my ( $st, $given ) = @_;
    my %o = ( rtol => 1e-3, atol => 1e-6, first_step => 0, max_step => 9**9**9, max_steps => 100_000, %{ $given // {} } );
    my @real = @o{qw(rtol atol first_step max_step)};
    return $st->{f32} ? pack( 'f4 L', @real, $o{max_steps} ) : pack( 'd4 L x4', @real, $o{max_steps} );
}

# Keep a packed copy of a Perl value alive in the call state and answer its address.
sub buffer_arg {
    my ( $st, $name, $bytes ) = @_;
    $st->{bufs}{$name} = $bytes;
    return ( 'opaque', ( scalar_to_buffer $st->{bufs}{$name} )[0] );
}

sub accepted_arg {
    my ( $st, $name, $step ) = @_;
    my @bufs = map { pack( $st->{real}{fmt} . q{*}, @{ $step->{$_} } ) . $PAD } qw(y0 y1 f0 f1);
    push @{ $st->{keep} }, @bufs;
    my @pointers = map { +( scalar_to_buffer $_ )[0] } @bufs;
    return buffer_arg( $st, $name, pack $st->{real}{fmt} . '2 J5', @{$step}{qw(t0 t1)}, @pointers, scalar @{ $step->{y0} } );
}

sub method_arg {
    my ($method) = @_;
    $method = $METHOD{$method} // croak("unknown tableau $method") if $method !~ /\A[0-4]\z/msx;
    return ( 'int', $method );
}

my %KIND = (
    ( map { $_ => 'real' } qw(t t0 t1 h atol rtol) ),
    ( map { $_ => 'uint' } qw(steps q) ),
    ( map { $_ => 'size' } qw(stages n) ),
    ( map { $_ => 'array' } qw(err y0 y1 f0 y k y_new work t_out y_out integral out) ),
    ( map { $_ => 'callback' } qw(f g observe) ),
    method => 'method', direction => 'direction', options => 'options', step => 'accepted', ctx => 'ctx',
);

# Each handler gets ( $st, $name, $value, $is_derived ) and answers ( C type, C value ).
my %HANDLER = (
    real      => sub { ( $_[0]{real}{type}, $_[2] ) },
    uint      => sub { ( 'uint32', $_[2] ) },
    ctx       => sub { ( 'opaque', undef ) },
    size      => sub { ( 'size_t', $_[3] ? scalar @{ $_[2] } : $_[2] ) },
    method    => sub { method_arg( $_[2] ) },
    direction => sub { ( 'int', $_[2]{direction} // 0 ) },
    array     => sub { buffer_arg( $_[0], $_[1], pack( $_[0]{real}{fmt} . q{*}, @{ $_[2] } ) . $PAD ) },
    options   => sub { buffer_arg( $_[0], $_[1], pack_options( $_[0], $_[2] ) ) },
    accepted  => sub { accepted_arg( @_[ 0, 1, 2 ] ) },
    callback  => sub {
        my ( $st, $name, $code ) = @_;
        my $type = $CALLBACK_TYPE{$name} . ( $st->{f32} && $name ne 'observe' ? '_f32' : q{} );
        my $closure = platypus()->closure( $CLOSURE{$name}->( $st, $code ) );
        push @{ $st->{keep} }, $closure;
        return ( $type, $closure );
    },
);

sub marshal {
    my ( $st, $token, $val ) = @_;
    if ( index( $token, q{=} ) == 0 ) {    # the result: a buffer that the C function fills
        $st->{out} = substr $token, 1;
        return buffer_arg( $st, q{@out}, "\0" x 40 );
    }
    my ( $name, $src ) = split /:/msx, $token;
    my $kind = $KIND{$name} // ( $name =~ /_len\z/msx ? 'size' : croak("unknown token $name") );
    my $value = $val->{ $src // $name };
    return $HANDLER{$kind}->( $st, $src // $name, $value, defined $src );
}

sub result {
    my ($st) = @_;
    my ( $kind, $fmt, $buf ) = ( $st->{out}, $st->{real}{fmt}, $st->{bufs}{q{@out}} );
    return unpack 'J', $buf if $kind eq 'size';
    return unpack $fmt, $buf if $kind eq 'real';
    my @names = qw(steps accepted rejected evaluations jacobians);
    return { zip_stats( \@names, [ unpack 'L5', $buf ] ) } if $kind eq 'stats';
    my ( $t, $found, @stats ) = unpack "$fmt l L5", $buf;
    return { t => $t, found => $found, stats => { zip_stats( \@names, \@stats ) } };
}

sub zip_stats { my ( $names, $values ) = @_; return map { $names->[$_] => $values->[$_] } 0 .. $#{$names} }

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
    my $cname  = $spec->{cname} . ( $f32 && !$spec->{shared} ? '_f32' : q{} );
    $FUNCTION{$cname} //= platypus()->function( $cname => [ @types, "record($DETAIL)" ] => 'int' );
    my $code = $FUNCTION{$cname}->call( @values, $detail );
    for my $name ( grep { $WRITTEN{$_} && $spec->{name} ne 'error_norm' } keys %{ $st->{bufs} } ) {
        my $count = scalar @{ $val{$name} };
        @{ $val{$name} } = ( unpack $st->{real}{fmt} . q{*}, $st->{bufs}{$name} )[ 0 .. $count - 1 ];
    }
    die $st->{error} if $st->{failed};
    if ($code) {
        my %fields = map { $_ => $detail->$_ } qw(set expected found index expected_value found_value field reason);
        s/\0.*//msx for @fields{qw(field reason)};
        Math::RiceMath::Ode::Error->throw( status => $code, %fields );
    }
    return result($st);
}

1;

__END__

=head1 NAME

Math::RiceMath::Ode::FFI - internal FFI::Platypus layer of Math::RiceMath::Ode

=head1 DESCRIPTION

Internal. It finds the C library (C<RICEMATH_ODE_LIB>, else C<target/release/libricemath_ode_capi.so>
under the repository root), defines the C detail record, and makes one C call for one table
line of L<Math::RiceMath::Ode>. A callback that dies is caught, the library gets NaN (or a
stop request), and the saved exception is thrown again after the C call.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
