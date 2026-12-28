<?php

declare(strict_types=1);

// The page php/README.md: no "in preparation" line, one table line for each function, and the
// examples of the page run and give the output that the page shows.
// Run: php -d ffi.enable=1 php/tests/page.php   (RICEMATH_ODE_LIB = the built library)

require __DIR__ . '/bootstrap.php';

$root = dirname(__DIR__, 2);
$page = (string) file_get_contents($root . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
check(str_contains($page, '## Release notes'), 'no Release notes');

/** Give the PHP method name of a C function name: rm_ode_solve_f32 is solveF32. */
function methodName(string $c): string
{
    $parts = explode('_', substr($c, strlen('rm_ode_')));
    return array_shift($parts) . implode('', array_map('ucfirst', $parts));
}

// Each C function has a table line.
$names = [];
foreach (glob($root . '/capi/include/*.h') ?: [] as $header) {
    preg_match_all('/^(?:int32_t|const char \*)\s*(rm_ode_\w+)\(/m', (string) file_get_contents($header), $m);
    $names = array_merge($names, $m[1]);
}
check(count($names) > 0, 'the headers have no function');
check(preg_match('/<!-- functions:begin -->(.*)<!-- functions:end -->/s', $page, $t) === 1, 'no function table');
foreach ($names as $name) {
    check(str_contains($t[1], '`' . methodName($name) . '`'), "no table line for $name");
}

// The examples: each php block followed by a text block.
$count = preg_match_all('/```php\n(.*?)```\n(?:(?!```).)*?Output:\s*```text\n(.*?)```/s', $page, $blocks, PREG_SET_ORDER);
check($count >= 2, 'the page needs at least two examples with their output');
is_dir($root . '/target/php') || mkdir($root . '/target/php', 0777, true);
foreach ($blocks as $i => $b) {
    $code = str_replace("require __DIR__ . '/vendor/autoload.php';", "require '" . __DIR__ . "/bootstrap.php';", $b[1]);
    $file = $root . "/target/php/page_example_$i.php";
    file_put_contents($file, $code);
    $proc = proc_open([PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', $file], [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
    $out = (string) stream_get_contents($pipes[1]);
    $err = (string) stream_get_contents($pipes[2]);
    check(proc_close($proc) === 0 && $err === '', "example $i failed: $err");
    check($out === $b[2], "example $i output differs.\nPage: " . $b[2] . "\nRun:  $out");
}
echo "PHP page: $count examples ran and match\n";
