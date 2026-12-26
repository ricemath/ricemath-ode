package main;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin             qw($Bin);
use Math::RiceMath::Ode ();
require Test2::V0;
Test2::V0->import;

# Reads the C header and fails when a C function is not in Perl.
my $header
    = File::Spec->catfile( $Bin, ( File::Spec->updir ) x 2, 'capi', 'include', 'ricemath_ode.h' );
plan( skip_all => 'repository checkout required (capi/include/ricemath_ode.h)' ) if !-e $header;
open my $fh, '<', $header or croak "Cannot read $header: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh or croak "Cannot close $header: $!";

# C functions that Perl does not offer, each with its reason.
my %not_offered = (
    radau5_tableau   => 'constants of the method; read them from the C library',
    radau5_observe   => 'per-step callback with native stage arrays',
    bdf_observe      => 'per-step callback with native history arrays',
    dae_observe      => 'per-step callback with native history arrays',
    default_options  => 'the defaults are built into the options hash of each call',
    validate_options => 'each solver call checks its options and throws the error',
    method_stages    => 'the method is given by name and the stage count is not needed',
    error_kind       => 'the exception object of Math::RiceMath::Ode::Error holds the kind',
    error_kind_name  => 'the exception object of Math::RiceMath::Ode::Error holds the kind name',
    version          => 'use $Math::RiceMath::Ode::VERSION',
);
my %have = map { $_ => 1 } @Math::RiceMath::Ode::EXPORT_OK;
my @missing;
my %seen;
for my $symbol ( $text =~ /\brm_ode_([a-z0-9_]+)\(/gmsx ) {
    ( my $base = $symbol ) =~ s/_f32\z//msx;
    next if $seen{$symbol}++ || exists $not_offered{$base};
    push @missing, $symbol if !$have{$symbol};
}
is( \@missing, [], 'each C function is in Perl or is a named exception' );
ok( length $not_offered{$_}, "exception $_ has a reason" ) for sort keys %not_offered;
done_testing();
1;
