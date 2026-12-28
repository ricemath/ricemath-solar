<?php

declare(strict_types=1);

// The loader: the order of the places, the error that names them, and a working load.

require __DIR__ . '/support.php';

use RiceMath\Solar\ErrorKind;
use RiceMath\Solar\Library;
use RiceMath\Solar\Solar;
use RiceMath\Solar\SolarException;

$good = getenv('RICEMATH_SOLAR_LIB');
check(is_string($good) && is_file($good), 'RICEMATH_SOLAR_LIB must name the built C library for this test');

// Given a variable, when the places are listed, then it is first, then php/lib/, then the system search.
putenv('RICEMATH_SOLAR_LIB=/nonexistent/place/libricemath_solar_capi.so');
$places = Library::candidates();
check(count($places) === 3, 'three places');
check($places[0] === '/nonexistent/place/libricemath_solar_capi.so', 'the variable is first');
check(str_ends_with($places[1], 'php/lib/' . Library::fileName()), 'php/lib is second: ' . $places[1]);
check($places[2] === Library::fileName(), 'the system search is last');

// Given no variable, when the places are listed, then php/lib/ is first.
putenv('RICEMATH_SOLAR_LIB');
check(count(Library::candidates()) === 2, 'two places with no variable');

// Given no library anywhere, when it is loaded, then the exception names each place that was tried.
putenv('RICEMATH_SOLAR_LIB=/nonexistent/place/libricemath_solar_capi.so');
Library::reset();
try {
    Library::open();
    echo "the system search found a C library; the failure check is skipped\n";
} catch (SolarException $error) {
    check($error->kind === ErrorKind::LibraryNotLoaded, 'kind LibraryNotLoaded');
    foreach ($places as $place) {
        check(str_contains($error->getMessage(), $place), "the message names $place");
    }
}

// Given the right variable, when a function runs, then the library loads and works.
putenv('RICEMATH_SOLAR_LIB=' . $good);
Library::reset();
check(abs(Solar::julianDay(2000, 1, 1.5) - 2451545.0) < 1e-9, 'julianDay after loading');
echo "loader ok\n";
