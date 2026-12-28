<?php

declare(strict_types=1);

namespace RiceMath\Ode;

/** The counts of a solve. */
final readonly class Stats
{
    public function __construct(
        public int $steps,
        public int $accepted,
        public int $rejected,
        public int $evaluations,
        public int $jacobians,
    ) {
    }
}
