<?php

declare(strict_types=1);

// Errors: the kind and the fields of the error detail, notes, and no deprecated call.

require __DIR__ . '/support.php';

use RiceMath\Solar\ErrorKind;
use RiceMath\Solar\Measured;
use RiceMath\Solar\Panel;
use RiceMath\Solar\ClearSky;
use RiceMath\Solar\Site;
use RiceMath\Solar\Solar;
use RiceMath\Solar\SolarException;

// Given a zenith that is out of range, when the function runs, then it throws InvalidInput that names zenith.
try {
    Solar::relativeAirMass(-1.0);
    fail('relativeAirMass(-1.0) did not fail');
} catch (SolarException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'kind');
    check($error->field === 'zenith', 'field: ' . $error->field);
    check($error->position === 0, 'position');
    check($error->reason !== '', 'reason');
    check($error->status === 1 + 256, 'status ' . $error->status);
    check(str_contains($error->getMessage(), 'InvalidInput'), 'message');
}

// Given steps 10, when panelEnergyDay runs, then the error names steps and has no stale numbers.
$site = new Site(40.0, -105.0, 1600.0, 835.0, 15.0, 0.5667);
$panel = new Panel(30.0, 180.0, 1.6, 0.2);
$sky = new ClearSky(3.0, 0.2, 1361.0, 69.0);
try {
    Solar::panelEnergyDay(2026, 6, 21, -7.0, $site, $panel, $sky, 10);
    fail('steps 10 did not fail');
} catch (SolarException $error) {
    check($error->field === 'steps', 'error names steps: ' . $error->field);
    check($error->expected === null || is_int($error->expected), 'expected is an int or null');
}

// Given a wrong array length, when Propagate runs, then PHP throws BadArgument and no C call is made.
try {
    Solar::relativeAirMassPropagate([30.0, 1.0], [0.5]);
    fail('wrong length did not fail');
} catch (SolarException $error) {
    check($error->kind === ErrorKind::BadArgument && $error->field === 'values', 'BadArgument');
}

// Given a negative standard deviation, when a Measured call runs, then the error names std_dev.
try {
    Solar::relativeAirMassMeasured(new Measured(30.0, -1.0));
    fail('negative standard deviation did not fail');
} catch (SolarException $error) {
    check($error->kind === ErrorKind::InvalidInput && str_contains($error->field, 'std_dev'), 'std_dev: ' . $error->field);
}

// Given the status codes, when the C library names them, then the names agree with the enum.
check(Solar::errorKind(1 + 256) === 1, 'errorKind');
check(is_string(Solar::errorKindName(1)) && Solar::errorKindName(1) !== '', 'errorKindName');
check(Solar::version() !== '', 'version');
check(Solar::noteText(1) !== '' && Solar::noteText(2) !== '', 'noteText');

// Given a Measured result with no note, when the note is read, then it is 0 and its text is empty.
$result = Solar::relativeAirMassMeasured(new Measured(30.0, 0.5));
check($result->note === 0 && $result->noteText() === '' && $result->stdDev > 0.0, 'measured result');
// Given an input near the edge of its range, the note is near_limit (1).
$edge = Solar::relativeAirMassMeasured(new Measured(89.9, 0.5));
check($edge->note !== 0 && $edge->noteText() !== '', 'near-limit note: ' . $edge->note);

// Given the source of the package, when it is read, then it has no deprecated static FFI call.
foreach (glob(repoRoot() . '/php/src/*.php') ?: [] as $path) {
    $text = (string) file_get_contents($path);
    check(preg_match('~\\\\?FFI::(new|cast|type)\(~', $text) === 0, 'deprecated static FFI call in ' . basename($path));
}

echo "errors ok\n";
