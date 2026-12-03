package Math::RiceMath::Ode::Error;

use strict;
use warnings;

use overload q{""} => \&message, fallback => 1;

our $VERSION = '0.1.0';

my @KINDS = qw(
    invalid_input step_size_too_small too_many_steps non_finite_value
    singular_matrix null_pointer panic unknown_error
);
my @NUMBERS = qw(expected found index expected_value found_value);
my $BYTE    = 256;
my %CLASS_OF_KIND;

sub class_name {
    my ($kind_name) = @_;
    return join q{}, map {ucfirst} split /_/msx, $kind_name;
}

for my $i ( 0 .. $#KINDS ) {
    my $class = __PACKAGE__ . q{::} . class_name( $KINDS[$i] );
    $CLASS_OF_KIND{ $i + 1 } = $class;
}
for my $class ( values %CLASS_OF_KIND, __PACKAGE__ . '::LibraryNotFound' ) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- subclasses are made from one list
    no strict 'refs';
    @{ $class . '::ISA' } = (__PACKAGE__);
}
for my $name (qw(status kind kind_name field reason position set), @NUMBERS) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- accessors are made from one list
    no strict 'refs';
    *{ __PACKAGE__ . q{::} . $name } = sub { return $_[0]{$name} };
}

sub new {
    my ( $class, %args ) = @_;
    my $status = $args{status} // 0;
    my $kind   = $status % $BYTE;
    my $set    = $args{set} // 0;
    my $self   = { %args, status => $status, kind => $kind, set => $set };
    $self->{kind_name} = $kind ? ( $KINDS[ $kind - 1 ] // 'unknown' ) : undef;
    $self->{position}  = $status >= $BYTE ? int( $status / $BYTE ) - 1 : undef;
    my $bit = 1;
    for my $name (@NUMBERS) {
        $self->{$name} = ( $set & $bit ) ? $args{$name} : undef;
        $bit *= 2;
    }
    if ( $class eq __PACKAGE__ && $CLASS_OF_KIND{$kind} ) { $class = $CLASS_OF_KIND{$kind} }
    return bless $self, $class;
}

sub throw {
    my ( $class, %args ) = @_;
    die $class->new(%args);
}

sub message {
    my ($self) = @_;
    return $self->{message} if defined $self->{message};
    my @parts = grep { defined && length } $self->{kind_name}, $self->{field}, $self->{reason};
    return join ': ', @parts;
}

1;

__END__

=head1 NAME

Math::RiceMath::Ode::Error - exception classes of Math::RiceMath::Ode

=head1 SYNOPSIS

    use Math::RiceMath::Ode::Error ();
    Math::RiceMath::Ode::Error->throw( status => 1, field => 'rtol', reason => 'bad' );

=head1 DESCRIPTION

The base class has the accessors C<status>, C<kind>, C<kind_name>, C<field>,
C<reason>, C<position> (the zero-based C argument, or undef) and the number
fields C<expected>, C<found>, C<index>, C<expected_value> and C<found_value>.
A number field is undef unless the C<set> mask of the C detail marks it.
The object stringifies to its message. C<throw> on the base class picks the
subclass of the kind: InvalidInput, StepSizeTooSmall, TooManySteps,
NonFiniteValue, SingularMatrix, NullPointer, Panic or UnknownError.
C<LibraryNotFound> is thrown when the C library is missing.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
