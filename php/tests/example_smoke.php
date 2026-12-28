<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Ode\Ode;
use RiceMath\Ode\Options;
use RiceMath\Ode\OdeException;

$y = [1.0];
$work = array_fill(0, Ode::workLen(Ode::methodStages(Ode::DOPRI5), 1), 0.0);
$stats = Ode::solve(Ode::DOPRI5, function (float $t, array $y, array &$dy): void {
    $dy[0] = -$y[0];
}, 0.0, 1.0, $y, 1, Ode::defaultOptions(), $work);
printf("y(1) = %.3f steps %d\n", $y[0], $stats->steps);
try {
    Ode::validateOptions(new Options(-1.0, 1e-6, 0.0, INF, 100000));
} catch (OdeException $e) {
    echo $e->kind->name, ' ', $e->field, "\n";
}
echo Ode::version(), "\n";
