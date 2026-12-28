<?php

declare(strict_types=1);

namespace RiceMath\Ode;

/** Holds the first error that a PHP callback threw, to throw it again after the C call. */
final class Trap
{
    private ?\Throwable $error = null;

    public function failed(): bool
    {
        return $this->error !== null;
    }

    public function set(\Throwable $e): void
    {
        $this->error ??= $e;
    }

    public function error(): ?\Throwable
    {
        return $this->error;
    }
}
