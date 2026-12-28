<?php

declare(strict_types=1);

// Each function of the C headers needs a call in the wrapper or a line in php/not-in-this-package.tsv.
// Run: php -d ffi.enable=1 php/tests/coverage.php

require __DIR__ . '/bootstrap.php';

/** @return list<string> the names of the C functions in a header text */
function headerNames(string $text): array
{
    preg_match_all('/^(?:int32_t|const char \*)\s*(rm_ode_\w+)\(/m', $text, $m);
    return $m[1];
}

/** @return list<string> the functions that have neither a call nor a reason */
function missing(array $names, string $wrapper, array $reasons): array
{
    $out = [];
    foreach ($names as $name) {
        if (!str_contains($wrapper, "->$name(") && !isset($reasons[$name])) {
            $out[] = $name;
        }
    }
    return $out;
}

$root = dirname(__DIR__, 2);
$names = [];
foreach (glob($root . '/capi/include/*.h') ?: [] as $header) {
    $names = array_merge($names, headerNames((string) file_get_contents($header)));
}
check(count($names) > 0, 'the headers in capi/include/ have no function');
$wrapper = '';
foreach (glob($root . '/php/src/*.php') ?: [] as $file) {
    $wrapper .= file_get_contents($file);
}
$reasons = [];
foreach (file($root . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line, 2);
    check(count($parts) === 2 && trim($parts[1]) !== '', "line without a reason in not-in-this-package.tsv: $line");
    check(in_array($parts[0], $names, true), "not-in-this-package.tsv names no function of the headers: $parts[0]");
    $reasons[$parts[0]] = $parts[1];
}
$lost = missing($names, $wrapper, $reasons);
check($lost === [], 'no wrapper call and no reason line for: ' . implode(', ', $lost));

// The check itself: a function that is new in a header must be named.
$probe = missing(array_merge($names, ['rm_ode_probe_bulk_call', 'rm_ode_probe_batch_call']), $wrapper, $reasons);
check($probe === ['rm_ode_probe_bulk_call', 'rm_ode_probe_batch_call'], 'the check does not find a new function');
check(missing(['rm_ode_probe_bulk_call'], $wrapper, ['rm_ode_probe_bulk_call' => 'x']) === [], 'a reason line is not used');
echo 'PHP coverage: ' . count($names) . ' header functions, ' . (count($names) - count($reasons)) . " wrapped, " . count($reasons) . " with a reason\n";
