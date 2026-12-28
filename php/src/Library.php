<?php

declare(strict_types=1);

namespace RiceMath\Solar;

/** Finds and loads the C library. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** The name of the scope that a preload script gives to the declarations. */
    public const SCOPE = 'ricemath_solar';

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_solar_capi.dylib',
            'Windows' => 'ricemath_solar_capi.dll',
            default => 'libricemath_solar_capi.so',
        };
    }

    /**
     * Return the places to try, in order: the variable RICEMATH_SOLAR_LIB, the folder php/lib/ of
     * this package, then the search of the system.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_SOLAR_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();

        return $list;
    }

    /** Load the C library now. The exception names each place that was tried. */
    public static function open(): \FFI
    {
        $code = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            $bare = !str_contains($path, DIRECTORY_SEPARATOR);
            if (!$bare && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                return \FFI::cdef($code, $path);
            } catch (\FFI\Exception $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw new SolarException(
            ErrorKind::LibraryNotLoaded,
            'LibraryNotLoaded: cannot load the C library; tried: ' . implode('; ', $tried),
            0,
            null,
            'RICEMATH_SOLAR_LIB',
            implode('; ', $tried),
        );
    }

    /** Return the FFI object. It loads the library the first time. */
    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            self::$ffi = ini_get('ffi.enable') === 'preload' ? \FFI::scope(self::SCOPE) : self::open();
        }

        return self::$ffi;
    }

    /** Forget the loaded library, so that the next call loads it again (for tests). */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /**
     * Make a C array from a PHP array of numbers.
     *
     * @param 'double'|'float' $type
     * @param array<int|float> $values
     */
    public static function array(string $type, array $values): \FFI\CData
    {
        $array = self::ffi()->new($type . '[' . max(1, count($values)) . ']');
        $i = 0;
        foreach ($values as $value) {
            $array[$i++] = (float) $value;
        }

        return $array;
    }
}
