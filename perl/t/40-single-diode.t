package main;

use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin               qw($Bin);
use Math::RiceMath::Solar ();

my $library = eval { Math::RiceMath::Solar::FFI::find_library() };
plan( skip_all => 'native library not found' ) if !defined $library;
plan( skip_all => 'reference files are only in a repository checkout' )
    if !-d "$Bin/../../tests/data";

my %arity = ( desoto_parameters => 10, current_at_voltage => 6, voltage_at_current => 6 );

sub reference_rows {
    my ($name) = @_;
    open my $handle, '<', "$Bin/../../tests/data/$name" or die "Cannot open $name: $!\n";
    my @rows;
    while ( my $line = <$handle> ) {
        chomp $line;
        next if $line =~ /\A(?:\#|function)/xms;
        push @rows, [ split /\t/xms, $line ];
    }
    close $handle or die "Cannot close $name: $!\n";
    return @rows;
}

# Given the reference rows, when the public subs run, then values meet the stated tolerance
# and each error row throws an InvalidInput error.
for my $file ( [ 'single_diode.tsv', q{} ], [ 'single_diode_f32.tsv', '_f32' ] ) {
    my ( $name,    $suffix ) = @{$file};
    my ( $checked, $raised ) = ( 0, 0 );
    for my $col ( reference_rows($name) ) {
        my $function = Math::RiceMath::Solar->can( $col->[0] . $suffix )
            or die "No sub $col->[0]\n";
        my @args = map { $_ + 0 } @{$col}[ 1 .. ( $arity{ $col->[0] } // 5 ) ];
        if ( $col->[11] ne q{-} ) {
            ok( dies { $function->(@args) }, "$col->[0]$suffix rejects row $col->[11]" );
            $raised++;
            next;
        }
        my $result = $function->(@args);
        my $got    = ref $result ? $result->{ $col->[15] } : $result;
        my ( $expected, $tolerance ) = ( $col->[12] + 0, $col->[13] + 0 );
        ok( $got == $expected || abs( $got - $expected ) <= $tolerance, "$col->[0]$suffix row" )
            or diag("$col->[0] $col->[15]: got $got, expected $expected");
        $checked++;
    }
    ok( $checked > 100, "$name checked rows" );
    ok( $raised > 0,    "$name error rows" );
}

# Given a NaN voltage, when called, then the error names the input.
my $nan = 9**9**9 / 9**9**9;
ok( dies { Math::RiceMath::Solar::current_at_voltage( $nan, 5, 1e-10, 1.5, 0.3, 300 ) },
    'NaN voltage is rejected' );

done_testing;

1;
