<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_ode.h.

declare(strict_types=1);

namespace RiceMath\Ode;

/** The functions of the C library, one static method each. */
final class Ode
{
    public const BS23 = 0;
    public const DOPRI5 = 1;
    public const RKF45 = 2;
    public const CASH_KARP = 3;
    public const RK4 = 4;
    public const EULER = 5;
    public const MIDPOINT = 6;
    public const HEUN = 7;
    public const RALSTON = 8;
    public const SSPRK3 = 9;
    public const RK38 = 10;

    /** Call rm_ode_default_options. */
    public static function defaultOptions(): Options
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('rm_ode_options');
        $status = $c->rm_ode_default_options(\FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return Marshal::optionsOf($c_out);
    }

    /** Call rm_ode_default_options_f32. */
    public static function defaultOptionsF32(): Options
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('rm_ode_options_f32');
        $status = $c->rm_ode_default_options_f32(\FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return Marshal::optionsOf($c_out);
    }

    /** Call rm_ode_validate_options. */
    public static function validateOptions(Options $options): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $status = $c->rm_ode_validate_options($c_options, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
    }

    /** Call rm_ode_validate_options_f32. */
    public static function validateOptionsF32(Options $options): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $status = $c->rm_ode_validate_options_f32($c_options, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
    }

    /** Call rm_ode_method_stages. */
    public static function methodStages(int $method): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_method_stages($method, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_work_len. */
    public static function workLen(int $stages, int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_work_len($stages, $n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_rosenbrock23_work_len. */
    public static function rosenbrock23WorkLen(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_rosenbrock23_work_len($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_error_norm. */
    public static function errorNorm(array $err, array $y0, array $y1, int $n, float $atol, float $rtol): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_err = Marshal::toC($c, 'double', $err);
        $c_y0 = Marshal::toC($c, 'double', $y0);
        $c_y1 = Marshal::toC($c, 'double', $y1);
        $c_out = $c->new('double[1]');
        $status = $c->rm_ode_error_norm($c_err, $c_y0, $c_y1, $n, $atol, $rtol, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (float) $c_out[0];
    }

    /** Call rm_ode_error_norm_f32. */
    public static function errorNormF32(array $err, array $y0, array $y1, int $n, float $atol, float $rtol): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_err = Marshal::toC($c, 'float', $err);
        $c_y0 = Marshal::toC($c, 'float', $y0);
        $c_y1 = Marshal::toC($c, 'float', $y1);
        $c_out = $c->new('float[1]');
        $status = $c->rm_ode_error_norm_f32($c_err, $c_y0, $c_y1, $n, $atol, $rtol, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (float) $c_out[0];
    }

    /** Call rm_ode_hermite. */
    public static function hermite(Accepted $step, float $t, array &$out): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_step = Marshal::accepted($c, 'rm_ode_accepted', 'double', $step, $keep);
        $c_out = Marshal::toC($c, 'double', $out);
        $status = $c->rm_ode_hermite($c_step, $t, $c_out, count($out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $out = Marshal::fromC($c_out, count($out));
    }

    /** Call rm_ode_hermite_f32. */
    public static function hermiteF32(Accepted $step, float $t, array &$out): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_step = Marshal::accepted($c, 'rm_ode_accepted_f32', 'float', $step, $keep);
        $c_out = Marshal::toC($c, 'float', $out);
        $status = $c->rm_ode_hermite_f32($c_step, $t, $c_out, count($out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $out = Marshal::fromC($c_out, count($out));
    }

    /** Call rm_ode_lu_factor. */
    public static function luFactor(array &$a, int $n, array &$pivots): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'double', $a);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $status = $c->rm_ode_lu_factor($c_a, count($a), $n, $c_pivots, count($pivots), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $a = Marshal::fromC($c_a, count($a));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
    }

    /** Call rm_ode_lu_solve. */
    public static function luSolve(array $a, int $n, array $pivots, array &$b): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'double', $a);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_b = Marshal::toC($c, 'double', $b);
        $status = $c->rm_ode_lu_solve($c_a, count($a), $n, $c_pivots, count($pivots), $c_b, count($b), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $b = Marshal::fromC($c_b, count($b));
    }

    /** Call rm_ode_step. */
    public static function step(int $method, callable $f, float $t, float $h, array $y, int $n, array &$k, array &$y_new, array &$err): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_k = Marshal::toC($c, 'double', $k);
        $c_y_new = Marshal::toC($c, 'double', $y_new);
        $c_err = Marshal::toC($c, 'double', $err);
        $status = $c->rm_ode_step($method, $c_f, null, $t, $h, $c_y, $n, $c_k, count($k), $c_y_new, $c_err, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $k = Marshal::fromC($c_k, count($k));
        $y_new = Marshal::fromC($c_y_new, count($y_new));
        $err = Marshal::fromC($c_err, count($err));
    }

    /** Call rm_ode_initial_step. */
    public static function initialStep(callable $f, float $t0, float $t1, array $y, array $f0, int $n, int $q, Options $options, array &$work): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_f0 = Marshal::toC($c, 'double', $f0);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('double[1]');
        $status = $c->rm_ode_initial_step($c_f, null, $t0, $t1, $c_y, $c_f0, $n, $q, $c_options, $c_work, count($work), $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $work = Marshal::fromC($c_work, count($work));
        return (float) $c_out[0];
    }

    /** Call rm_ode_solve. */
    public static function solve(int $method, callable $f, float $t0, float $t1, array &$y, int $n, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve($method, $c_f, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_with. */
    public static function solveWith(int $method, callable $f, callable $observe, float $t0, float $t1, array &$y, int $n, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_observe = Callbacks::rm_ode_observer($observe, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve_with($method, $c_f, $c_observe, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_fixed. */
    public static function solveFixed(int $method, callable $f, float $t0, float $t1, int $steps, array &$y, int $n, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve_fixed($method, $c_f, null, $t0, $t1, $steps, $c_y, $n, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_lu_factor_f32. */
    public static function luFactorF32(array &$a, int $n, array &$pivots): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'float', $a);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $status = $c->rm_ode_lu_factor_f32($c_a, count($a), $n, $c_pivots, count($pivots), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $a = Marshal::fromC($c_a, count($a));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
    }

    /** Call rm_ode_lu_solve_f32. */
    public static function luSolveF32(array $a, int $n, array $pivots, array &$b): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'float', $a);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_b = Marshal::toC($c, 'float', $b);
        $status = $c->rm_ode_lu_solve_f32($c_a, count($a), $n, $c_pivots, count($pivots), $c_b, count($b), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $b = Marshal::fromC($c_b, count($b));
    }

    /** Call rm_ode_step_f32. */
    public static function stepF32(int $method, callable $f, float $t, float $h, array $y, int $n, array &$k, array &$y_new, array &$err): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_k = Marshal::toC($c, 'float', $k);
        $c_y_new = Marshal::toC($c, 'float', $y_new);
        $c_err = Marshal::toC($c, 'float', $err);
        $status = $c->rm_ode_step_f32($method, $c_f, null, $t, $h, $c_y, $n, $c_k, count($k), $c_y_new, $c_err, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $k = Marshal::fromC($c_k, count($k));
        $y_new = Marshal::fromC($c_y_new, count($y_new));
        $err = Marshal::fromC($c_err, count($err));
    }

    /** Call rm_ode_initial_step_f32. */
    public static function initialStepF32(callable $f, float $t0, float $t1, array $y, array $f0, int $n, int $q, Options $options, array &$work): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_f0 = Marshal::toC($c, 'float', $f0);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('float[1]');
        $status = $c->rm_ode_initial_step_f32($c_f, null, $t0, $t1, $c_y, $c_f0, $n, $q, $c_options, $c_work, count($work), $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $work = Marshal::fromC($c_work, count($work));
        return (float) $c_out[0];
    }

    /** Call rm_ode_solve_f32. */
    public static function solveF32(int $method, callable $f, float $t0, float $t1, array &$y, int $n, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve_f32($method, $c_f, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_with_f32. */
    public static function solveWithF32(int $method, callable $f, callable $observe, float $t0, float $t1, array &$y, int $n, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_observe = Callbacks::rm_ode_observer_f32($observe, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve_with_f32($method, $c_f, $c_observe, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_fixed_f32. */
    public static function solveFixedF32(int $method, callable $f, float $t0, float $t1, int $steps, array &$y, int $n, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve_fixed_f32($method, $c_f, null, $t0, $t1, $steps, $c_y, $n, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_dense. */
    public static function solveDense(int $method, callable $f, float $t0, array &$y, int $n, array $t_out, array &$y_out, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_t_out = Marshal::toC($c, 'double', $t_out);
        $c_y_out = Marshal::toC($c, 'double', $y_out);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve_dense($method, $c_f, null, $t0, $c_y, $n, $c_t_out, count($t_out), $c_y_out, count($y_out), $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $y_out = Marshal::fromC($c_y_out, count($y_out));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_event. */
    public static function solveEvent(int $method, callable $f, callable $g, float $t0, float $t1, array &$y, int $n, Options $options, array &$work): Event
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_g = Callbacks::rm_ode_event_fn($g, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('rm_ode_event');
        $status = $c->rm_ode_solve_event($method, $c_f, $c_g, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::eventOf($c_out);
    }

    /** Call rm_ode_rosenbrock23_step. */
    public static function rosenbrock23Step(callable $f, callable $jac, float $t, float $h, array $y, int $n, array &$out, array &$work, array &$pivots): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_jac = Callbacks::rm_ode_jac($jac, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_out = Marshal::toC($c, 'double', $out);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $status = $c->rm_ode_rosenbrock23_step($c_f, $c_jac, null, $t, $h, $c_y, $n, $c_out, count($out), $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $out = Marshal::fromC($c_out, count($out));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
    }

    /** Call rm_ode_rosenbrock23. */
    public static function rosenbrock23(callable $f, callable $jac, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_jac = Callbacks::rm_ode_jac($jac, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_rosenbrock23($c_f, $c_jac, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_dense_f32. */
    public static function solveDenseF32(int $method, callable $f, float $t0, array &$y, int $n, array $t_out, array &$y_out, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_t_out = Marshal::toC($c, 'float', $t_out);
        $c_y_out = Marshal::toC($c, 'float', $y_out);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve_dense_f32($method, $c_f, null, $t0, $c_y, $n, $c_t_out, count($t_out), $c_y_out, count($y_out), $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $y_out = Marshal::fromC($c_y_out, count($y_out));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_event_f32. */
    public static function solveEventF32(int $method, callable $f, callable $g, float $t0, float $t1, array &$y, int $n, Options $options, array &$work): Event
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_g = Callbacks::rm_ode_event_fn_f32($g, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('rm_ode_event_f32');
        $status = $c->rm_ode_solve_event_f32($method, $c_f, $c_g, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::eventOf($c_out);
    }

    /** Call rm_ode_rosenbrock23_step_f32. */
    public static function rosenbrock23StepF32(callable $f, callable $jac, float $t, float $h, array $y, int $n, array &$out, array &$work, array &$pivots): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_jac_f32($jac, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_out = Marshal::toC($c, 'float', $out);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $status = $c->rm_ode_rosenbrock23_step_f32($c_f, $c_jac, null, $t, $h, $c_y, $n, $c_out, count($out), $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $out = Marshal::fromC($c_out, count($out));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
    }

    /** Call rm_ode_rosenbrock23_f32. */
    public static function rosenbrock23F32(callable $f, callable $jac, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_jac_f32($jac, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_rosenbrock23_f32($c_f, $c_jac, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_integral. */
    public static function solveIntegral(int $method, callable $f, float $t0, float $t1, array &$y, int $n, array &$integral, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_integral = Marshal::toC($c, 'double', $integral);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve_integral($method, $c_f, null, $t0, $t1, $c_y, $n, $c_integral, count($integral), $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $integral = Marshal::fromC($c_integral, count($integral));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_event_dir. */
    public static function solveEventDir(int $method, callable $f, callable $g, float $t0, float $t1, array &$y, int $n, Options $options, int $direction, array &$work): Event
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_g = Callbacks::rm_ode_event_fn($g, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('rm_ode_event');
        $status = $c->rm_ode_solve_event_dir($method, $c_f, $c_g, null, $t0, $t1, $c_y, $n, $c_options, $direction, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::eventOf($c_out);
    }

    /** Call rm_ode_solve_fixed_richardson. */
    public static function solveFixedRichardson(int $method, callable $f, float $t0, float $t1, int $steps, array &$y, int $n, array &$err, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_err = Marshal::toC($c, 'double', $err);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve_fixed_richardson($method, $c_f, null, $t0, $t1, $steps, $c_y, $n, $c_err, count($err), $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $err = Marshal::fromC($c_err, count($err));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_integral_f32. */
    public static function solveIntegralF32(int $method, callable $f, float $t0, float $t1, array &$y, int $n, array &$integral, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_integral = Marshal::toC($c, 'float', $integral);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve_integral_f32($method, $c_f, null, $t0, $t1, $c_y, $n, $c_integral, count($integral), $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $integral = Marshal::fromC($c_integral, count($integral));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_solve_event_dir_f32. */
    public static function solveEventDirF32(int $method, callable $f, callable $g, float $t0, float $t1, array &$y, int $n, Options $options, int $direction, array &$work): Event
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_g = Callbacks::rm_ode_event_fn_f32($g, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('rm_ode_event_f32');
        $status = $c->rm_ode_solve_event_dir_f32($method, $c_f, $c_g, null, $t0, $t1, $c_y, $n, $c_options, $direction, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::eventOf($c_out);
    }

    /** Call rm_ode_solve_fixed_richardson_f32. */
    public static function solveFixedRichardsonF32(int $method, callable $f, float $t0, float $t1, int $steps, array &$y, int $n, array &$err, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_err = Marshal::toC($c, 'float', $err);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_solve_fixed_richardson_f32($method, $c_f, null, $t0, $t1, $steps, $c_y, $n, $c_err, count($err), $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $err = Marshal::fromC($c_err, count($err));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dop853_work_len. */
    public static function dop853WorkLen(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_dop853_work_len($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_dop853_step. */
    public static function dop853Step(callable $f, float $t, float $h, array $y, int $n, array &$k, array &$y_new, array &$err5, array &$err3): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_k = Marshal::toC($c, 'double', $k);
        $c_y_new = Marshal::toC($c, 'double', $y_new);
        $c_err5 = Marshal::toC($c, 'double', $err5);
        $c_err3 = Marshal::toC($c, 'double', $err3);
        $status = $c->rm_ode_dop853_step($c_f, null, $t, $h, $c_y, $n, $c_k, count($k), $c_y_new, $c_err5, $c_err3, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $k = Marshal::fromC($c_k, count($k));
        $y_new = Marshal::fromC($c_y_new, count($y_new));
        $err5 = Marshal::fromC($c_err5, count($err5));
        $err3 = Marshal::fromC($c_err3, count($err3));
    }

    /** Call rm_ode_dop853_error_norm. */
    public static function dop853ErrorNorm(array $err5, array $err3, array $y0, array $y1, int $n, float $atol, float $rtol): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_err5 = Marshal::toC($c, 'double', $err5);
        $c_err3 = Marshal::toC($c, 'double', $err3);
        $c_y0 = Marshal::toC($c, 'double', $y0);
        $c_y1 = Marshal::toC($c, 'double', $y1);
        $c_out = $c->new('double[1]');
        $status = $c->rm_ode_dop853_error_norm($c_err5, $c_err3, $c_y0, $c_y1, $n, $atol, $rtol, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (float) $c_out[0];
    }

    /** Call rm_ode_dop853_dense_prepare. */
    public static function dop853DensePrepare(callable $f, float $t, float $h, array $y, int $n, array $y_new, array &$k, array &$rc): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_y_new = Marshal::toC($c, 'double', $y_new);
        $c_k = Marshal::toC($c, 'double', $k);
        $c_rc = Marshal::toC($c, 'double', $rc);
        $status = $c->rm_ode_dop853_dense_prepare($c_f, null, $t, $h, $c_y, $n, $c_y_new, $c_k, count($k), $c_rc, count($rc), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $k = Marshal::fromC($c_k, count($k));
        $rc = Marshal::fromC($c_rc, count($rc));
    }

    /** Call rm_ode_dop853_dense_eval. */
    public static function dop853DenseEval(float $t0, float $h, array $y0, int $n, array $rc, float $t, array &$out): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_y0 = Marshal::toC($c, 'double', $y0);
        $c_rc = Marshal::toC($c, 'double', $rc);
        $c_out = Marshal::toC($c, 'double', $out);
        $status = $c->rm_ode_dop853_dense_eval($t0, $h, $c_y0, $n, $c_rc, count($rc), $t, $c_out, count($out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $out = Marshal::fromC($c_out, count($out));
    }

    /** Call rm_ode_dop853_solve. */
    public static function dop853Solve(callable $f, float $t0, float $t1, array &$y, int $n, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dop853_solve($c_f, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dop853_solve_dense. */
    public static function dop853SolveDense(callable $f, float $t0, array &$y, int $n, array $t_out, array &$y_out, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_t_out = Marshal::toC($c, 'double', $t_out);
        $c_y_out = Marshal::toC($c, 'double', $y_out);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dop853_solve_dense($c_f, null, $t0, $c_y, $n, $c_t_out, count($t_out), $c_y_out, count($y_out), $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $y_out = Marshal::fromC($c_y_out, count($y_out));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dop853_solve_event. */
    public static function dop853SolveEvent(callable $f, callable $g, float $t0, float $t1, array &$y, int $n, Options $options, array &$work): Event
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_g = Callbacks::rm_ode_event_fn($g, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('rm_ode_event');
        $status = $c->rm_ode_dop853_solve_event($c_f, $c_g, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::eventOf($c_out);
    }

    /** Call rm_ode_dop853_step_f32. */
    public static function dop853StepF32(callable $f, float $t, float $h, array $y, int $n, array &$k, array &$y_new, array &$err5, array &$err3): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_k = Marshal::toC($c, 'float', $k);
        $c_y_new = Marshal::toC($c, 'float', $y_new);
        $c_err5 = Marshal::toC($c, 'float', $err5);
        $c_err3 = Marshal::toC($c, 'float', $err3);
        $status = $c->rm_ode_dop853_step_f32($c_f, null, $t, $h, $c_y, $n, $c_k, count($k), $c_y_new, $c_err5, $c_err3, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $k = Marshal::fromC($c_k, count($k));
        $y_new = Marshal::fromC($c_y_new, count($y_new));
        $err5 = Marshal::fromC($c_err5, count($err5));
        $err3 = Marshal::fromC($c_err3, count($err3));
    }

    /** Call rm_ode_dop853_error_norm_f32. */
    public static function dop853ErrorNormF32(array $err5, array $err3, array $y0, array $y1, int $n, float $atol, float $rtol): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_err5 = Marshal::toC($c, 'float', $err5);
        $c_err3 = Marshal::toC($c, 'float', $err3);
        $c_y0 = Marshal::toC($c, 'float', $y0);
        $c_y1 = Marshal::toC($c, 'float', $y1);
        $c_out = $c->new('float[1]');
        $status = $c->rm_ode_dop853_error_norm_f32($c_err5, $c_err3, $c_y0, $c_y1, $n, $atol, $rtol, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (float) $c_out[0];
    }

    /** Call rm_ode_dop853_dense_prepare_f32. */
    public static function dop853DensePrepareF32(callable $f, float $t, float $h, array $y, int $n, array $y_new, array &$k, array &$rc): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_y_new = Marshal::toC($c, 'float', $y_new);
        $c_k = Marshal::toC($c, 'float', $k);
        $c_rc = Marshal::toC($c, 'float', $rc);
        $status = $c->rm_ode_dop853_dense_prepare_f32($c_f, null, $t, $h, $c_y, $n, $c_y_new, $c_k, count($k), $c_rc, count($rc), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $k = Marshal::fromC($c_k, count($k));
        $rc = Marshal::fromC($c_rc, count($rc));
    }

    /** Call rm_ode_dop853_dense_eval_f32. */
    public static function dop853DenseEvalF32(float $t0, float $h, array $y0, int $n, array $rc, float $t, array &$out): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_y0 = Marshal::toC($c, 'float', $y0);
        $c_rc = Marshal::toC($c, 'float', $rc);
        $c_out = Marshal::toC($c, 'float', $out);
        $status = $c->rm_ode_dop853_dense_eval_f32($t0, $h, $c_y0, $n, $c_rc, count($rc), $t, $c_out, count($out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $out = Marshal::fromC($c_out, count($out));
    }

    /** Call rm_ode_dop853_solve_f32. */
    public static function dop853SolveF32(callable $f, float $t0, float $t1, array &$y, int $n, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dop853_solve_f32($c_f, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dop853_solve_dense_f32. */
    public static function dop853SolveDenseF32(callable $f, float $t0, array &$y, int $n, array $t_out, array &$y_out, Options $options, array &$work): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_t_out = Marshal::toC($c, 'float', $t_out);
        $c_y_out = Marshal::toC($c, 'float', $y_out);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dop853_solve_dense_f32($c_f, null, $t0, $c_y, $n, $c_t_out, count($t_out), $c_y_out, count($y_out), $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $y_out = Marshal::fromC($c_y_out, count($y_out));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dop853_solve_event_f32. */
    public static function dop853SolveEventF32(callable $f, callable $g, float $t0, float $t1, array &$y, int $n, Options $options, array &$work): Event
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_g = Callbacks::rm_ode_event_fn_f32($g, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('rm_ode_event_f32');
        $status = $c->rm_ode_dop853_solve_event_f32($c_f, $c_g, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        return Marshal::eventOf($c_out);
    }

    /** Call rm_ode_radau5_work_len. */
    public static function radau5WorkLen(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_radau5_work_len($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_radau5_fd_work_len. */
    public static function radau5FdWorkLen(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_radau5_fd_work_len($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_radau5_tableau. */
    public static function radau5Tableau(array &$c, array &$a): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_c = Marshal::toC($c, 'double', $c);
        $c_a = Marshal::toC($c, 'double', $a);
        $status = $c->rm_ode_radau5_tableau($c_c, $c_a, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $c = Marshal::fromC($c_c, count($c));
        $a = Marshal::fromC($c_a, count($a));
    }

    /** Call rm_ode_radau5_interp. */
    public static function radau5Interp(float $theta, array $y0, array $z, array &$out): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_y0 = Marshal::toC($c, 'double', $y0);
        $c_z = Marshal::toC($c, 'double', $z);
        $c_out = Marshal::toC($c, 'double', $out);
        $status = $c->rm_ode_radau5_interp($theta, $c_y0, count($y0), $c_z, count($z), $c_out, count($out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $out = Marshal::fromC($c_out, count($out));
    }

    /** Call rm_ode_radau5. */
    public static function radau5(callable $f, callable $jac, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian($jac, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_radau5($c_f, $c_jac, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_radau5_observe. */
    public static function radau5Observe(callable $f, callable $jac, callable $observe, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian($jac, $trap);
        $c_observe = Callbacks::rm_ode_radau_observer($observe, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_radau5_observe($c_f, $c_jac, $c_observe, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_radau5_mass. */
    public static function radau5Mass(callable $f, callable $jac, array $mass, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian($jac, $trap);
        $c_mass = Marshal::toC($c, 'double', $mass);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_radau5_mass($c_f, $c_jac, $c_mass, count($mass), null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_radau5_fd. */
    public static function radau5Fd(callable $f, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_radau5_fd($c_f, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_radau5_mass_fd. */
    public static function radau5MassFd(callable $f, array $mass, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_mass = Marshal::toC($c, 'double', $mass);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_radau5_mass_fd($c_f, $c_mass, count($mass), null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_bdf_work_len. */
    public static function bdfWorkLen(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_bdf_work_len($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_bdf_fd_work_len. */
    public static function bdfFdWorkLen(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_bdf_fd_work_len($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_bdf_band_work_len. */
    public static function bdfBandWorkLen(int $n, int $kl, int $ku): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_bdf_band_work_len($n, $kl, $ku, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_bdf_interp. */
    public static function bdfInterp(float $s, int $order, array $d, array &$out): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_d = Marshal::toC($c, 'double', $d);
        $c_out = Marshal::toC($c, 'double', $out);
        $status = $c->rm_ode_bdf_interp($s, $order, $c_d, count($d), $c_out, count($out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $out = Marshal::fromC($c_out, count($out));
    }

    /** Call rm_ode_bdf. */
    public static function bdf(callable $f, callable $jac, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian($jac, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_bdf($c_f, $c_jac, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_bdf_observe. */
    public static function bdfObserve(callable $f, callable $jac, callable $observe, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian($jac, $trap);
        $c_observe = Callbacks::rm_ode_bdf_observer($observe, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_bdf_observe($c_f, $c_jac, $c_observe, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_bdf_fd. */
    public static function bdfFd(callable $f, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_bdf_fd($c_f, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_bdf_band. */
    public static function bdfBand(callable $f, callable $jac, int $kl, int $ku, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian($jac, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_bdf_band($c_f, $c_jac, null, $kl, $ku, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_bdf_fixed. */
    public static function bdfFixed(int $order, int $steps, callable $f, callable $jac, float $t0, float $h, array $hist, array &$y, int $n, array &$work, array &$pivots): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian($jac, $trap);
        $c_hist = Marshal::toC($c, 'double', $hist);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $status = $c->rm_ode_bdf_fixed($order, $steps, $c_f, $c_jac, null, $t0, $h, $c_hist, count($hist), $c_y, $n, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
    }

    /** Call rm_ode_radau5_work_len_f32. */
    public static function radau5WorkLenF32(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_radau5_work_len_f32($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_radau5_fd_work_len_f32. */
    public static function radau5FdWorkLenF32(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_radau5_fd_work_len_f32($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_radau5_tableau_f32. */
    public static function radau5TableauF32(array &$c, array &$a): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_c = Marshal::toC($c, 'float', $c);
        $c_a = Marshal::toC($c, 'float', $a);
        $status = $c->rm_ode_radau5_tableau_f32($c_c, $c_a, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $c = Marshal::fromC($c_c, count($c));
        $a = Marshal::fromC($c_a, count($a));
    }

    /** Call rm_ode_radau5_interp_f32. */
    public static function radau5InterpF32(float $theta, array $y0, array $z, array &$out): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_y0 = Marshal::toC($c, 'float', $y0);
        $c_z = Marshal::toC($c, 'float', $z);
        $c_out = Marshal::toC($c, 'float', $out);
        $status = $c->rm_ode_radau5_interp_f32($theta, $c_y0, count($y0), $c_z, count($z), $c_out, count($out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $out = Marshal::fromC($c_out, count($out));
    }

    /** Call rm_ode_radau5_f32. */
    public static function radau5F32(callable $f, callable $jac, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian_f32($jac, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_radau5_f32($c_f, $c_jac, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_radau5_observe_f32. */
    public static function radau5ObserveF32(callable $f, callable $jac, callable $observe, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian_f32($jac, $trap);
        $c_observe = Callbacks::rm_ode_radau_observer_f32($observe, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_radau5_observe_f32($c_f, $c_jac, $c_observe, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_radau5_mass_f32. */
    public static function radau5MassF32(callable $f, callable $jac, array $mass, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian_f32($jac, $trap);
        $c_mass = Marshal::toC($c, 'float', $mass);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_radau5_mass_f32($c_f, $c_jac, $c_mass, count($mass), null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_radau5_fd_f32. */
    public static function radau5FdF32(callable $f, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_radau5_fd_f32($c_f, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_radau5_mass_fd_f32. */
    public static function radau5MassFdF32(callable $f, array $mass, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_mass = Marshal::toC($c, 'float', $mass);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_radau5_mass_fd_f32($c_f, $c_mass, count($mass), null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_bdf_work_len_f32. */
    public static function bdfWorkLenF32(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_bdf_work_len_f32($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_bdf_fd_work_len_f32. */
    public static function bdfFdWorkLenF32(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_bdf_fd_work_len_f32($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_bdf_band_work_len_f32. */
    public static function bdfBandWorkLenF32(int $n, int $kl, int $ku): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_bdf_band_work_len_f32($n, $kl, $ku, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_bdf_interp_f32. */
    public static function bdfInterpF32(float $s, int $order, array $d, array &$out): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_d = Marshal::toC($c, 'float', $d);
        $c_out = Marshal::toC($c, 'float', $out);
        $status = $c->rm_ode_bdf_interp_f32($s, $order, $c_d, count($d), $c_out, count($out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $out = Marshal::fromC($c_out, count($out));
    }

    /** Call rm_ode_bdf_f32. */
    public static function bdfF32(callable $f, callable $jac, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian_f32($jac, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_bdf_f32($c_f, $c_jac, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_bdf_observe_f32. */
    public static function bdfObserveF32(callable $f, callable $jac, callable $observe, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian_f32($jac, $trap);
        $c_observe = Callbacks::rm_ode_bdf_observer_f32($observe, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_bdf_observe_f32($c_f, $c_jac, $c_observe, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_bdf_fd_f32. */
    public static function bdfFdF32(callable $f, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_bdf_fd_f32($c_f, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_bdf_band_f32. */
    public static function bdfBandF32(callable $f, callable $jac, int $kl, int $ku, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian_f32($jac, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_bdf_band_f32($c_f, $c_jac, null, $kl, $ku, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_bdf_fixed_f32. */
    public static function bdfFixedF32(int $order, int $steps, callable $f, callable $jac, float $t0, float $h, array $hist, array &$y, int $n, array &$work, array &$pivots): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_jacobian_f32($jac, $trap);
        $c_hist = Marshal::toC($c, 'float', $hist);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $status = $c->rm_ode_bdf_fixed_f32($order, $steps, $c_f, $c_jac, null, $t0, $h, $c_hist, count($hist), $c_y, $n, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
    }

    /** Call rm_ode_dae_work_len. */
    public static function daeWorkLen(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_dae_work_len($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_dae_fd_work_len. */
    public static function daeFdWorkLen(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_dae_fd_work_len($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_dae_band_work_len. */
    public static function daeBandWorkLen(int $n, int $kl, int $ku): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_dae_band_work_len($n, $kl, $ku, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_dae_consistent_start_work_len. */
    public static function daeConsistentStartWorkLen(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_dae_consistent_start_work_len($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_dae_consistent_start_fd_work_len. */
    public static function daeConsistentStartFdWorkLen(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_dae_consistent_start_fd_work_len($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_dae. */
    public static function dae(callable $f, callable $jac, float $t0, float $t1, array &$y, array &$yp, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual($f, $trap);
        $c_jac = Callbacks::rm_ode_dae_jacobian($jac, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_yp = Marshal::toC($c, 'double', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae($c_f, $c_jac, null, $t0, $t1, $c_y, $c_yp, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_observe. */
    public static function daeObserve(callable $f, callable $jac, callable $observe, float $t0, float $t1, array &$y, array &$yp, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual($f, $trap);
        $c_jac = Callbacks::rm_ode_dae_jacobian($jac, $trap);
        $c_observe = Callbacks::rm_ode_bdf_observer($observe, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_yp = Marshal::toC($c, 'double', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_observe($c_f, $c_jac, $c_observe, null, $t0, $t1, $c_y, $c_yp, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_differential. */
    public static function daeDifferential(callable $f, callable $jac, mixed $differential, float $t0, float $t1, array &$y, array &$yp, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual($f, $trap);
        $c_jac = Callbacks::rm_ode_dae_jacobian($jac, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_yp = Marshal::toC($c, 'double', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_differential($c_f, $c_jac, null, $differential, count($differential), $t0, $t1, $c_y, $c_yp, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_fd. */
    public static function daeFd(callable $f, float $t0, float $t1, array &$y, array &$yp, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_yp = Marshal::toC($c, 'double', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_fd($c_f, null, $t0, $t1, $c_y, $c_yp, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_band. */
    public static function daeBand(callable $f, callable $jac, int $kl, int $ku, float $t0, float $t1, array &$y, array &$yp, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual($f, $trap);
        $c_jac = Callbacks::rm_ode_dae_jacobian($jac, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_yp = Marshal::toC($c, 'double', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_band($c_f, $c_jac, null, $kl, $ku, $t0, $t1, $c_y, $c_yp, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_consistent_start. */
    public static function daeConsistentStart(callable $f, callable $jac, float $t0, array &$y, array &$yp, int $n, mixed $differential, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual($f, $trap);
        $c_jac = Callbacks::rm_ode_dae_jacobian($jac, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_yp = Marshal::toC($c, 'double', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_consistent_start($c_f, $c_jac, null, $t0, $c_y, $c_yp, $n, $differential, count($differential), $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_consistent_start_fd. */
    public static function daeConsistentStartFd(callable $f, float $t0, array &$y, array &$yp, int $n, mixed $differential, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_yp = Marshal::toC($c, 'double', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_consistent_start_fd($c_f, null, $t0, $c_y, $c_yp, $n, $differential, count($differential), $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_work_len_f32. */
    public static function daeWorkLenF32(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_dae_work_len_f32($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_dae_fd_work_len_f32. */
    public static function daeFdWorkLenF32(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_dae_fd_work_len_f32($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_dae_band_work_len_f32. */
    public static function daeBandWorkLenF32(int $n, int $kl, int $ku): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_dae_band_work_len_f32($n, $kl, $ku, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_dae_consistent_start_work_len_f32. */
    public static function daeConsistentStartWorkLenF32(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_dae_consistent_start_work_len_f32($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_dae_consistent_start_fd_work_len_f32. */
    public static function daeConsistentStartFdWorkLenF32(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_dae_consistent_start_fd_work_len_f32($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_dae_f32. */
    public static function daeF32(callable $f, callable $jac, float $t0, float $t1, array &$y, array &$yp, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_dae_jacobian_f32($jac, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_yp = Marshal::toC($c, 'float', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_f32($c_f, $c_jac, null, $t0, $t1, $c_y, $c_yp, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_observe_f32. */
    public static function daeObserveF32(callable $f, callable $jac, callable $observe, float $t0, float $t1, array &$y, array &$yp, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_dae_jacobian_f32($jac, $trap);
        $c_observe = Callbacks::rm_ode_bdf_observer_f32($observe, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_yp = Marshal::toC($c, 'float', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_observe_f32($c_f, $c_jac, $c_observe, null, $t0, $t1, $c_y, $c_yp, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_differential_f32. */
    public static function daeDifferentialF32(callable $f, callable $jac, mixed $differential, float $t0, float $t1, array &$y, array &$yp, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_dae_jacobian_f32($jac, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_yp = Marshal::toC($c, 'float', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_differential_f32($c_f, $c_jac, null, $differential, count($differential), $t0, $t1, $c_y, $c_yp, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_fd_f32. */
    public static function daeFdF32(callable $f, float $t0, float $t1, array &$y, array &$yp, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_yp = Marshal::toC($c, 'float', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_fd_f32($c_f, null, $t0, $t1, $c_y, $c_yp, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_band_f32. */
    public static function daeBandF32(callable $f, callable $jac, int $kl, int $ku, float $t0, float $t1, array &$y, array &$yp, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_dae_jacobian_f32($jac, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_yp = Marshal::toC($c, 'float', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_band_f32($c_f, $c_jac, null, $kl, $ku, $t0, $t1, $c_y, $c_yp, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_consistent_start_f32. */
    public static function daeConsistentStartF32(callable $f, callable $jac, float $t0, array &$y, array &$yp, int $n, mixed $differential, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual_f32($f, $trap);
        $c_jac = Callbacks::rm_ode_dae_jacobian_f32($jac, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_yp = Marshal::toC($c, 'float', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_consistent_start_f32($c_f, $c_jac, null, $t0, $c_y, $c_yp, $n, $differential, count($differential), $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_dae_consistent_start_fd_f32. */
    public static function daeConsistentStartFdF32(callable $f, float $t0, array &$y, array &$yp, int $n, mixed $differential, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_residual_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_yp = Marshal::toC($c, 'float', $yp);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_dae_consistent_start_fd_f32($c_f, null, $t0, $c_y, $c_yp, $n, $differential, count($differential), $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $yp = Marshal::fromC($c_yp, count($yp));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_richardson_work_len. */
    public static function richardsonWorkLen(int $stages, int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_richardson_work_len($stages, $n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_error_kind. */
    public static function errorKind(int $code): int
    {
        $c = Library::ffi();
        return (int) $c->rm_ode_error_kind($code);
    }

    /** Call rm_ode_error_kind_name. */
    public static function errorKindName(int $code): string
    {
        $c = Library::ffi();
        return \FFI::string($c->rm_ode_error_kind_name($code));
    }

    /** Call rm_ode_version. */
    public static function version(): string
    {
        $c = Library::ffi();
        return \FFI::string($c->rm_ode_version());
    }

    /** Call rm_ode_band_len. */
    public static function bandLen(int $n, int $kl, int $ku): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_band_len($n, $kl, $ku, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_rosenbrock23_fd_work_len. */
    public static function rosenbrock23FdWorkLen(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_rosenbrock23_fd_work_len($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_band_lu_factor. */
    public static function bandLuFactor(array &$ab, int $n, int $kl, int $ku, array &$pivots): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_ab = Marshal::toC($c, 'double', $ab);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $status = $c->rm_ode_band_lu_factor($c_ab, count($ab), $n, $kl, $ku, $c_pivots, count($pivots), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $ab = Marshal::fromC($c_ab, count($ab));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
    }

    /** Call rm_ode_band_lu_solve. */
    public static function bandLuSolve(array $ab, int $n, int $kl, int $ku, array $pivots, array &$b): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_ab = Marshal::toC($c, 'double', $ab);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_b = Marshal::toC($c, 'double', $b);
        $status = $c->rm_ode_band_lu_solve($c_ab, count($ab), $n, $kl, $ku, $c_pivots, count($pivots), $c_b, count($b), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $b = Marshal::fromC($c_b, count($b));
    }

    /** Call rm_ode_lu_det. */
    public static function luDet(array $a, int $n, array $pivots): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'double', $a);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('double[1]');
        $status = $c->rm_ode_lu_det($c_a, count($a), $n, $c_pivots, count($pivots), $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (float) $c_out[0];
    }

    /** Call rm_ode_lu_solve_transpose. */
    public static function luSolveTranspose(array $a, int $n, array $pivots, array &$b): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'double', $a);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_b = Marshal::toC($c, 'double', $b);
        $status = $c->rm_ode_lu_solve_transpose($c_a, count($a), $n, $c_pivots, count($pivots), $c_b, count($b), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $b = Marshal::fromC($c_b, count($b));
    }

    /** Call rm_ode_band_lu_det. */
    public static function bandLuDet(array $ab, int $n, int $kl, int $ku, array $pivots): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_ab = Marshal::toC($c, 'double', $ab);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('double[1]');
        $status = $c->rm_ode_band_lu_det($c_ab, count($ab), $n, $kl, $ku, $c_pivots, count($pivots), $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (float) $c_out[0];
    }

    /** Call rm_ode_matrix_norm1. */
    public static function matrixNorm1(array $a, int $n): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'double', $a);
        $c_out = $c->new('double[1]');
        $status = $c->rm_ode_matrix_norm1($c_a, count($a), $n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (float) $c_out[0];
    }

    /** Call rm_ode_lu_rcond1. */
    public static function luRcond1(array $a, int $n, array $pivots, float $anorm, array &$work): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'double', $a);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_out = $c->new('double[1]');
        $status = $c->rm_ode_lu_rcond1($c_a, count($a), $n, $c_pivots, count($pivots), $anorm, $c_work, count($work), $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $work = Marshal::fromC($c_work, count($work));
        return (float) $c_out[0];
    }

    /** Call rm_ode_fd_jacobian. */
    public static function fdJacobian(callable $f, float $t, array $y, int $n, array $f0, array &$jy, array &$jt, array &$work): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_f0 = Marshal::toC($c, 'double', $f0);
        $c_jy = Marshal::toC($c, 'double', $jy);
        $c_jt = Marshal::toC($c, 'double', $jt);
        $c_work = Marshal::toC($c, 'double', $work);
        $status = $c->rm_ode_fd_jacobian($c_f, null, $t, $c_y, $n, $c_f0, count($f0), $c_jy, count($jy), $c_jt, count($jt), $c_work, count($work), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $jy = Marshal::fromC($c_jy, count($jy));
        $jt = Marshal::fromC($c_jt, count($jt));
        $work = Marshal::fromC($c_work, count($work));
    }

    /** Call rm_ode_rosenbrock23_fd. */
    public static function rosenbrock23Fd(callable $f, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs($f, $trap);
        $c_y = Marshal::toC($c, 'double', $y);
        $c_options = Marshal::options($c, 'rm_ode_options', 'double', $options, $keep);
        $c_work = Marshal::toC($c, 'double', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_rosenbrock23_fd($c_f, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_band_len_f32. */
    public static function bandLenF32(int $n, int $kl, int $ku): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_band_len_f32($n, $kl, $ku, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_rosenbrock23_fd_work_len_f32. */
    public static function rosenbrock23FdWorkLenF32(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_rosenbrock23_fd_work_len_f32($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }

    /** Call rm_ode_band_lu_factor_f32. */
    public static function bandLuFactorF32(array &$ab, int $n, int $kl, int $ku, array &$pivots): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_ab = Marshal::toC($c, 'float', $ab);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $status = $c->rm_ode_band_lu_factor_f32($c_ab, count($ab), $n, $kl, $ku, $c_pivots, count($pivots), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $ab = Marshal::fromC($c_ab, count($ab));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
    }

    /** Call rm_ode_band_lu_solve_f32. */
    public static function bandLuSolveF32(array $ab, int $n, int $kl, int $ku, array $pivots, array &$b): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_ab = Marshal::toC($c, 'float', $ab);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_b = Marshal::toC($c, 'float', $b);
        $status = $c->rm_ode_band_lu_solve_f32($c_ab, count($ab), $n, $kl, $ku, $c_pivots, count($pivots), $c_b, count($b), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $b = Marshal::fromC($c_b, count($b));
    }

    /** Call rm_ode_lu_det_f32. */
    public static function luDetF32(array $a, int $n, array $pivots): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'float', $a);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('float[1]');
        $status = $c->rm_ode_lu_det_f32($c_a, count($a), $n, $c_pivots, count($pivots), $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (float) $c_out[0];
    }

    /** Call rm_ode_lu_solve_transpose_f32. */
    public static function luSolveTransposeF32(array $a, int $n, array $pivots, array &$b): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'float', $a);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_b = Marshal::toC($c, 'float', $b);
        $status = $c->rm_ode_lu_solve_transpose_f32($c_a, count($a), $n, $c_pivots, count($pivots), $c_b, count($b), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $b = Marshal::fromC($c_b, count($b));
    }

    /** Call rm_ode_band_lu_det_f32. */
    public static function bandLuDetF32(array $ab, int $n, int $kl, int $ku, array $pivots): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_ab = Marshal::toC($c, 'float', $ab);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('float[1]');
        $status = $c->rm_ode_band_lu_det_f32($c_ab, count($ab), $n, $kl, $ku, $c_pivots, count($pivots), $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (float) $c_out[0];
    }

    /** Call rm_ode_matrix_norm1_f32. */
    public static function matrixNorm1F32(array $a, int $n): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'float', $a);
        $c_out = $c->new('float[1]');
        $status = $c->rm_ode_matrix_norm1_f32($c_a, count($a), $n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (float) $c_out[0];
    }

    /** Call rm_ode_lu_rcond1_f32. */
    public static function luRcond1F32(array $a, int $n, array $pivots, float $anorm, array &$work): float
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_a = Marshal::toC($c, 'float', $a);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_out = $c->new('float[1]');
        $status = $c->rm_ode_lu_rcond1_f32($c_a, count($a), $n, $c_pivots, count($pivots), $anorm, $c_work, count($work), $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $work = Marshal::fromC($c_work, count($work));
        return (float) $c_out[0];
    }

    /** Call rm_ode_fd_jacobian_f32. */
    public static function fdJacobianF32(callable $f, float $t, array $y, int $n, array $f0, array &$jy, array &$jt, array &$work): void
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_f0 = Marshal::toC($c, 'float', $f0);
        $c_jy = Marshal::toC($c, 'float', $jy);
        $c_jt = Marshal::toC($c, 'float', $jt);
        $c_work = Marshal::toC($c, 'float', $work);
        $status = $c->rm_ode_fd_jacobian_f32($c_f, null, $t, $c_y, $n, $c_f0, count($f0), $c_jy, count($jy), $c_jt, count($jt), $c_work, count($work), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $jy = Marshal::fromC($c_jy, count($jy));
        $jt = Marshal::fromC($c_jt, count($jt));
        $work = Marshal::fromC($c_work, count($work));
    }

    /** Call rm_ode_rosenbrock23_fd_f32. */
    public static function rosenbrock23FdF32(callable $f, float $t0, float $t1, array &$y, int $n, Options $options, array &$work, array &$pivots): Stats
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_f = Callbacks::rm_ode_rhs_f32($f, $trap);
        $c_y = Marshal::toC($c, 'float', $y);
        $c_options = Marshal::options($c, 'rm_ode_options_f32', 'float', $options, $keep);
        $c_work = Marshal::toC($c, 'float', $work);
        $c_pivots = Marshal::toC($c, 'size_t', $pivots);
        $c_out = $c->new('rm_ode_stats');
        $status = $c->rm_ode_rosenbrock23_fd_f32($c_f, null, $t0, $t1, $c_y, $n, $c_options, $c_work, count($work), $c_pivots, count($pivots), \FFI::addr($c_out), \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        $y = Marshal::fromC($c_y, count($y));
        $work = Marshal::fromC($c_work, count($work));
        $pivots = Marshal::fromC($c_pivots, count($pivots));
        return Marshal::statsOf($c_out);
    }

    /** Call rm_ode_rosenbrock23_work_len_f32. */
    public static function rosenbrock23WorkLenF32(int $n): int
    {
        $c = Library::ffi();
        $trap = new Trap();
        $keep = [];
        $detail = $c->new('rm_ode_error_detail');
        $c_out = $c->new('size_t[1]');
        $status = $c->rm_ode_rosenbrock23_work_len_f32($n, $c_out, \FFI::addr($detail));
        Marshal::check($status, $detail, $trap);
        return (int) $c_out[0];
    }
}
