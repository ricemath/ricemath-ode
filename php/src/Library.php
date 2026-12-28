<?php

declare(strict_types=1);

namespace RiceMath\Ode;

/** Loads the C library one time. Order: RICEMATH_ODE_LIB, then php/lib/, then the system. */
final class Library
{
    private static ?\FFI $ffi = null;

    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_ode_capi.dylib',
            'Windows' => 'ricemath_ode_capi.dll',
            default => 'libricemath_ode_capi.so',
        };
    }

    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    private static function load(): \FFI
    {
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $name = self::fileName();
        $places = [];
        $env = getenv('RICEMATH_ODE_LIB');
        if ($env !== false && $env !== '') {
            $places['RICEMATH_ODE_LIB=' . $env] = $env;
        }
        $places['php/lib/ (' . __DIR__ . '/../lib/' . $name . ')'] = __DIR__ . '/../lib/' . $name;
        $places['system search (' . $name . ')'] = $name;
        $tried = [];
        foreach ($places as $label => $path) {
            if (str_contains($path, '/') && !is_file($path)) {
                $tried[] = "$label: no such file";
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\Throwable $e) {
                $tried[] = "$label: " . $e->getMessage();
            }
        }
        throw OdeException::notLoaded($tried);
    }
}
