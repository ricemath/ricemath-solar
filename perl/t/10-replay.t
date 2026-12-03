package main;

use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay ();

# Given the native results, when public Perl subs replay them, then all rows agree.
my $results = $ENV{RICEMATH_SOLAR_RESULTS}
    // die "RICEMATH_SOLAR_RESULTS must name the native fixture results file\n";
my $report = Replay::replay($results);
note($_) for @{ $report->{examples} };
note("Perl replay: $report->{count} rows, $report->{differences} differences");
is( $report->{differences}, 0, 'every R line has equal status, result bits and detail field' );

# Given the file, when counted, then END and the complete function table agree.
is( $report->{count}, $report->{end},           'R count equals END' );
is( $report->{seen},  Replay::function_names(), 'every function has a line' );
done_testing;
1;
