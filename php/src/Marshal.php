<?php

declare(strict_types=1);

namespace RiceMath\Ode;

/** Helpers for the generated code: copy values between PHP and C, and check a status. */
final class Marshal
{
    /** Copy a PHP array into a new C array. */
    public static function toC(\FFI $c, string $type, array $a): \FFI\CData
    {
        $n = count($a);
        $p = $c->new($type . '[' . max($n, 1) . ']');
        $i = 0;
        foreach ($a as $v) {
            $p[$i++] = $v;
        }
        return $p;
    }

    /** Copy n values of a C array into a PHP list. */
    public static function fromC(\FFI\CData $p, int $n): array
    {
        $a = [];
        for ($i = 0; $i < $n; $i++) {
            $a[] = $p[$i];
        }
        return $a;
    }

    /** Copy the first n values of a PHP array into a C array. */
    public static function intoC(\FFI\CData $p, array $a, int $n): void
    {
        for ($i = 0; $i < $n && $i < count($a); $i++) {
            $p[$i] = $a[$i];
        }
    }

    /** Read a text field that ends with a zero byte. */
    public static function text(\FFI\CData $field, int $size): string
    {
        $raw = \FFI::string($field, $size);
        $end = strpos($raw, "\0");
        return $end === false ? $raw : substr($raw, 0, $end);
    }

    /** Throw the callback error first, then the error of the status. */
    public static function check(int $status, \FFI\CData $detail, Trap $trap): void
    {
        $error = $trap->error();
        if ($error !== null) {
            throw $error;
        }
        if ($status !== 0) {
            throw OdeException::fromDetail($status, $detail);
        }
    }

    /** Make a C options struct. The array $keep holds it while the call runs. */
    public static function options(\FFI $c, string $struct, string $elem, Options $o, array &$keep): \FFI\CData
    {
        $s = $c->new($struct);
        $s->rtol = $o->rtol;
        $s->atol = $o->atol;
        $s->first_step = $o->firstStep;
        $s->max_step = $o->maxStep;
        $s->max_steps = $o->maxSteps;
        $keep[] = $s;
        return \FFI::addr($s);
    }

    public static function optionsOf(\FFI\CData $s): Options
    {
        return new Options((float) $s->rtol, (float) $s->atol, (float) $s->first_step, (float) $s->max_step, (int) $s->max_steps);
    }

    public static function statsOf(\FFI\CData $s): Stats
    {
        return new Stats((int) $s->steps, (int) $s->accepted, (int) $s->rejected, (int) $s->evaluations, (int) $s->jacobians);
    }

    public static function eventOf(\FFI\CData $e): Event
    {
        return new Event((float) $e->t, (int) $e->found, self::statsOf($e->stats));
    }

    /** Make a C accepted-step struct. The array $keep holds it and its arrays while the call runs. */
    public static function accepted(\FFI $c, string $struct, string $elem, Accepted $a, array &$keep): \FFI\CData
    {
        $s = $c->new($struct);
        $s->t0 = $a->t0;
        $s->t1 = $a->t1;
        foreach (['y0', 'y1', 'f0', 'f1'] as $name) {
            $arr = self::toC($c, $elem, $a->$name);
            $keep[] = $arr;
            $s->$name = $c->cast($elem . ' *', $arr);
        }
        $s->n = $a->n;
        $keep[] = $s;
        return \FFI::addr($s);
    }

    /** Read a C accepted-step struct that a callback gets. */
    public static function acceptedOf(\FFI\CData $s): Accepted
    {
        $n = (int) $s->n;
        return new Accepted(
            (float) $s->t0,
            (float) $s->t1,
            self::fromC($s->y0, $n),
            self::fromC($s->y1, $n),
            self::fromC($s->f0, $n),
            self::fromC($s->f1, $n),
            $n,
        );
    }
}
