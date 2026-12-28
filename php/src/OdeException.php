<?php

declare(strict_types=1);

namespace RiceMath\Ode;

/** The one error of this package. It has the fields of the C error detail. */
final class OdeException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $status = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
        public readonly string $field = '',
        public readonly string $reason = '',
    ) {
        parent::__construct($message);
    }

    /** Make the error of a failed C call from its status and its detail struct. */
    public static function fromDetail(int $status, \FFI\CData $d): self
    {
        $kind = ErrorKind::fromStatus($status);
        $field = Marshal::text($d->field, 32);
        $reason = Marshal::text($d->reason, 128);
        $message = $kind->name . ($field !== '' ? " ($field)" : '') . ($reason !== '' ? ": $reason" : '');
        return new self(
            $kind,
            $message,
            $status,
            (int) $d->set,
            (int) $d->expected,
            (int) $d->found,
            (int) $d->index,
            (float) $d->expected_value,
            (float) $d->found_value,
            $field,
            $reason,
        );
    }

    /** Make the error of a library that did not load. $tried lists each place and its fault. */
    public static function notLoaded(array $tried): self
    {
        $message = 'The C library was not loaded. Tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_ODE_LIB to the full path of the library.';
        return new self(ErrorKind::LibraryNotLoaded, $message);
    }
}
