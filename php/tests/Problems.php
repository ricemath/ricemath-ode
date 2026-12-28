<?php

declare(strict_types=1);

/** The test problems of the replay: the same ones as the Java tests, in double and in float. */
final class Problems
{
    /** @var array<string, array{float, float}> sine and cosine rows by the hex bits of t */
    public static array $trig = [];

    /** Round to a 32-bit float, so that each float operation rounds as C float code does. */
    public static function r(float $x): float
    {
        return unpack('g', pack('g', $x))[1];
    }

    /** @return array{float, float} */
    public static function trig(float $t): array
    {
        $key = bin2hex(pack('E', $t));
        return self::$trig[$key] ?? throw new RuntimeException("Missing native trig value: $t");
    }

    public static function rhs(int $p, bool $single): \Closure
    {
        return $single ? self::rhsFloat($p) : self::rhsDouble($p);
    }

    private static function rhsDouble(int $p): \Closure
    {
        return static function (float $t, array $y, array &$d) use ($p): void {
            switch ($p) {
                case 0:
                    $d[0] = -$y[0];
                    break;
                case 1:
                    $d[0] = $y[1];
                    $d[1] = -$y[0];
                    break;
                case 2:
                    $d[0] = $y[0] * (1 - $y[0]);
                    break;
                case 3:
                    $d[0] = -(2 * $t) * $y[0];
                    break;
                case 4:
                    $r2 = $y[0] * $y[0] + $y[1] * $y[1];
                    $r3 = $r2 * sqrt($r2);
                    $d = [$y[2], $y[3], -$y[0] / $r3, -$y[1] / $r3];
                    break;
                case 5:
                    $d[0] = -501 * $y[0] + 500 * $y[1];
                    $d[1] = 500 * $y[0] - 501 * $y[1];
                    break;
                case 6:
                    $tr = Problems::trig($t);
                    $d[0] = -10000 * ($y[0] - $tr[0]) + $tr[1];
                    break;
                default:
                    throw new RuntimeException("unknown problem $p");
            }
        };
    }

    private static function rhsFloat(int $p): \Closure
    {
        return static function (float $t, array $y, array &$d) use ($p): void {
            $r = Problems::r(...);
            switch ($p) {
                case 0:
                    $d[0] = -$y[0];
                    break;
                case 1:
                    $d[0] = $y[1];
                    $d[1] = -$y[0];
                    break;
                case 2:
                    $d[0] = $r($y[0] * $r(1 - $y[0]));
                    break;
                case 3:
                    $d[0] = $r(-(2 * $t) * $y[0]);
                    break;
                case 4:
                    $r2 = $r($r($y[0] * $y[0]) + $r($y[1] * $y[1]));
                    $r3 = $r($r2 * $r(sqrt($r2)));
                    $d = [$y[2], $y[3], $r(-$y[0] / $r3), $r(-$y[1] / $r3)];
                    break;
                case 5:
                    $d[0] = $r($r(-501 * $y[0]) + $r(500 * $y[1]));
                    $d[1] = $r($r(500 * $y[0]) - $r(501 * $y[1]));
                    break;
                case 6:
                    $tr = Problems::trig($t);
                    $inner = $r($y[0] - $r($tr[0]));
                    $d[0] = $r($r(-10000 * $inner) + $r($tr[1]));
                    break;
                default:
                    throw new RuntimeException("unknown problem $p");
            }
        };
    }

    public static function jac(int $p, bool $single): \Closure
    {
        return static function (float $t, array $y, array &$j, array &$dt) use ($p, $single): void {
            $r = Problems::r(...);
            switch ($p) {
                case 0:
                    $j[0] = -1.0;
                    break;
                case 1:
                    $j[1] = 1.0;
                    $j[2] = -1.0;
                    break;
                case 2:
                    $j[0] = $single ? $r(1 - 2 * $y[0]) : 1 - 2 * $y[0];
                    break;
                case 3:
                    $j[0] = -2 * $t;
                    $dt[0] = -2 * $y[0];
                    break;
                case 5:
                    $j = [-501.0, 500.0, 500.0, -501.0];
                    break;
                case 6:
                    $tr = Problems::trig($t);
                    $j[0] = -10000.0;
                    $dt[0] = $single ? $r($r(10000 * $r($tr[1])) - $r($tr[0])) : 10000 * $tr[1] - $tr[0];
                    break;
                default:
                    throw new RuntimeException("unknown problem $p");
            }
        };
    }

    public static function event(int $p, bool $single): \Closure
    {
        return static function (float $t, array $y) use ($p): float {
            return $p === 0 ? $y[0] - 0.5 : $y[$p === 4 ? 1 : 0];
        };
    }
}
