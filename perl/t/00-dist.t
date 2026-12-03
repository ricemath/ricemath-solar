package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp       qw(croak);
use File::Find qw(find);
use FindBin    qw($Bin);

my $dist = "$Bin/..";
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $path = $File::Find::name;
            $path =~ s{\A\Q$dist\E/}{}xms;
            push @files, $path;
        },
    },
    $dist,
);

ok( -f "$dist/MANIFEST", 'MANIFEST exists' );
if ( -f "$dist/MANIFEST" ) {
    open my $manifest, '<', "$dist/MANIFEST" or croak "Cannot read MANIFEST: $!";
    my @manifest = <$manifest>;
    close $manifest or croak "Cannot close MANIFEST: $!";
    chomp @manifest;
    is( [ sort @manifest ], [ sort @files ],
        'MANIFEST lists every distribution file exactly once' );
    for my $file (@manifest) {
        ok( -f "$dist/$file", "MANIFEST entry exists: $file" );
    }
}

ok( lives { require Math::RiceMath::Solar; }, 'module loads' );
open my $cargo, '<', "$dist/../Cargo.toml" or croak "Cannot read Cargo.toml: $!";
my $version;
while ( my $line = <$cargo> ) {
    if ( $line =~ /\Aversion\s*=\s*"([^"]+)"/xms ) {
        $version = $1;
        last;
    }
}
close $cargo or croak "Cannot close Cargo.toml: $!";
ok( defined $version, 'Cargo.toml declares a version' );
is( $Math::RiceMath::Solar::VERSION, $version, 'Perl and Cargo versions agree' );

done_testing;

1;
