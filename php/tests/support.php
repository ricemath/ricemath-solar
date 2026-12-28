<?php

declare(strict_types=1);

// Small helpers for the test programs. A warning or a deprecation notice is a failure.

error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $level, $file, $line);
});

require_once dirname(__DIR__) . '/src/autoload.php';

/** Stop the test program with exit code 1 and a message. */
function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

/** Fail with the message when the condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fail($message);
    }
}

/** Return the root folder of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** Return the names of the C functions of the headers, without the prefix. */
function headerFunctions(): array
{
    $names = [];
    foreach (glob(repoRoot() . '/capi/include/*.h') ?: [] as $path) {
        $text = preg_replace('~/\*.*?\*/~s', '', (string) file_get_contents($path));
        preg_match_all('~\brm_solar_(\w+)\(~', (string) $text, $found);
        $names = array_merge($names, $found[1]);
    }

    return array_values(array_unique($names));
}
