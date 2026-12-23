package main;

use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin               qw($Bin);
use Carp                  qw(croak);
use Math::RiceMath::Solar ();

# Given generated values, when delta-T is called, then independent O/X bounds agree.
open my $input, '<', "$Bin/../../tests/data/delta_t.tsv" or croak "Cannot read delta-T data: $!";
my $rows = 0;
while ( my $line = <$input> ) {
    next if $line =~ /\A(?:[#]|function)/xms;
    my @c = split /\t/xms, $line;
    next if $c[12] ne '-';
    my $actual = Math::RiceMath::Solar::delta_t( $c[2] );
    my $bound  = $c[16] * 2**-52 * $c[15];
    ok( abs( $actual - $c[13] ) <= $bound,                          "delta_t O: $c[2]" );
    ok( abs( $actual - $c[17] ) <= $bound + abs( $c[17] - $c[13] ), "delta_t X: $c[2]" );
    $rows++;
}
close $input or croak "Cannot close delta-T data: $!";
ok( $rows > 100, 'reference grid covered' );

# Given the Rust f32 test's years, when called, then the same rounding bound holds.
for my $year ( -1000, 0, 1700, 1950.5, 2000, 2024.5, 2100, 3000 ) {
    my $expected = Math::RiceMath::Solar::delta_t($year);
    my $actual   = Math::RiceMath::Solar::delta_t_f32($year);
    ok( abs( $actual - $expected ) <= 1e-4 * ( 1 + abs $expected ), "f32: $year" );
}

# Given invalid years, when either precision runs, then status and field identify year.
for my $call ( \&Math::RiceMath::Solar::delta_t, \&Math::RiceMath::Solar::delta_t_f32 ) {
    for my $year ( -2001, 6001, 'NaN', 'Inf', '-Inf' ) {
        my $error = dies { $call->($year) };
        isa_ok( $error, ['Math::RiceMath::Solar::Error::InvalidInput'] );
        is( $error->status, 257,    'invalid first argument' );
        is( $error->field,  'year', 'invalid year' );
    }
}
is( sprintf( '%.2f', Math::RiceMath::Solar::delta_t(2000.0) ), '63.86', 'documented output' );
done_testing;
1;
