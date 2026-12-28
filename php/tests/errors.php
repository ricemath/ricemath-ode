<?php

declare(strict_types=1);

// Errors: the kind and the fields of the C error detail, callback errors, and the next call.
// Run: php -d ffi.enable=1 php/tests/errors.php

require __DIR__ . '/bootstrap.php';

use RiceMath\Ode\ErrorKind;
use RiceMath\Ode\Ode;
use RiceMath\Ode\OdeException;
use RiceMath\Ode\Options;

$decay = static function (float $t, array $y, array &$dy): void {
    $dy[0] = -$y[0];
};

try {
    Ode::validateOptions(new Options(-1.0, 1e-6, 0.0, INF, 100000));
    check(false, 'a negative rtol is accepted');
} catch (OdeException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind of a negative rtol');
    check($e->field === 'rtol', 'field of a negative rtol: ' . $e->field);
    check($e->reason !== '', 'reason is empty');
    check(($e->status & 255) === 1, 'low bits of the status');
}

// A work array that is too short names the input.
$y = [1.0];
$work = [0.0];
try {
    Ode::solve(Ode::DOPRI5, $decay, 0.0, 1.0, $y, 1, Ode::defaultOptions(), $work);
    check(false, 'a short work array is accepted');
} catch (OdeException $e) {
    check($e->kind === ErrorKind::InvalidInput && $e->field === 'work', 'short work: ' . $e->getMessage());
}
check($y === [1.0], 'the state changed after an error');

// The next call works after an error, and a callback error comes out unchanged.
$work = array_fill(0, Ode::workLen(Ode::methodStages(Ode::DOPRI5), 1), 0.0);
Ode::solve(Ode::DOPRI5, $decay, 0.0, 1.0, $y, 1, Ode::defaultOptions(), $work);
check(abs($y[0] - exp(-1.0)) < 1e-3, 'solve after an error');
$y = [1.0];
try {
    Ode::solve(Ode::DOPRI5, static function (float $t, array $y, array &$dy): void {
        throw new LogicException('from the callback');
    }, 0.0, 1.0, $y, 1, Ode::defaultOptions(), $work);
    check(false, 'a callback error is lost');
} catch (LogicException $e) {
    check($e->getMessage() === 'from the callback', 'callback error text');
}

// A non-finite value from the callback is an error of the library.
$y = [1.0];
try {
    Ode::solve(Ode::DOPRI5, static function (float $t, array $y, array &$dy): void {
        $dy[0] = NAN;
    }, 0.0, 1.0, $y, 1, Ode::defaultOptions(), $work);
    check(false, 'NAN from a callback is accepted');
} catch (OdeException $e) {
    check($e->kind === ErrorKind::NonFiniteValue, 'kind of NAN: ' . $e->kind->name);
}

// A singular matrix.
$a = [1.0, 2.0, 2.0, 4.0];
$pivots = [0, 0];
try {
    Ode::luFactor($a, 2, $pivots);
    check(false, 'a singular matrix is accepted');
} catch (OdeException $e) {
    check($e->kind === ErrorKind::SingularMatrix, 'kind of a singular matrix: ' . $e->kind->name);
}

check(ErrorKind::fromStatus(1 + 256 * 3) === ErrorKind::InvalidInput, 'kind from a status with an argument');
check(ErrorKind::fromStatus(99) === ErrorKind::UnknownError, 'unknown kind');
check(Ode::errorKindName(1) !== '', 'error kind name');
echo "PHP errors: ok\n";
