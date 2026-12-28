<?php

declare(strict_types=1);

namespace RiceMath\Ode;

/** The result of an event solve: the time, the found flag (0 or 1) and the counts. */
final readonly class Event
{
    public function __construct(
        public float $t,
        public int $found,
        public Stats $stats,
    ) {
    }
}
