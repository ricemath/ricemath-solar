package main;

use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin    qw($Bin);
use IPC::Open3 qw(open3);
use Symbol     qw(gensym);
use Carp       qw(croak);
use lib "$Bin/lib";
use Replay ();

# Given the native results, when public Perl subs replay them, then all rows agree.
my $results = $ENV{RICEMATH_SOLAR_RESULTS}
    // die "RICEMATH_SOLAR_RESULTS must name the native fixture results file\n";

# Given no results variable, when this test starts, then it fails and names the variable.
{
    local $ENV{RICEMATH_SOLAR_RESULTS} = undef;
    delete $ENV{RICEMATH_SOLAR_RESULTS};
    my $error  = gensym;
    my $pid    = open3( undef, my $output, $error, $^X, "-I$Bin/../lib", __FILE__ );
    my @output = <$output>;
    close $output or croak "Cannot close child output: $!";
    my @error = <$error>;
    close $error or croak "Cannot close child error: $!";
    waitpid $pid, 0;
    isnt( $?, 0, 'unset RICEMATH_SOLAR_RESULTS fails' );
    like( join( q{}, @error ), qr/RICEMATH_SOLAR_RESULTS/xms, 'failure names variable' );
}
my $report = Replay::replay($results);
note($_) for @{ $report->{examples} };
note("Perl replay: $report->{count} rows, $report->{differences} differences");
is( $report->{differences}, 0, 'every R line has equal status, result bits and detail field' );

# Given the file, when counted, then END and the complete function table agree.
is( $report->{count}, $report->{end},           'R count equals END' );
is( $report->{seen},  Replay::function_names(), 'every function has a line' );
done_testing;
1;
