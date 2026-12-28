<?php

declare(strict_types=1);

namespace RiceMath\Ode;

/** The kind of an error. The numbers are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case StepSizeTooSmall = 2;
    case TooManySteps = 3;
    case NonFiniteValue = 4;
    case SingularMatrix = 5;
    case NullPointer = 6;
    case Panic = 7;
    case UnknownError = 8;
    case LibraryNotLoaded = 100;

    /** Give the kind of a C status code (the kind is the low 8 bits). */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status & 255) ?? self::UnknownError;
    }
}
