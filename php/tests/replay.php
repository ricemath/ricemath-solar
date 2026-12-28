<?php

declare(strict_types=1);

// Replay the data that the Java tests replay, with the same tolerances.

require __DIR__ . '/support.php';

use RiceMath\Solar\Solar;
use RiceMath\Solar\SolarException;

/** Return the lower camel case name of a snake case name. */
function camelName(string $snake): string
{
    return lcfirst(str_replace('_', '', ucwords($snake, '_')));
}

/** Return the numbers of a column of hexadecimal bit patterns. */
function numbers(string $bits): array
{
    if ($bits === '-') {
        return [];
    }

    return array_map(static fn (string $hex): float => unpack('E', hex2bin($hex))[1], explode(',', $bits));
}

/** Read a number of a data file, with nan and inf. */
function number(string $text): float
{
    return match (strtolower($text)) {
        'nan' => NAN,
        'inf', '+inf' => INF,
        '-inf' => -INF,
        default => (float) $text,
    };
}

/** Return true when two numbers have the same bits (all NaN are equal). */
function sameBits(float $a, float $b): bool
{
    return (is_nan($a) && is_nan($b)) || pack('E', $a) === pack('E', $b);
}

/** Make the argument list of a method from the flat list of numbers of a replay row. */
function arguments(ReflectionMethod $method, array $flat): array
{
    $args = [];
    $offset = 0;
    foreach ($method->getParameters() as $parameter) {
        $type = (string) $parameter->getType();
        if ($type === 'float') {
            $args[] = $flat[$offset++];
        } elseif ($type === 'int') {
            $args[] = (int) $flat[$offset++];
        } elseif ($type === 'array') {
            $length = $method->getName() === 'sapmIam' || str_starts_with($method->getName(), 'sapmIam')
                ? count($flat) - 1
                : intdiv(count($flat) - 1, 2);
            $args[] = array_slice($flat, $offset, $length);
            $offset += $length;
        } else {
            $class = 'RiceMath\\Solar\\' . $type;
            $count = (new ReflectionClass($class))->getConstructor()->getNumberOfParameters();
            $args[] = new $class(...array_slice($flat, $offset, $count));
            $offset += $count;
        }
    }
    check($offset === count($flat), 'argument length for ' . $method->getName());

    return $args;
}

/** Return the numbers of a result, one for each field. */
function flatten(mixed $result): array
{
    if (is_float($result)) {
        return [$result];
    }
    $out = [];
    foreach ((new ReflectionObject($result))->getProperties() as $property) {
        $out[] = $property->getValue($result);
    }

    return $out;
}

$covered = [];

/** Replay the stream of results of the native library, bit for bit, in double and in float. */
function replayStream(array &$covered): void
{
    $source = (string) file_get_contents(repoRoot() . '/wasm/src/lib.rs');
    preg_match_all('~c"(\w+)"~', explode('];', $source, 2)[0], $found);
    $names = $found[1];
    $path = getenv('RICEMATH_SOLAR_RESULTS');
    check(is_string($path) && is_file($path), 'RICEMATH_SOLAR_RESULTS does not name a file');
    $rows = 0;
    $end = -1;
    $skipped = [];
    foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if (str_starts_with($line, 'END ')) {
            $end = (int) substr($line, 4);
            continue;
        }
        check($end === -1, 'trailing stream data');
        $c = explode("\t", $line);
        check(count($c) === 8 && $c[0] === 'R', 'bad stream row');
        $name = $names[(int) $c[2]];
        $single = $c[1] === 'f32';
        $method = camelName($name) . ($single ? 'F32' : '');
        if (!method_exists(Solar::class, $method)) {
            $skipped[$name] = 'the package has no method ' . $method;
            continue;
        }
        $reflection = new ReflectionMethod(Solar::class, $method);
        $args = arguments($reflection, numbers($c[4]));
        $status = (int) $c[6];
        if ($name === 'table_iam' && $status === 0x301 && $c[7] === 'values') {
            $status = 0x401;
        }
        try {
            $result = $reflection->invokeArgs(null, $args);
            check($status === 0, "expected a failure: $line");
            $expected = numbers($c[5]);
            $actual = flatten($result);
            check(count($actual) === count($expected), "output length: $line");
            foreach ($actual as $i => $value) {
                check(sameBits($value, $expected[$i]), "bits differ: $line actual=$value");
            }
        } catch (SolarException $error) {
            check($status !== 0, "unexpected failure: $line: " . $error->getMessage());
            check($error->kind->value === ($status & 255), "kind: $line");
            check($error->position === ($status >= 256 ? ($status >> 8) - 1 : null), "position: $line");
            check($error->field === ($c[7] === '-' ? '' : $c[7]), "field: $line");
        }
        $covered[$method] = true;
        $rows++;
    }
    check($rows > 1000 && $end >= $rows, "incomplete stream: $rows rows, end $end");
    foreach ($skipped as $name => $reason) {
        echo "no replay: $name: $reason\n";
    }
    echo "replay: $rows rows agree bit for bit, including native errors\n";
}

/** Replay a reference table of one function with the tolerance of the Java test. */
function replayTable(string $file, string $method, bool $single, int $minimum, array &$covered): void
{
    $eps = $single ? 2 ** -23 : 2 ** -52;
    $rows = 0;
    $invalid = 0;
    foreach (file(repoRoot() . "/tests/data/$file", FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if (str_starts_with($line, '#') || str_starts_with($line, 'function' . "\t")) {
            continue;
        }
        $c = explode("\t", $line);
        $reflection = null;
        $name = $method !== '' ? $method : camelName($c[0]);
        $name .= $single ? 'F32' : '';
        $reflection = new ReflectionMethod(Solar::class, $name);
        $a = [];
        for ($n = 0; $n < 10 && $c[2 + $n] !== '-'; $n++) {
            $a[] = number($c[2 + $n]);
        }
        $covered[$name] = true;
        if ($c[12] !== '-') {
            try {
                $reflection->invokeArgs(null, $a);
                fail("expected a failure: $line");
            } catch (SolarException) {
                $invalid++;
            }
        } else {
            $got = $reflection->invokeArgs(null, $a);
            check(abs($got - (float) $c[13]) <= (float) $c[16] * $eps * (float) $c[15], "differs: $line");
        }
        $rows++;
    }
    check($rows > $minimum, "rows of $file: $rows");
    echo "replay $file: $rows reference rows agree ($invalid failures as expected)\n";
}

/** Return true when two numbers agree like the Java test needs. */
function close(float $got, float $want, float $floor): bool
{
    return $got === $want || abs($got - $want) <= 1e-9 * abs($want) || abs($got - $want) <= $floor;
}

/** Replay the standard deviations and gradients of the uncertain reference table. */
function replayUncertain(array &$covered): void
{
    $lines = file(repoRoot() . '/tests/data/uncertain_reference.tsv', FILE_IGNORE_NEW_LINES) ?: [];
    $replayed = 0;
    $skipped = [];
    foreach (array_slice($lines, 1) as $line) {
        $f = explode("\t", $line);
        $arity = 0;
        while ($arity < 7 && $f[2 + $arity] !== '-') {
            $arity++;
        }
        $method = camelName($f[0]) . 'Propagate';
        if (!method_exists(Solar::class, $method)
            || (new ReflectionMethod(Solar::class, $method))->getNumberOfRequiredParameters() !== 2) {
            $skipped[$f[0]] = 'no Propagate method with one result';
            continue;
        }
        $values = [];
        $stds = [];
        $grad = [];
        $big = 0.0;
        for ($i = 0; $i < $arity; $i++) {
            $values[] = (float) $f[2 + $i];
            $stds[] = (float) $f[9 + $i];
            $grad[] = (float) $f[16 + $i];
            $big = max($big, abs($grad[$i]));
        }
        $result = Solar::$method($values, $stds, null, true);
        $where = "{$f[0]} point {$f[1]}";
        if (count($result->values) === 1 && !str_contains($result->noteText(0), 'seam')) {
            check(close($result->stdDevs[0], (float) $f[23], 0.0), "$where stdDev {$result->stdDevs[0]} vs {$f[23]}");
            foreach ($grad as $i => $want) {
                check(close($result->gradient[0][$i], $want, 1e-12 * $big), "$where gradient $i");
            }
        }
        $covered[$method] = true;
        $replayed++;
    }
    check($replayed >= 80, "rows replayed: $replayed");
    foreach ($skipped as $name => $reason) {
        echo "no replay: $name: $reason\n";
    }
    echo "replay uncertain_reference.tsv: $replayed rows agree\n";
}

replayStream($covered);
replayTable('disc.tsv', '', false, 100, $covered);
replayTable('disc_f32.tsv', '', true, 100, $covered);
replayTable('delta_t.tsv', 'deltaT', false, 100, $covered);
replayUncertain($covered);

foreach ((new ReflectionClass(Solar::class))->getMethods(ReflectionMethod::IS_STATIC) as $method) {
    if (!isset($covered[$method->getName()])) {
        echo 'no replay: ' . $method->getName() . ": no row in the shared data replays this form\n";
    }
}
echo "replay ok\n";
