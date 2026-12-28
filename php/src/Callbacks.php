<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_ode.h.

declare(strict_types=1);

namespace RiceMath\Ode;

/** Closures that give PHP callables to the C library. */
final class Callbacks
{
    public static function rm_ode_rhs(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $dy, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $a_dy = array_fill(0, $n, 0.0);
            $f($t, $a_y, $a_dy);
            Marshal::intoC($dy, $a_dy, $n);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_rhs_f32(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $dy, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $a_dy = array_fill(0, $n, 0.0);
            $f($t, $a_y, $a_dy);
            Marshal::intoC($dy, $a_dy, $n);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_jac(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $dfdy, $dfdt, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $a_dfdy = array_fill(0, $n * $n, 0.0);
            $a_dfdt = array_fill(0, $n, 0.0);
            $f($t, $a_y, $a_dfdy, $a_dfdt);
            Marshal::intoC($dfdy, $a_dfdy, $n * $n);
            Marshal::intoC($dfdt, $a_dfdt, $n);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_jac_f32(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $dfdy, $dfdt, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $a_dfdy = array_fill(0, $n * $n, 0.0);
            $a_dfdt = array_fill(0, $n, 0.0);
            $f($t, $a_y, $a_dfdy, $a_dfdt);
            Marshal::intoC($dfdy, $a_dfdy, $n * $n);
            Marshal::intoC($dfdt, $a_dfdt, $n);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_jacobian(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $dfdy, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $a_dfdy = array_fill(0, $n * $n, 0.0);
            $f($t, $a_y, $a_dfdy);
            Marshal::intoC($dfdy, $a_dfdy, $n * $n);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_jacobian_f32(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $dfdy, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $a_dfdy = array_fill(0, $n * $n, 0.0);
            $f($t, $a_y, $a_dfdy);
            Marshal::intoC($dfdy, $a_dfdy, $n * $n);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_radau_observer(callable $f, Trap $trap): \Closure
    {
        return static function ($t0, $t1, $y0, $z, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y0 = Marshal::fromC($y0, $n);
            $a_z = Marshal::fromC($z, 3 * $n);
            $f($t0, $t1, $a_y0, $a_z);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_radau_observer_f32(callable $f, Trap $trap): \Closure
    {
        return static function ($t0, $t1, $y0, $z, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y0 = Marshal::fromC($y0, $n);
            $a_z = Marshal::fromC($z, 3 * $n);
            $f($t0, $t1, $a_y0, $a_z);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_bdf_observer(callable $f, Trap $trap): \Closure
    {
        return static function ($t0, $t1, $order, $d, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_d = Marshal::fromC($d, ($order + 1) * $n);
            $f($t0, $t1, $order, $a_d);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_bdf_observer_f32(callable $f, Trap $trap): \Closure
    {
        return static function ($t0, $t1, $order, $d, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_d = Marshal::fromC($d, ($order + 1) * $n);
            $f($t0, $t1, $order, $a_d);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_residual(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $yp, $out, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $a_yp = Marshal::fromC($yp, $n);
            $a_out = array_fill(0, $n, 0.0);
            $f($t, $a_y, $a_yp, $a_out);
            Marshal::intoC($out, $a_out, $n);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_residual_f32(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $yp, $out, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $a_yp = Marshal::fromC($yp, $n);
            $a_out = array_fill(0, $n, 0.0);
            $f($t, $a_y, $a_yp, $a_out);
            Marshal::intoC($out, $a_out, $n);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_dae_jacobian(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $yp, $c, $out, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $a_yp = Marshal::fromC($yp, $n);
            $a_out = array_fill(0, $n, 0.0);
            $f($t, $a_y, $a_yp, $c, $a_out);
            Marshal::intoC($out, $a_out, $n);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_dae_jacobian_f32(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $yp, $c, $out, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $a_yp = Marshal::fromC($yp, $n);
            $a_out = array_fill(0, $n, 0.0);
            $f($t, $a_y, $a_yp, $c, $a_out);
            Marshal::intoC($out, $a_out, $n);
            return;
            } catch (\Throwable $e) {
                $trap->set($e);
                return;
            }
        };
    }

    public static function rm_ode_event_fn(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return 0.0; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $r = $f($t, $a_y);
            return (float) $r;
            } catch (\Throwable $e) {
                $trap->set($e);
                return 0.0;
            }
        };
    }

    public static function rm_ode_event_fn_f32(callable $f, Trap $trap): \Closure
    {
        return static function ($t, $y, $n, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return 0.0; }
            try {
            $a_y = Marshal::fromC($y, $n);
            $r = $f($t, $a_y);
            return (float) $r;
            } catch (\Throwable $e) {
                $trap->set($e);
                return 0.0;
            }
        };
    }

    public static function rm_ode_observer(callable $f, Trap $trap): \Closure
    {
        return static function ($step, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return 1; }
            try {
            $a_step = Marshal::acceptedOf($step);
            $r = $f($a_step);
            return $r ? 1 : 0;
            } catch (\Throwable $e) {
                $trap->set($e);
                return 1;
            }
        };
    }

    public static function rm_ode_observer_f32(callable $f, Trap $trap): \Closure
    {
        return static function ($step, $ctx) use ($f, $trap) {
            if ($trap->failed()) { return 1; }
            try {
            $a_step = Marshal::acceptedOf($step);
            $r = $f($a_step);
            return $r ? 1 : 0;
            } catch (\Throwable $e) {
                $trap->set($e);
                return 1;
            }
        };
    }
}
