use strict;
use warnings;

use English qw( -no_match_vars );
use File::Find qw(find);
use File::Spec;
use FindBin qw($Bin);
use Test2::V0;

my $dist = File::Spec->catdir( $Bin, q{..} );

# Given the distribution, when loaded, then its namespace is available.
require Math::RiceMath::Ode;
ok( Math::RiceMath::Ode->can('VERSION'), 'module loads' );

# Given MANIFEST, when compared with disk, then both sets of files agree.
open my $manifest_fh, '<', File::Spec->catfile( $dist, 'MANIFEST' )
    or die "Cannot read MANIFEST: $OS_ERROR";
my @manifest = <$manifest_fh>;
close $manifest_fh or die "Cannot close MANIFEST: $OS_ERROR";
chomp @manifest;
my @files;
find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            push @files, File::Spec->abs2rel( $File::Find::name, $dist );
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "$file exists" );
}

# Given Cargo.toml, when reading its package version, then Perl has the same version.
open my $cargo_fh, '<', File::Spec->catfile( $dist, q{..}, 'Cargo.toml' )
    or die "Cannot read Cargo.toml: $OS_ERROR";
my $cargo = do { local $INPUT_RECORD_SEPARATOR; <$cargo_fh> };
close $cargo_fh or die "Cannot close Cargo.toml: $OS_ERROR";
my ($version) = $cargo =~ /^version\s*=\s*"([^"]+)"/msx;
ok( defined $version, 'Cargo package version exists' );
is( $Math::RiceMath::Ode::VERSION, $version, 'Perl version equals Cargo version' );
is( \@Math::RiceMath::Ode::EXPORT_OK, [], 'initial export list is empty' );

done_testing;
