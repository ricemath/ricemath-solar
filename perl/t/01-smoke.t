package main;

use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Solar ();
use Math::RiceMath::Solar::FFI;

my $releases = 'https://github.com/ricemath/ricemath-solar/releases';

# Given each platform, when names are asked, then the filename matches the platform.
is( [ Math::RiceMath::Solar::FFI::library_names('MSWin32') ],
    [qw(ricemath_solar_capi.dll libricemath_solar_capi.dll)],
    'Windows names'
);
is( [ Math::RiceMath::Solar::FFI::library_names('darwin') ],
    ['libricemath_solar_capi.dylib'],
    'macOS name'
);
is( [ Math::RiceMath::Solar::FFI::library_names('linux') ],
    ['libricemath_solar_capi.so'],
    'Linux name'
);

# Given a missing RICEMATH_SOLAR_LIB path, when discovery runs, then it throws LibraryNotFound.
{
    local $ENV{RICEMATH_SOLAR_LIB} = '/nonexistent/path/libricemath_solar_capi.so';
    my $error = dies { Math::RiceMath::Solar::FFI::find_library() };
    isa_ok( $error, ['Math::RiceMath::Solar::Error::LibraryNotFound'], 'error class' );
    like( "$error", qr/RICEMATH_SOLAR_LIB/xms, 'message names the variable' );
    like( "$error", qr/\Q$releases\E/xms,      'message names the releases URL' );
}

# Given a found library, when public functions run, then they return numbers.
my $path = eval { Math::RiceMath::Solar::FFI::find_library() };
if ( defined $path ) {
    ok( Math::RiceMath::Solar::relative_air_mass(30) > 1,               'relative_air_mass' );
    ok( Math::RiceMath::Solar::haurwitz_ghi(30) > 0,                    'haurwitz_ghi' );
    ok( Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 ) > 2_000_000, 'julian_day' );
}
else {
    diag('No native library found; live FFI calls skipped.');
}
done_testing;
1;
