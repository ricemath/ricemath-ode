<?php

declare(strict_types=1);

namespace RiceMath\Ode;

/** One accepted step: times, states and rates at both ends. */
final readonly class Accepted
{
    /**
     * @param list<float> $y0
     * @param list<float> $y1
     * @param list<float> $f0
     * @param list<float> $f1
     */
    public function __construct(
        public float $t0,
        public float $t1,
        public array $y0,
        public array $y1,
        public array $f0,
        public array $f1,
        public int $n,
    ) {
    }
}
