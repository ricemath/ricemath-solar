package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Carp                  qw(croak);
use FindBin               qw($Bin);
use Math::RiceMath::Solar ();

# Given the last missing C entry points, when Perl loads, then each has a callable binding.
for my $name (qw(panel_energy_day function_id call_stats stats_merge)) {
    ok( Math::RiceMath::Solar->can($name), "$name is callable" );
}

# Given the generated closure grid, when a bulk call runs, then O bounds and row failures agree.
if ( -d "$Bin/../../tests/data" ) {
    open my $input, '<', "$Bin/../../tests/data/closure.tsv"
        or croak "Cannot read closure grid: $!";
    my @rows = map { [ split /\t/xms, $_ ] } grep {/\Aclosure_ghi\t/xms} <$input>;
    close $input or croak "Cannot close grid: $!";
    my @inputs;
    for my $k ( 1 .. 3 ) {
        push @inputs, [ map { $_->[$k] } @rows ];
    }
    my $result = Math::RiceMath::Solar::call_stats( 'closure_ghi', \@inputs, 100 );
    for my $i ( 0 .. $#rows ) {
        my $row = $rows[$i];
        if ( $row->[4] eq '-' ) {
            is( $result->{status}[$i], 0, "grid row $i succeeds" );
            ok( abs( $result->{values}[$i] - $row->[5] ) <= $row->[7] * 2**-52 * $row->[6],
                "grid row $i O bound" );
        }
        else {
            ok( $result->{status}[$i],                          "grid row $i fails" );
            ok( $result->{values}[$i] != $result->{values}[$i], "grid row $i is NaN" );
        }
    }
    my @first_chunk  = map { [ @{$_}[ 0 .. 2 ] ] } @inputs;
    my @second_chunk = map { [ @{$_}[ 3 .. $#rows ] ] } @inputs;
    my $a            = Math::RiceMath::Solar::call_stats( 'closure_ghi', \@first_chunk,  100 );
    my $b            = Math::RiceMath::Solar::call_stats( 'closure_ghi', \@second_chunk, 103 );
    my $merged       = Math::RiceMath::Solar::stats_merge( $a->{stats}, $b->{stats} );
    for my $field (qw(count failed min max min_row max_row)) {
        is( $merged->$field(), $result->{stats}->$field(), "merged $field" );
    }
    for my $field (qw(mean std_dev)) {
        ok( abs( $merged->$field() - $result->{stats}->$field() ) < 1e-10, "merged $field" );
    }
}

# Given broadcast, empty, and malformed input, when called, then results or errors are explicit.
my $broadcast = Math::RiceMath::Solar::call_stats( 'closure_ghi', [ [500], [100], [ 0, 60 ] ] );
is( $broadcast->{status}, [ 0, 0 ], 'broadcast values accepted' );
is( Math::RiceMath::Solar::call_stats( 'haurwitz_ghi', [ [] ] )->{stats}->count,
    0, 'empty summary' );
like( dies { Math::RiceMath::Solar::function_id('unknown') },
    qr/invalid_input/xms, 'unknown function' );
like(
    dies { Math::RiceMath::Solar::call_stats( 'closure_ghi', [ [1] ] ) },
    qr/each[ ]input/xms,
    'input count'
);
like(
    dies { Math::RiceMath::Solar::call_stats( 'closure_ghi', [ [ 1, 2 ], [ 1, 2, 3 ], [0] ] ) },
    qr/Input[ ]lengths/xms,
    'input lengths'
);
like( dies { Math::RiceMath::Solar::stats_merge( {}, {} ) }, qr/native[ ]summary/xms,
    'merge type' );

# Given native records, when the binding replays them, then every field transports unchanged.
if ( -e "$Bin/../../Cargo.toml" ) {
    open my $records, '-|', 'nice', '-n', '10', 'cargo', 'run', '--offline', '--locked', '-j', '2',
        '--quiet', '--manifest-path', "$Bin/../../Cargo.toml", '--example',
        'panel_energy_day_records'
        or croak "Cannot run panel record generator: $!";
    my @records = <$records>;
    ok( close $records, 'native record generator succeeds' );
    my @fields = qw(beam sky_diffuse ground_reflected plane_energy horizontal_energy
        peak_irradiance peak_hour sun_hours output_kwh has_peak_hour);
    my $count = 0;
    for my $line (@records) {
        my @hex  = split /\s+/xms, $line;
        my @v    = map { unpack 'd>', pack 'H*', $_ } @hex;
        my $site = {
            map {
                (qw(latitude longitude elevation pressure temperature atmospheric_refraction))
                    [$_] => $v[ $_ + 4 ]
            } 0 .. 5
        };
        my $panel = { map { (qw(tilt azimuth area_m2 efficiency))[$_] => $v[ $_ + 10 ] } 0 .. 3 };
        my $sky = { map { (qw(linke_turbidity albedo solar_constant delta_t))[$_] => $v[ $_ + 14 ] }
                0 .. 3 };
        my $day
            = Math::RiceMath::Solar::panel_energy_day( @v[ 0 .. 3 ], $site, $panel, $sky, $v[18] );
        for my $k ( 0 .. 9 ) {
            next if $k == 6 && !$day->{has_peak_hour};
            is( unpack( 'H*', pack 'd>', $day->{ $fields[$k] } ),
                $hex[ $k + 19 ],
                "panel $count $fields[$k] bits"
            );
        }
        $count++;
    }
    is( $count, 4, 'summer, winter, coarse steps, polar night' );
}
my $site = {
    latitude               => 48,
    longitude              => 11,
    elevation              => 500,
    pressure               => 954.6,
    temperature            => 12,
    atmospheric_refraction => 0.5667
};
my $panel = { tilt            => 30, azimuth => 180, area_m2        => 10,   efficiency => 0.2 };
my $sky   = { linke_turbidity => 3,  albedo  => 0.2, solar_constant => 1361, delta_t    => 69.2 };
like( dies { Math::RiceMath::Solar::panel_energy_day( 2026, 2, 30, 1, $site, $panel, $sky, 24 ) },
    qr/day/xms, 'invalid date reaches native detail' );
for my $steps ( 24.5, 'NaN', 'Inf', -1, 2**32 ) {
    like(
        dies {
            Math::RiceMath::Solar::panel_energy_day( 2026, 6, 21, 1, $site, $panel, $sky, $steps )
        },
        qr/steps/xms,
        'integer steps checked before FFI conversion'
    );
}
like(
    dies { Math::RiceMath::Solar::call_stats( 'haurwitz_ghi', [ [30] ], '18446744073709551616' ) },
    qr/first[ ]row/xms,
    'row offset cannot wrap uint64'
);
done_testing;
1;
