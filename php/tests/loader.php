<?php

declare(strict_types=1);

// The loader order: RICEMATH_ODE_LIB, then php/lib/, then the system. The error names what was tried.
// Run: php -d ffi.enable=1 php/tests/loader.php   (RICEMATH_ODE_LIB = the built library)

require __DIR__ . '/bootstrap.php';

use RiceMath\Ode\Library;

/** Run a PHP snippet in a new process with the given environment; give its output. */
function runSnippet(string $code, array $env): string
{
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', '-r', $code];
    $proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    $out = (string) stream_get_contents($pipes[1]) . (string) stream_get_contents($pipes[2]);
    proc_close($proc);
    return $out;
}

$lib = getenv('RICEMATH_ODE_LIB');
check($lib !== false && is_file($lib), 'set RICEMATH_ODE_LIB to the built library');
$root = dirname(__DIR__, 2);
$tmp = $root . '/target/php/loader';
is_dir($tmp . '/src') || mkdir($tmp . '/src', 0777, true);
is_dir($tmp . '/lib') || mkdir($tmp . '/lib', 0777, true);
foreach (glob($root . '/php/src/*') ?: [] as $file) {
    copy($file, $tmp . '/src/' . basename($file));
}
$boot = "require '" . $root . "/php/tests/bootstrap.php'; ";
$load = "spl_autoload_register(function (\$c) { require '$tmp/src/' . substr(\$c, strlen('RiceMath\\\\Ode\\\\')) . '.php'; }); ";
$call = 'try { echo RiceMath\Ode\Ode::version(); } catch (RiceMath\Ode\OdeException $e) { echo "ERR ", $e->getMessage(); }';
$base = ['PATH' => (string) getenv('PATH')];

// 1. A good RICEMATH_ODE_LIB loads.
$out = runSnippet($load . $call, $base + ['RICEMATH_ODE_LIB' => $lib]);
check(preg_match('/^\d+\.\d+\.\d+/', $out) === 1, "good RICEMATH_ODE_LIB did not load: $out");

// 2. A bad RICEMATH_ODE_LIB and no other library: the error names each place.
$out = runSnippet($load . $call, $base + ['RICEMATH_ODE_LIB' => '/nonexistent/libx.so']);
check(str_starts_with($out, 'ERR '), "a bad path did not give an error: $out");
foreach (['RICEMATH_ODE_LIB=/nonexistent/libx.so', 'php/lib/', 'system search'] as $part) {
    check(str_contains($out, $part), "the error does not name '$part': $out");
}

// 3. No variable: the library in php/lib/ is found.
copy($lib, $tmp . '/lib/' . Library::fileName());
$out = runSnippet($load . $call, $base);
check(preg_match('/^\d+\.\d+\.\d+/', $out) === 1, "php/lib/ was not used: $out");

// 4. A bad variable does not stop the next place: php/lib/ still loads.
$out = runSnippet($load . $call, $base + ['RICEMATH_ODE_LIB' => '/nonexistent/libx.so']);
check(preg_match('/^\d+\.\d+\.\d+/', $out) === 1, "bad variable stopped the search: $out");
unlink($tmp . '/lib/' . Library::fileName());
echo "PHP loader: ok\n";
