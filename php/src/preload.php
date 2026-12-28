<?php

declare(strict_types=1);

// Preload script for a web server that runs with ffi.enable=preload.
// Set opcache.preload to the full path of this file. The variable RICEMATH_SOLAR_LIB must name the C library.

$library = getenv('RICEMATH_SOLAR_LIB');
if (!is_string($library) || $library === '') {
    throw new RuntimeException('RICEMATH_SOLAR_LIB is not set');
}
$header = "#define FFI_SCOPE \"ricemath_solar\"\n#define FFI_LIB \"" . $library . "\"\n"
    . (string) file_get_contents(__DIR__ . '/declarations.h');
$file = tempnam(sys_get_temp_dir(), 'ricemath_solar');
file_put_contents($file, $header);
FFI::load($file);
unlink($file);
