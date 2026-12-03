package Math::RiceMath::Ode::Error;

use strict;
use warnings;

use overload q{""} => \&message, fallback => 1;

our $VERSION = '0.1.0';

my @KINDS = qw(invalid_input step_size_too_small too_many_steps non_finite_value
    singular_matrix null_pointer panic unknown_error);
my @NUMBERS = qw(expected found index expected_value found_value);
my $BYTE    = 256;
my %CLASS_OF_KIND;

for my $i ( 0 .. $#KINDS ) {
    $CLASS_OF_KIND{ $i + 1 } = __PACKAGE__ . q{::} . join q{}, map {ucfirst} split /_/msx, $KINDS[$i];
}
## no critic (TestingAndDebugging::ProhibitNoStrict) -- subclasses and accessors come from lists
no strict 'refs';
@{ $_ . '::ISA' } = (__PACKAGE__) for values %CLASS_OF_KIND, __PACKAGE__ . '::LibraryNotFound';
for my $name (qw(status kind kind_name field reason position set), @NUMBERS) {
    *{ __PACKAGE__ . q{::} . $name } = sub { return $_[0]{$name} };
}
use strict 'refs';

sub new {
    my ( $class, %args ) = @_;
    my $status = $args{status} // 0;
    my $kind   = $status % $BYTE;
    my $set    = $args{set} // 0;
    my $self   = { %args, status => $status, kind => $kind, set => $set };
    $self->{kind_name} = $kind ? ( $KINDS[ $kind - 1 ] // 'unknown' ) : undef;
    $self->{position}  = $status >= $BYTE ? int( $status / $BYTE ) - 1 : undef;
    for my $i ( 0 .. $#NUMBERS ) { $self->{ $NUMBERS[$i] } = ( $set >> $i ) & 1 ? $args{ $NUMBERS[$i] } : undef }
    $class = $CLASS_OF_KIND{$kind} if $class eq __PACKAGE__ && $CLASS_OF_KIND{$kind};
    return bless $self, $class;
}

sub throw { my ( $class, %args ) = @_; die $class->new(%args) }

sub message {
    my ($self) = @_;
    return $self->{message} // join ': ', grep { defined && length } @{$self}{qw(kind_name field reason)};
}

1;

__END__

=head1 NAME

Math::RiceMath::Ode::Error - exception classes of Math::RiceMath::Ode

=head1 DESCRIPTION

The base class has the accessors C<status>, C<kind>, C<kind_name>, C<field>, C<reason>,
C<position> (the zero-based C argument, or undef), C<set> and the number fields C<expected>,
C<found>, C<index>, C<expected_value>, C<found_value>; a number field is undef unless C<set>
marks it. The object stringifies to its message. C<throw> picks the subclass of the kind
(InvalidInput, StepSizeTooSmall, TooManySteps, NonFiniteValue, SingularMatrix, NullPointer,
Panic, UnknownError); C<LibraryNotFound> means the C library is missing.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
