<?php

declare(strict_types=1);

namespace RiceMath\Ode;

/** The tolerances of an adaptive solve. */
final readonly class Options
{
    public function __construct(
        public float $rtol,
        public float $atol,
        public float $firstStep,
        public float $maxStep,
        public int $maxSteps,
    ) {
    }
}
