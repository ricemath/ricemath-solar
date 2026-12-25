package main;

use 5.020;
use strict;
use warnings;
use Test2::V0;
use Carp    qw(croak);
use FindBin qw($Bin);

plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";
use Math::RiceMath::Solar ();

sub read_lines {
    my ($path) = @_;
    open my $in, '<', $path or croak "Cannot read $path: $!";
    my @lines = <$in>;
    close $in or croak "Cannot close $path: $!";
    chomp @lines;
    return @lines;
}

# Given the DISC reference files, when each row is called, then it agrees within the row tolerance.
for my $file (qw(disc.tsv disc_f32.tsv)) {
    my $single = $file =~ /_f32/xms;
    my $eps    = $single ? 2**-23 : 2**-52;
    my $suffix = $single ? '_f32' : q{};
    my @lines  = read_lines("$Bin/../../tests/data/$file");
    my ( $rows, $invalid, $bad ) = ( 0, 0, 0 );
    for my $line (@lines) {
        next if $line =~ /\A\#/xms || $line =~ /\Afunction\t/xms;
        my @c    = split /\t/xms, $line;
        my @args = grep { $_ ne q{-} } @c[ 2 .. 11 ];
        my $call = Math::RiceMath::Solar->can( $c[0] . $suffix ) or croak "No sub $c[0]";
        $rows++;
        if ( $c[12] ne q{-} ) {
            $invalid++;
            $bad++ if !dies { $call->(@args) };
        }
        else {
            my $got = $call->(@args);
            $bad++ if abs( $got - $c[13] ) > $c[16] * $eps * $c[15];
        }
    }
    ok( $rows > 100 && $invalid > 0, "$file has rows and invalid rows" );
    is( $bad, 0, "$file: every row agrees" );
}

# Given a zenith of 90 degrees, when disc runs, then it throws InvalidInput.
my $error = dies { Math::RiceMath::Solar::disc( 500, 90, 1361, 1 ) };
isa_ok( $error, ['Math::RiceMath::Solar::Error::InvalidInput'], 'invalid zenith' );
done_testing;
1;
