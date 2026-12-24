package main;

use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Solar ();

my $library = eval { Math::RiceMath::Solar::FFI::find_library() };
plan( skip_all => 'native library not found' ) if !defined $library;

my @plain = ( 800, 25, 2, -3.56, -0.075 );
my $f     = \&Math::RiceMath::Solar::sandia_module_temperature;

# Given plain numbers, when the call runs, then it returns a number, not a record.
my $nominal = $f->(@plain);
ok( !ref $nominal, 'plain call returns a plain number' );

# Given a record and exact numbers, when the call runs, then the nominal value is the plain one.
my $m = $f->( { value => 800, std_dev => 8 }, @plain[ 1 .. 4 ] );
is( $m->{value},                $nominal, 'nominal bits match the plain call' );
is( scalar @{ $m->{gradient} }, 5,        'one slope per input' );
ok( $m->{std_dev} > 0, 'a measured input gives a deviation' );

# Given only exact inputs, when the call runs, then std_dev is 0.
my $exact = $f->( { value => 800, std_dev => 0 }, @plain[ 1 .. 4 ] );
is( $exact->{std_dev}, 0, 'zero deviation is exact' );

# Given bad inputs, when the call runs, then the error names the reason.
like( dies { $f->( { value => 800, std_dev => -1 }, @plain[ 1 .. 4 ] ) },
    qr/std_dev/xms, 'a negative deviation names std_dev' );
like( dies { $f->( bless( {}, 'Math::RiceMath::Uncertain' ), @plain[ 1 .. 4 ] ) },
    qr/correlation/xms, 'an Uncertain object is rejected for correlation loss' );

done_testing;

1;
