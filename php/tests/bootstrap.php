<?php

declare(strict_types=1);

// Load the package classes without Composer, and give the tests a small check helper.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $msg, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ($no): $msg at $file:$line\n");
    exit(1);
});
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Ode\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/../src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Stop with exit code 1 when a check fails. */
function check(bool $ok, string $what): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $what\n");
        exit(1);
    }
}
