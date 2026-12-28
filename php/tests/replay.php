<?php

declare(strict_types=1);

// Replay the data of the Java replay test: the same rows, the same exact comparison (IEEE bits).
// Run: php -d ffi.enable=1 php/tests/replay.php target/php/fixture_results.tsv

require __DIR__ . '/bootstrap.php';
require __DIR__ . '/Problems.php';
require __DIR__ . '/ReplayCall.php';

use RiceMath\Ode\OdeException;

$lines = file($argv[1] ?? '', FILE_IGNORE_NEW_LINES);
check($lines !== false && count($lines) > 0, 'replay data file is missing: ' . ($argv[1] ?? '(no argument)'));
foreach ($lines as $line) {
    if (str_starts_with($line, "T\t")) {
        $f = explode("\t", $line);
        Problems::$trig[$f[1]] = [ReplayCall::decode($f[2])[0], ReplayCall::decode($f[3])[0]];
    }
}
$count = 0;
$errors = 0;
$end = -1;
$covered = [];
foreach ($lines as $line) {
    if (str_starts_with($line, 'END ')) {
        $end = (int) substr($line, 4);
    }
    if (!str_starts_with($line, "R\t")) {
        continue;
    }
    $row = explode("\t", $line);
    $status = (int) $row[6];
    $call = new ReplayCall($row);
    $count++;
    $covered[$call->method()] = true;
    try {
        $got = $call->run();
        check($status === 0, "expected error $line");
        $want = ReplayCall::decode($row[5]);
        check(count($got) === count($want), "result length $line");
        foreach ($want as $i => $w) {
            check(ReplayCall::same($got[$i], $w), "$row[3] {$call->name} $row[1] index $i got " . var_export($got[$i], true) . " want " . var_export($w, true));
        }
    } catch (OdeException $e) {
        $okField = $row[7] === '-' || $row[7] === $e->field;
        check($status !== 0 && ($e->status & 255) === $status && $okField, "$row[3] $e");
        $errors++;
    }
}
check($count === $end && $count > 1000, "END count $count vs $end");
check(count($covered) >= 55 && $errors > 0, 'function and error coverage ' . count($covered));
foreach (ReplayCall::uncovered($covered) as $name) {
    echo "no replay data: $name (the replay stream of the Java tests has no rows for it)\n";
}
echo "PHP replay: $count rows, " . count($covered) . " function/precision pairs, $errors expected errors; exact IEEE bits\n";
