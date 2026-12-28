<?php

declare(strict_types=1);

use RiceMath\Ode\Accepted;
use RiceMath\Ode\Ode;
use RiceMath\Ode\Options;

/** One row of the replay stream: decode the inputs, call the package, give the result values. */
final class ReplayCall
{
    private const NAMES = [
        'errorNorm', 'initialStep', 'hermite', 'step', 'workLen', 'solve', 'solveWith',
        'solveDense', 'solveIntegral', 'solveEvent', 'solveEventDir', 'solveFixed',
        'richardsonWorkLen', 'solveFixedRichardson', 'luFactor', 'luSolve', 'bandLen',
        'bandLuFactor', 'bandLuSolve', 'luDet', 'luSolveTranspose', 'bandLuDet',
        'matrixNorm1', 'luRcond1', 'rosenbrock23WorkLen', 'fdJacobian', 'rosenbrock23Step',
        'rosenbrock23', 'rosenbrock23FdWorkLen', 'rosenbrock23Fd',
    ];

    public string $name;
    private bool $single;
    private array $data;
    private int $pos = 0;

    public function __construct(array $row)
    {
        $this->single = $row[1] === 'f32';
        $this->name = self::NAMES[(int) $row[2]];
        $this->data = self::decode($row[4]);
    }

    /** @return list<float> */
    public static function decode(string $s): array
    {
        if ($s === '-') {
            return [];
        }
        return array_map(static fn (string $h): float => unpack('E', hex2bin(str_pad($h, 16, '0', STR_PAD_LEFT)))[1], explode(',', $s));
    }

    public static function same(float $a, float $b): bool
    {
        return (is_nan($a) && is_nan($b)) || pack('E', $a) === pack('E', $b);
    }

    public function method(): string
    {
        return $this->name . ($this->single ? '.f32' : '.f64');
    }

    /** @param array<string, true> $covered */
    public static function uncovered(array $covered): array
    {
        $names = [];
        foreach ((new ReflectionClass(Ode::class))->getMethods(ReflectionMethod::IS_STATIC) as $m) {
            $base = preg_replace('/F32$/', '', $m->getName());
            if (!isset($covered[$base . '.f64']) && !isset($covered[$base . '.f32'])) {
                $names[$base] = true;
            }
        }
        return array_keys($names);
    }

    private function take(): float
    {
        return $this->data[$this->pos++];
    }

    private function count(): int
    {
        return (int) $this->take();
    }

    private function vector(int $n): array
    {
        $a = [];
        for ($i = 0; $i < $n; $i++) {
            $a[] = $this->take();
        }
        return $a;
    }

    private function indices(int $n): array
    {
        $a = [];
        for ($i = 0; $i < $n; $i++) {
            $a[] = (int) $this->take();
        }
        return $a;
    }

    private function options(): Options
    {
        $r = $this->take();
        $a = $this->take();
        $f = $this->take();
        $m = $this->take();
        return new Options($r, $a, $f, $m, $this->count());
    }

    private static function zeros(int $n): array
    {
        return $n > 0 ? array_fill(0, $n, 0.0) : [];
    }

    /** Call the PHP method of this row: the name, with F32 at the end for float rows. */
    private function call(string $suffixless, array $args): mixed
    {
        $method = $suffixless . ($this->single ? 'F32' : '');
        return Ode::$method(...$args);
    }

    /** @return list<float> */
    public function run(): array
    {
        $name = $this->name;
        if (in_array($name, ['workLen', 'richardsonWorkLen', 'bandLen', 'rosenbrock23WorkLen', 'rosenbrock23FdWorkLen'], true)) {
            return $this->lengths();
        }
        if (str_starts_with($name, 'lu') || str_starts_with($name, 'bandLu') || $name === 'matrixNorm1') {
            return $this->matrix();
        }
        return match ($name) {
            'errorNorm' => $this->errorNorm(),
            'hermite' => $this->hermite(),
            'step' => $this->step(),
            default => $this->solver(),
        };
    }

    private function lengths(): array
    {
        $name = $this->name;
        $stages = in_array($name, ['workLen', 'richardsonWorkLen'], true) ? $this->count() : 0;
        $n = $this->count();
        $v = match ($name) {
            'workLen' => $this->call('workLen', [&$stages, &$n]),
            'richardsonWorkLen' => $this->call('richardsonWorkLen', [&$stages, &$n]),
            'bandLen' => $this->call('bandLen', [&$n, $this->count(), $this->count()]),
            default => $this->call($name, [&$n]),
        };
        return [(float) $v];
    }

    private function matrix(): array
    {
        $name = $this->name;
        $n = $this->count();
        $band = str_starts_with($name, 'band');
        $kl = $band ? $this->count() : 0;
        $ku = $band ? $this->count() : 0;
        $anorm = $name === 'luRcond1' ? $this->take() : 0.0;
        $a = $this->vector($band ? $n * (2 * $kl + $ku + 1) : $n * $n);
        $factor = str_contains($name, 'Factor');
        $solve = str_contains($name, 'Solve');
        $pivots = $name === 'matrixNorm1' ? [] : ($factor ? self::zeros($n) : $this->indices($n));
        $b = $solve ? $this->vector($n) : [];
        $work = self::zeros(2 * $n);
        $result = match ($name) {
            'luFactor' => $this->call('luFactor', [&$a, &$n, &$pivots]),
            'luSolve' => $this->call('luSolve', [&$a, &$n, &$pivots, &$b]),
            'bandLuFactor' => $this->call('bandLuFactor', [&$a, &$n, &$kl, &$ku, &$pivots]),
            'bandLuSolve' => $this->call('bandLuSolve', [&$a, &$n, &$kl, &$ku, &$pivots, &$b]),
            'luDet' => $this->call('luDet', [&$a, &$n, &$pivots]),
            'luSolveTranspose' => $this->call('luSolveTranspose', [&$a, &$n, &$pivots, &$b]),
            'bandLuDet' => $this->call('bandLuDet', [&$a, &$n, &$kl, &$ku, &$pivots]),
            'matrixNorm1' => $this->call('matrixNorm1', [&$a, &$n]),
            default => $this->call('luRcond1', [&$a, &$n, &$pivots, &$anorm, &$work]),
        };
        if ($factor) {
            return [...$a, ...$pivots];
        }
        return $solve ? $b : [(float) $result];
    }

    private function errorNorm(): array
    {
        $atol = $this->take();
        $rtol = $this->take();
        $n = $this->count();
        $err = $this->vector($n);
        $y0 = $this->vector($n);
        $y1 = $this->vector($n);
        return [$this->call('errorNorm', [&$err, &$y0, &$y1, &$n, &$atol, &$rtol])];
    }

    private function hermite(): array
    {
        $t = $this->take();
        $t0 = $this->take();
        $t1 = $this->take();
        $n = $this->count();
        $step = new Accepted($t0, $t1, $this->vector($n), $this->vector($n), $this->vector($n), $this->vector($n), $n);
        $out = self::zeros($n);
        $this->call('hermite', [&$step, &$t, &$out]);
        return $out;
    }

    private function step(): array
    {
        $method = $this->count();
        $f = Problems::rhs($this->count(), $this->single);
        $t = $this->take();
        $h = $this->take();
        $n = $this->count();
        $y = $this->vector($n);
        $k = $this->vector(count($this->data) - $this->pos);
        $yNew = self::zeros($n);
        $err = self::zeros($n);
        $this->call('step', [&$method, &$f, &$t, &$h, &$y, &$n, &$k, &$yNew, &$err]);
        return [...$yNew, ...$err];
    }

    private function flat(mixed $v): array
    {
        if ($v instanceof RiceMath\Ode\Event) {
            return [(float) $v->found, $v->t, ...$this->flat($v->stats)];
        }
        if ($v instanceof RiceMath\Ode\Stats) {
            return [(float) $v->steps, (float) $v->accepted, (float) $v->rejected, (float) $v->evaluations, (float) $v->jacobians];
        }
        return is_array($v) ? $v : ($v === null ? [] : [(float) $v]);
    }

    private function solver(): array
    {
        $name = $this->name;
        $s = $this->single;
        $method = str_starts_with($name, 'solve') ? $this->count() : 0;
        $p = $this->count();
        $f = Problems::rhs($p, $s);
        if ($name === 'solveWith') {
            $this->count();
            $observe = static fn (Accepted $a): bool => false;
        }
        $jac = in_array($name, ['rosenbrock23', 'rosenbrock23Step'], true) ? Problems::jac($this->count(), $s) : null;
        $g = str_starts_with($name, 'solveEvent') ? Problems::event($this->count(), $s) : null;
        $t0 = $t1 = $h = $q = $steps = $direction = $options = null;
        if ($name === 'fdJacobian') {
            $t0 = $this->take();
        } elseif ($name === 'rosenbrock23Step') {
            $t0 = $this->take();
            $h = $this->take();
        } else {
            $t0 = $this->take();
            $t1 = $name === 'solveDense' ? null : $this->take();
            $q = $name === 'initialStep' ? $this->count() : null;
            if (in_array($name, ['solveFixed', 'solveFixedRichardson'], true)) {
                $steps = $this->count();
            } else {
                $options = $this->options();
            }
            $direction = $name === 'solveEventDir' ? $this->count() : null;
        }
        $n = $this->count();
        $times = $name === 'solveDense' ? $this->count() : 0;
        $y = $this->vector($n);
        if ($name === 'initialStep') {
            $f0 = $this->vector($n);
            $work = self::zeros(2 * $n);
            return [$this->call('initialStep', [&$f, &$t0, &$t1, &$y, &$f0, &$n, &$q, &$options, &$work])];
        }
        $tOut = $name === 'solveDense' ? $this->vector($times) : [];
        $yOut = self::zeros($n * $times);
        $f0 = $name === 'fdJacobian' ? $this->vector($n) : [];
        $jy = self::zeros($n * $n);
        $jt = self::zeros($n);
        $integral = $name === 'solveIntegral' ? $this->vector($n) : [];
        $err = self::zeros($n);
        $pivots = self::zeros($n);
        $pivots = array_map('intval', $pivots);
        $work = self::zeros(str_starts_with($name, 'rosenbrock') ? $n * $n + 12 * $n : ($name === 'fdJacobian' ? 2 * $n : 16 * $n));
        $out = self::zeros(2 * $n);
        $r = match ($name) {
            'solve' => $this->call('solve', [&$method, &$f, &$t0, &$t1, &$y, &$n, &$options, &$work]),
            'solveWith' => $this->call('solveWith', [&$method, &$f, &$observe, &$t0, &$t1, &$y, &$n, &$options, &$work]),
            'solveDense' => $this->call('solveDense', [&$method, &$f, &$t0, &$y, &$n, &$tOut, &$yOut, &$options, &$work]),
            'solveIntegral' => $this->call('solveIntegral', [&$method, &$f, &$t0, &$t1, &$y, &$n, &$integral, &$options, &$work]),
            'solveEvent' => $this->call('solveEvent', [&$method, &$f, &$g, &$t0, &$t1, &$y, &$n, &$options, &$work]),
            'solveEventDir' => $this->call('solveEventDir', [&$method, &$f, &$g, &$t0, &$t1, &$y, &$n, &$options, &$direction, &$work]),
            'solveFixed' => $this->call('solveFixed', [&$method, &$f, &$t0, &$t1, &$steps, &$y, &$n, &$work]),
            'solveFixedRichardson' => $this->call('solveFixedRichardson', [&$method, &$f, &$t0, &$t1, &$steps, &$y, &$n, &$err, &$work]),
            'rosenbrock23' => $this->call('rosenbrock23', [&$f, &$jac, &$t0, &$t1, &$y, &$n, &$options, &$work, &$pivots]),
            'rosenbrock23Fd' => $this->call('rosenbrock23Fd', [&$f, &$t0, &$t1, &$y, &$n, &$options, &$work, &$pivots]),
            'rosenbrock23Step' => $this->call('rosenbrock23Step', [&$f, &$jac, &$t0, &$h, &$y, &$n, &$out, &$work, &$pivots]),
            default => $this->call('fdJacobian', [&$f, &$t0, &$y, &$n, &$f0, &$jy, &$jt, &$work]),
        };
        if ($name === 'fdJacobian') {
            return [...$jy, ...$jt];
        }
        if ($name === 'rosenbrock23Step') {
            return $out;
        }
        $res = $name === 'solveDense' ? $yOut : [];
        $res = [...$res, ...$y];
        if ($name === 'solveIntegral') {
            $res = [...$res, ...$integral];
        }
        if ($name === 'solveFixedRichardson') {
            $res = [...$res, ...$err];
        }
        return [...$res, ...$this->flat($r)];
    }
}
