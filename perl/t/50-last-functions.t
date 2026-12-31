package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Solar ();

# Given the last missing C entry points, when Perl loads, then each has a callable binding.
for my $name (qw(panel_energy_day function_id call_stats stats_merge)) {
    ok( Math::RiceMath::Solar->can($name), "$name is callable" );
}
done_testing;
1;
