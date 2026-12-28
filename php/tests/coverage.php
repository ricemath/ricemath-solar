<?php

declare(strict_types=1);

// Each C function of the headers needs a call in the package, or a line in php/not-in-this-package.tsv.

require __DIR__ . '/support.php';

/**
 * Return the names that have no call in the source and no line in the list.
 *
 * @param list<string> $names
 * @param list<string> $listed
 * @return list<string>
 */
function uncovered(array $names, string $source, array $listed): array
{
    $missing = [];
    foreach ($names as $name) {
        $called = str_contains($source, '->rm_solar_' . $name . '(')
            || str_contains($source, "'rm_solar_" . $name . "'");
        if (!$called && !in_array($name, $listed, true)) {
            $missing[] = $name;
        }
    }

    return $missing;
}

$names = headerFunctions();
check($names !== [], 'the headers in capi/include name no function');

$source = '';
foreach (['Solar', 'Bulk', 'Propagate'] as $file) {
    $source .= (string) file_get_contents(repoRoot() . "/php/src/$file.php");
}
$listed = [];
$reasons = [];
$tsv = repoRoot() . '/php/not-in-this-package.tsv';
foreach (is_file($tsv) ? (file($tsv, FILE_IGNORE_NEW_LINES) ?: []) : [] as $line) {
    if ($line === '') {
        continue;
    }
    $parts = explode("\t", $line);
    check(count($parts) === 2 && $parts[1] !== '', "bad line in not-in-this-package.tsv: $line");
    check(in_array($parts[0], $names, true), "not-in-this-package.tsv names no function of the headers: {$parts[0]}");
    $listed[] = $parts[0];
    $reasons[$parts[0]] = $parts[1];
}

// Given a function with no call and no line, the check names it.
$probe = uncovered([...$names, 'no_such_function_probe'], $source, $listed);
check($probe === ['no_such_function_probe'], 'the check does not find a function with no call: ' . implode(',', $probe));

$missing = uncovered($names, $source, $listed);
check($missing === [], 'C functions with no PHP call and no line in not-in-this-package.tsv: ' . implode(', ', $missing));

foreach ($reasons as $name => $reason) {
    echo "not in this package: rm_solar_$name: $reason\n";
}
printf("coverage ok: %d C functions, %d without a PHP call\n", count($names), count($listed));
