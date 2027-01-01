!> Fortran binding of the ricemath-ode C library (capi/include/ricemath_ode.h).
module ricemath_ode
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: ODE_OK = 0
  integer, parameter, public :: ODE_INVALID_INPUT = 1
  integer, parameter, public :: ODE_STEP_SIZE_TOO_SMALL = 2
  integer, parameter, public :: ODE_TOO_MANY_STEPS = 3
  integer, parameter, public :: ODE_NON_FINITE_VALUE = 4
  integer, parameter, public :: ODE_SINGULAR_MATRIX = 5
  integer, parameter, public :: ODE_NULL_POINTER = 6
  integer, parameter, public :: ODE_PANIC = 7
  integer, parameter, public :: ODE_UNKNOWN_ERROR = 8

  integer, parameter, public :: ODE_METHOD_BS23 = 0
  integer, parameter, public :: ODE_METHOD_DOPRI5 = 1
  integer, parameter, public :: ODE_METHOD_RKF45 = 2
  integer, parameter, public :: ODE_METHOD_CASH_KARP = 3
  integer, parameter, public :: ODE_METHOD_RK4 = 4
  integer, parameter, public :: ODE_METHOD_EULER = 5
  integer, parameter, public :: ODE_METHOD_MIDPOINT = 6
  integer, parameter, public :: ODE_METHOD_HEUN = 7
  integer, parameter, public :: ODE_METHOD_RALSTON = 8
  integer, parameter, public :: ODE_METHOD_SSPRK3 = 9
  integer, parameter, public :: ODE_METHOD_RK38 = 10

  !> The options of an adaptive solver (rm_ode_options).
  type, bind(c), public :: ode_options
    real(c_double) :: rtol = 0.0_c_double
    real(c_double) :: atol = 0.0_c_double
    real(c_double) :: first_step = 0.0_c_double
    real(c_double) :: max_step = 0.0_c_double
    integer(c_int32_t) :: max_steps = 0
  end type ode_options

  !> The counts of a run (rm_ode_stats).
  type, bind(c), public :: ode_stats
    integer(c_int32_t) :: steps = 0
    integer(c_int32_t) :: accepted = 0
    integer(c_int32_t) :: rejected = 0
    integer(c_int32_t) :: evaluations = 0
    integer(c_int32_t) :: jacobians = 0
  end type ode_stats


  !> The result of a solve with an event (rm_ode_event).
  type, bind(c), public :: ode_event
    real(c_double) :: t = 0.0_c_double
    integer(c_int32_t) :: found = 0
    type(ode_stats) :: stats
  end type ode_event

  !> The accepted step of a solve (rm_ode_accepted): the states and slopes at both ends.
  type, bind(c), public :: ode_accepted
    real(c_double) :: t0 = 0.0_c_double
    real(c_double) :: t1 = 0.0_c_double
    type(c_ptr) :: y0 = c_null_ptr
    type(c_ptr) :: y1 = c_null_ptr
    type(c_ptr) :: f0 = c_null_ptr
    type(c_ptr) :: f1 = c_null_ptr
    integer(c_size_t) :: n = 0
  end type ode_accepted

  !> The Jacobian df/dy, row-major n by n: jac(t, y, dfdy, n, ctx). Write a bind(c) procedure with this interface.
  abstract interface
    subroutine ode_jacobian(t, y, dfdy, n, ctx) bind(c)
      import :: c_double, c_size_t, c_ptr
      real(c_double), value :: t
      real(c_double), intent(in) :: y(*)
      real(c_double), intent(out) :: dfdy(*)
      integer(c_size_t), value :: n
      type(c_ptr), value :: ctx
    end subroutine ode_jacobian
  end interface
  public :: ode_jacobian

  !> The Jacobian df/dy (row-major n by n) and the time derivative df/dt: jac(t, y, dfdy, dfdt, n, ctx).
  abstract interface
    subroutine ode_jac_dt(t, y, dfdy, dfdt, n, ctx) bind(c)
      import :: c_double, c_size_t, c_ptr
      real(c_double), value :: t
      real(c_double), intent(in) :: y(*)
      real(c_double), intent(out) :: dfdy(*)
      real(c_double), intent(out) :: dfdt(*)
      integer(c_size_t), value :: n
      type(c_ptr), value :: ctx
    end subroutine ode_jac_dt
  end interface
  public :: ode_jac_dt

  !> An event function g(t, y, n, ctx): the solve stops where g changes sign.
  abstract interface
    function ode_event_fn(t, y, n, ctx) bind(c)
      import :: c_double, c_size_t, c_ptr
      real(c_double), value :: t
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: n
      type(c_ptr), value :: ctx
      real(c_double) :: ode_event_fn
    end function ode_event_fn
  end interface
  public :: ode_event_fn

  !> The rule of change: dy = f(t, y). Write a procedure with this interface and bind(c).
  abstract interface
    subroutine ode_rhs(t, y, dy, n, ctx) bind(c)
      import :: c_double, c_size_t, c_ptr
      real(c_double), value :: t
      real(c_double), intent(in) :: y(*)
      real(c_double), intent(out) :: dy(*)
      integer(c_size_t), value :: n
      type(c_ptr), value :: ctx
    end subroutine ode_rhs
  end interface
  public :: ode_rhs

  !> The residual of an implicit equation: out = F(t, y, yp). Write a procedure with this interface and bind(c).
  abstract interface
    subroutine ode_residual(t, y, yp, out, n, ctx) bind(c)
      import :: c_double, c_size_t, c_ptr
      real(c_double), value :: t
      real(c_double), intent(in) :: y(*)
      real(c_double), intent(in) :: yp(*)
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: n
      type(c_ptr), value :: ctx
    end subroutine ode_residual
  end interface
  public :: ode_residual

  !> The matrix dF/dy + c dF/dyp (row-major n by n, or the band layout for ode_dae_band).
  abstract interface
    subroutine ode_dae_jacobian(t, y, yp, c, out, n, ctx) bind(c)
      import :: c_double, c_size_t, c_ptr
      real(c_double), value :: t
      real(c_double), intent(in) :: y(*)
      real(c_double), intent(in) :: yp(*)
      real(c_double), value :: c
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: n
      type(c_ptr), value :: ctx
    end subroutine ode_dae_jacobian
  end interface
  public :: ode_dae_jacobian

  !> Observer arrays are borrowed and are valid only during the callback.
  abstract interface
    function ode_observer(step, ctx) bind(c) result(stop)
      import :: ode_accepted, c_ptr, c_int32_t
      type(ode_accepted), intent(in) :: step
      type(c_ptr), value :: ctx
      integer(c_int32_t) :: stop
    end function ode_observer
    subroutine ode_radau_observer(t0, t1, y0, z, n, ctx) bind(c)
      import :: c_double, c_size_t, c_ptr
      real(c_double), value :: t0, t1
      real(c_double), intent(in) :: y0(*), z(*)
      integer(c_size_t), value :: n
      type(c_ptr), value :: ctx
    end subroutine ode_radau_observer
    subroutine ode_bdf_observer(t0, t1, order, d, n, ctx) bind(c)
      import :: c_double, c_size_t, c_ptr
      real(c_double), value :: t0, t1
      integer(c_size_t), value :: order, n
      real(c_double), intent(in) :: d(*)
      type(c_ptr), value :: ctx
    end subroutine ode_bdf_observer
  end interface
  public :: ode_observer, ode_radau_observer, ode_bdf_observer

  interface
    function c_band_len(n, kl, ku, out, detail) bind(c, name="rm_ode_band_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n, kl, ku
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_band_len
    end function c_band_len
    function c_dop853_work_len(n, out, detail) bind(c, name="rm_ode_dop853_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dop853_work_len
    end function c_dop853_work_len
    function c_bdf_observe(f, jac, observe, ctx, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_bdf_observe")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac, observe
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_bdf_observe
    end function c_bdf_observe
    function c_radau5_observe(f, jac, observe, ctx, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_radau5_observe")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac, observe
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_radau5_observe
    end function c_radau5_observe
    function c_dae_observe(f, jac, observe, ctx, t0, t1, y, yp, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_dae_observe")
      import :: c_int32_t, c_int8_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac, observe
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*), yp(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae_observe
    end function c_dae_observe
    function c_solve_with(method, f, observe, ctx, t0, t1, y, n, options, work, work_len, out, detail) &
        bind(c, name="rm_ode_solve_with")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      integer(c_int32_t), value :: method
      type(c_funptr), value :: f, observe
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_solve_with
    end function c_solve_with
    function c_solve_integral(method, f, ctx, t0, t1, y, n, integral, integral_len, options, work, work_len, &
        out, detail) &
        bind(c, name="rm_ode_solve_integral")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      integer(c_int32_t), value :: method
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: integral(*)
      integer(c_size_t), value :: integral_len
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_solve_integral
    end function c_solve_integral
    function c_solve_event_dir(method, f, g, ctx, t0, t1, y, n, options, direction, work, work_len, out, detail) &
        bind(c, name="rm_ode_solve_event_dir")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_event
      integer(c_int32_t), value :: method
      type(c_funptr), value :: f, g
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n, work_len
      type(ode_options), intent(in) :: options
      integer(c_int32_t), value :: direction
      real(c_double), intent(inout) :: work(*)
      type(ode_event), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_solve_event_dir
    end function c_solve_event_dir
    function c_rosenbrock23(f, jac, ctx, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_rosenbrock23")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_rosenbrock23
    end function c_rosenbrock23
    function c_initial_step(f, ctx, t0, t1, y, f0, n, q, options, work, work_len, out, detail) &
        bind(c, name="rm_ode_initial_step")
      import :: c_funptr, c_ptr, c_double, c_size_t, c_int32_t, ode_options
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx, detail
      real(c_double), value :: t0, t1
      real(c_double), intent(in) :: y(*), f0(*)
      integer(c_size_t), value :: n, work_len
      integer(c_int32_t), value :: q
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      real(c_double), intent(out) :: out
      integer(c_int32_t) :: c_initial_step
    end function c_initial_step
    function c_radau5_tableau(c, a, detail) bind(c, name="rm_ode_radau5_tableau")
      import :: c_double, c_ptr, c_int32_t
      real(c_double), intent(out) :: c(*), a(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_radau5_tableau
    end function c_radau5_tableau
    function c_default_options(out, detail) bind(c, name="rm_ode_default_options")
      import :: c_int32_t, c_ptr, ode_options
      type(ode_options), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_default_options
    end function c_default_options
    function c_validate_options(options, detail) bind(c, name="rm_ode_validate_options")
      import :: c_int32_t, c_ptr, ode_options
      type(ode_options), intent(in) :: options
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_validate_options
    end function c_validate_options
    function c_method_stages(method, out, detail) bind(c, name="rm_ode_method_stages")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_int32_t), value :: method
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_method_stages
    end function c_method_stages
    function c_work_len(stages, n, out, detail) bind(c, name="rm_ode_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: stages, n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_work_len
    end function c_work_len
    function c_solve(method, f, ctx, t0, t1, y, n, options, work, work_len, out, detail) &
        bind(c, name="rm_ode_solve")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      integer(c_int32_t), value :: method
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_solve
    end function c_solve
    function c_solve_fixed(method, f, ctx, t0, t1, steps, y, n, work, work_len, out, detail) &
        bind(c, name="rm_ode_solve_fixed")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_stats
      integer(c_int32_t), value :: method
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      integer(c_int32_t), value :: steps
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_solve_fixed
    end function c_solve_fixed
    function c_lu_factor(a, a_len, n, pivots, pivots_len, detail) bind(c, name="rm_ode_lu_factor")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), intent(inout) :: a(*)
      integer(c_size_t), value :: a_len, n
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_lu_factor
    end function c_lu_factor
    function c_lu_solve(a, a_len, n, pivots, pivots_len, b, b_len, detail) &
        bind(c, name="rm_ode_lu_solve")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len, n
      integer(c_size_t), intent(in) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      real(c_double), intent(inout) :: b(*)
      integer(c_size_t), value :: b_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_lu_solve
    end function c_lu_solve
    function c_lu_det(a, a_len, n, pivots, pivots_len, out, detail) bind(c, name="rm_ode_lu_det")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len, n
      integer(c_size_t), intent(in) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_lu_det
    end function c_lu_det
    function c_matrix_norm1(a, a_len, n, out, detail) bind(c, name="rm_ode_matrix_norm1")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len, n
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_matrix_norm1
    end function c_matrix_norm1
    function c_lu_rcond1(a, a_len, n, pivots, pivots_len, anorm, work, work_len, out, detail) &
        bind(c, name="rm_ode_lu_rcond1")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len, n
      integer(c_size_t), intent(in) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      real(c_double), value :: anorm
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_lu_rcond1
    end function c_lu_rcond1
    function c_lu_solve_transpose(a, a_len, n, pivots, pivots_len, b, b_len, detail) &
        bind(c, name="rm_ode_lu_solve_transpose")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len, n
      integer(c_size_t), intent(in) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      real(c_double), intent(inout) :: b(*)
      integer(c_size_t), value :: b_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_lu_solve_transpose
    end function c_lu_solve_transpose
    function c_band_lu_factor(ab, ab_len, n, kl, ku, pivots, pivots_len, detail) &
        bind(c, name="rm_ode_band_lu_factor")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), intent(inout) :: ab(*)
      integer(c_size_t), value :: ab_len, n, kl, ku
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_band_lu_factor
    end function c_band_lu_factor
    function c_band_lu_solve(ab, ab_len, n, kl, ku, pivots, pivots_len, b, b_len, detail) &
        bind(c, name="rm_ode_band_lu_solve")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), intent(in) :: ab(*)
      integer(c_size_t), value :: ab_len, n, kl, ku
      integer(c_size_t), intent(in) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      real(c_double), intent(inout) :: b(*)
      integer(c_size_t), value :: b_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_band_lu_solve
    end function c_band_lu_solve
    function c_band_lu_det(ab, ab_len, n, kl, ku, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_band_lu_det")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), intent(in) :: ab(*)
      integer(c_size_t), value :: ab_len, n, kl, ku
      integer(c_size_t), intent(in) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_band_lu_det
    end function c_band_lu_det
    function c_error_norm(err, y0, y1, n, atol, rtol, out, detail) &
        bind(c, name="rm_ode_error_norm")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), intent(in) :: err(*), y0(*), y1(*)
      integer(c_size_t), value :: n
      real(c_double), value :: atol, rtol
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_error_norm
    end function c_error_norm
    function c_error_kind_name(code) bind(c, name="rm_ode_error_kind_name")
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: c_error_kind_name
    end function c_error_kind_name
    function c_dop853_step(f, ctx, t, h, y, n, k, k_len, y_new, err5, err3, detail) &
        bind(c, name="rm_ode_dop853_step")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t, h
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_double), intent(out) :: y_new(*), err5(*), err3(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dop853_step
    end function c_dop853_step
    function c_dop853_error_norm(err5, err3, y0, y1, n, atol, rtol, out, detail) &
        bind(c, name="rm_ode_dop853_error_norm")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), intent(in) :: err5(*), err3(*), y0(*), y1(*)
      integer(c_size_t), value :: n
      real(c_double), value :: atol, rtol
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dop853_error_norm
    end function c_dop853_error_norm
    function c_dop853_dense_prepare(f, ctx, t, h, y, n, y_new, k, k_len, rc, rc_len, detail) &
        bind(c, name="rm_ode_dop853_dense_prepare")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t, h
      real(c_double), intent(in) :: y(*), y_new(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_double), intent(out) :: rc(*)
      integer(c_size_t), value :: rc_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dop853_dense_prepare
    end function c_dop853_dense_prepare
    function c_dop853_dense_eval(t0, h, y0, n, rc, rc_len, t, out, out_len, detail) &
        bind(c, name="rm_ode_dop853_dense_eval")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), value :: t0, h, t
      real(c_double), intent(in) :: y0(*), rc(*)
      integer(c_size_t), value :: n, rc_len, out_len
      real(c_double), intent(out) :: out(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dop853_dense_eval
    end function c_dop853_dense_eval
    function c_dop853_solve(f, ctx, t0, t1, y, n, options, work, work_len, out, detail) &
        bind(c, name="rm_ode_dop853_solve")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dop853_solve
    end function c_dop853_solve
    function c_radau5_work_len(n, out, detail) bind(c, name="rm_ode_radau5_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_radau5_work_len
    end function c_radau5_work_len
    function c_radau5_fd_work_len(n, out, detail) bind(c, name="rm_ode_radau5_fd_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_radau5_fd_work_len
    end function c_radau5_fd_work_len
    function c_bdf_work_len(n, out, detail) bind(c, name="rm_ode_bdf_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_bdf_work_len
    end function c_bdf_work_len
    function c_bdf_fd_work_len(n, out, detail) bind(c, name="rm_ode_bdf_fd_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_bdf_fd_work_len
    end function c_bdf_fd_work_len
    function c_bdf_band_work_len(n, kl, ku, out, detail) bind(c, name="rm_ode_bdf_band_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n, kl, ku
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_bdf_band_work_len
    end function c_bdf_band_work_len
    function c_radau5(f, jac, ctx, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_radau5")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_radau5
    end function c_radau5
    function c_radau5_fd(f, ctx, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_radau5_fd")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_radau5_fd
    end function c_radau5_fd
    function c_radau5_mass(f, jac, mass, mass_len, ctx, t0, t1, y, n, options, work, work_len, pivots, &
                  pivots_len, out, detail) &
        bind(c, name="rm_ode_radau5_mass")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac
      real(c_double), intent(in) :: mass(*)
      integer(c_size_t), value :: mass_len
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_radau5_mass
    end function c_radau5_mass
    function c_radau5_mass_fd(f, mass, mass_len, ctx, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_radau5_mass_fd")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      real(c_double), intent(in) :: mass(*)
      integer(c_size_t), value :: mass_len
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_radau5_mass_fd
    end function c_radau5_mass_fd
    function c_bdf(f, jac, ctx, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_bdf")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_bdf
    end function c_bdf
    function c_bdf_fd(f, ctx, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_bdf_fd")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_bdf_fd
    end function c_bdf_fd
    function c_bdf_band(f, jac, ctx, kl, ku, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_bdf_band")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: kl, ku
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_bdf_band
    end function c_bdf_band
    function c_bdf_fixed(order, steps, f, jac, ctx, t0, h, hist, hist_len, y, n, work, work_len, pivots, &
                         pivots_len, detail) bind(c, name="rm_ode_bdf_fixed")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr
      integer(c_size_t), value :: order
      integer(c_int32_t), value :: steps
      type(c_funptr), value :: f, jac
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, h
      real(c_double), intent(in) :: hist(*)
      integer(c_size_t), value :: hist_len
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_bdf_fixed
    end function c_bdf_fixed
    function c_bdf_interp(s, order, d, d_len, out, out_len, detail) bind(c, name="rm_ode_bdf_interp")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), value :: s
      integer(c_size_t), value :: order, d_len, out_len
      real(c_double), intent(in) :: d(*)
      real(c_double), intent(out) :: out(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_bdf_interp
    end function c_bdf_interp
    function c_dae_work_len(n, out, detail) bind(c, name="rm_ode_dae_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae_work_len
    end function c_dae_work_len
    function c_dae_fd_work_len(n, out, detail) bind(c, name="rm_ode_dae_fd_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae_fd_work_len
    end function c_dae_fd_work_len
    function c_dae_band_work_len(n, kl, ku, out, detail) bind(c, name="rm_ode_dae_band_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n, kl, ku
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae_band_work_len
    end function c_dae_band_work_len
    function c_dae_consistent_start_work_len(n, out, detail) bind(c, name="rm_ode_dae_consistent_start_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae_consistent_start_work_len
    end function c_dae_consistent_start_work_len
    function c_dae_consistent_start_fd_work_len(n, out, detail) bind(c, name="rm_ode_dae_consistent_start_fd_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae_consistent_start_fd_work_len
    end function c_dae_consistent_start_fd_work_len
    function c_dae(f, jac, ctx, t0, t1, y, yp, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_dae")
      import :: c_int32_t, c_int8_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*), yp(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae
    end function c_dae
    function c_dae_fd(f, ctx, t0, t1, y, yp, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_dae_fd")
      import :: c_int32_t, c_int8_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*), yp(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae_fd
    end function c_dae_fd
    function c_dae_band(f, jac, ctx, kl, ku, t0, t1, y, yp, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_dae_band")
      import :: c_int32_t, c_int8_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: kl, ku
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*), yp(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae_band
    end function c_dae_band
    function c_dae_differential(f, jac, ctx, differential, differential_len, t0, t1, y, yp, n, options, work, &
                  work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_dae_differential")
      import :: c_int32_t, c_int8_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac
      type(c_ptr), value :: ctx
      integer(c_int8_t), intent(in) :: differential(*)
      integer(c_size_t), value :: differential_len
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*), yp(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae_differential
    end function c_dae_differential
    function c_dae_consistent_start(f, jac, ctx, t0, y, yp, n, differential, differential_len, options, work, &
                  work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_dae_consistent_start")
      import :: c_int32_t, c_int8_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_funptr), value :: jac
      type(c_ptr), value :: ctx
      real(c_double), value :: t0
      real(c_double), intent(inout) :: y(*), yp(*)
      integer(c_size_t), value :: n
      integer(c_int8_t), intent(in) :: differential(*)
      integer(c_size_t), value :: differential_len
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae_consistent_start
    end function c_dae_consistent_start
    function c_dae_consistent_start_fd(f, ctx, t0, y, yp, n, differential, differential_len, options, work, &
                  work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_dae_consistent_start_fd")
      import :: c_int32_t, c_int8_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t0
      real(c_double), intent(inout) :: y(*), yp(*)
      integer(c_size_t), value :: n
      integer(c_int8_t), intent(in) :: differential(*)
      integer(c_size_t), value :: differential_len
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(inout) :: pivots(*)
      integer(c_size_t), value :: pivots_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dae_consistent_start_fd
    end function c_dae_consistent_start_fd
    function c_radau5_interp(theta, y0, y0_len, z, z_len, out, out_len, detail) bind(c, name="rm_ode_radau5_interp")
      import :: c_int32_t, c_ptr, c_size_t, c_double
      real(c_double), value :: theta
      real(c_double), intent(in) :: y0(*), z(*)
      integer(c_size_t), value :: y0_len, z_len, out_len
      real(c_double), intent(out) :: out(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_radau5_interp
    end function c_radau5_interp
    function c_dop853_solve_dense(f, ctx, t0, y, n, t_out, t_out_len, y_out, y_out_len, options, work, work_len, &
                                  out, detail) bind(c, name="rm_ode_dop853_solve_dense")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t0
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: t_out(*)
      integer(c_size_t), value :: t_out_len
      real(c_double), intent(out) :: y_out(*)
      integer(c_size_t), value :: y_out_len
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dop853_solve_dense
    end function c_dop853_solve_dense
    function c_dop853_solve_event(f, g, ctx, t0, t1, y, n, options, work, work_len, out, detail) &
        bind(c, name="rm_ode_dop853_solve_event")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_event
      type(c_funptr), value :: f, g
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(ode_event), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_dop853_solve_event
    end function c_dop853_solve_event
    function c_fd_jacobian(f, ctx, t, y, n, f0, f0_len, jy, jy_len, jt, jt_len, work, work_len, detail) &
        bind(c, name="rm_ode_fd_jacobian")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t
      real(c_double), intent(in) :: y(*), f0(*)
      integer(c_size_t), value :: n, f0_len, jy_len, jt_len, work_len
      real(c_double), intent(inout) :: jy(*), jt(*), work(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_fd_jacobian
    end function c_fd_jacobian
    function c_hermite(step, t, out, out_len, detail) bind(c, name="rm_ode_hermite")
      import :: c_int32_t, c_ptr, c_size_t, c_double, ode_accepted
      type(ode_accepted), intent(in) :: step
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_hermite
    end function c_hermite
    function c_rosenbrock23_work_len(n, out, detail) bind(c, name="rm_ode_rosenbrock23_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_rosenbrock23_work_len
    end function c_rosenbrock23_work_len
    function c_rosenbrock23_fd_work_len(n, out, detail) bind(c, name="rm_ode_rosenbrock23_fd_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_rosenbrock23_fd_work_len
    end function c_rosenbrock23_fd_work_len
    function c_richardson_work_len(stages, n, out, detail) bind(c, name="rm_ode_richardson_work_len")
      import :: c_int32_t, c_ptr, c_size_t
      integer(c_size_t), value :: stages, n
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_richardson_work_len
    end function c_richardson_work_len
    function c_rosenbrock23_step(f, jac, ctx, t, h, y, n, out, out_len, work, work_len, pivots, pivots_len, detail) &
        bind(c, name="rm_ode_rosenbrock23_step")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr
      type(c_funptr), value :: f, jac
      type(c_ptr), value :: ctx
      real(c_double), value :: t, h
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: n, out_len, work_len, pivots_len
      real(c_double), intent(inout) :: out(*), work(*)
      integer(c_size_t), intent(inout) :: pivots(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_rosenbrock23_step
    end function c_rosenbrock23_step
    function c_rosenbrock23_fd(f, ctx, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out, detail) &
        bind(c, name="rm_ode_rosenbrock23_fd")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_stats
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n, work_len, pivots_len
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), intent(inout) :: pivots(*)
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_rosenbrock23_fd
    end function c_rosenbrock23_fd
    function c_solve_event(method, f, g, ctx, t0, t1, y, n, options, work, work_len, out, detail) &
        bind(c, name="rm_ode_solve_event")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_options, ode_event
      integer(c_int32_t), value :: method
      type(c_funptr), value :: f, g
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: n, work_len
      type(ode_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      type(ode_event), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_solve_event
    end function c_solve_event
    function c_solve_fixed_richardson(method, f, ctx, t0, t1, steps, y, n, err, err_len, work, work_len, out, detail) &
        bind(c, name="rm_ode_solve_fixed_richardson")
      import :: c_int32_t, c_ptr, c_size_t, c_double, c_funptr, ode_stats
      integer(c_int32_t), value :: method
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: t0, t1
      integer(c_int32_t), value :: steps
      real(c_double), intent(inout) :: y(*), err(*), work(*)
      integer(c_size_t), value :: n, err_len, work_len
      type(ode_stats), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: c_solve_fixed_richardson
    end function c_solve_fixed_richardson
    function c_version() bind(c, name="rm_ode_version")
      import :: c_ptr
      type(c_ptr) :: c_version
    end function c_version
  end interface

  public :: ode_default_options, ode_validate_options, ode_work_len, ode_solve, &
            ode_solve_fixed, ode_lu_factor, ode_lu_solve, ode_lu_det, ode_error_norm, &
            ode_matrix_norm1, ode_lu_rcond1, ode_lu_solve_transpose, ode_band_lu_factor, &
            ode_band_lu_solve, ode_band_lu_det, &
            ode_dop853_step, ode_dop853_error_norm, ode_dop853_dense_prepare, &
            ode_dop853_dense_eval, ode_dop853_solve, ode_dop853_solve_dense, ode_dop853_solve_event, &
            ode_radau5, ode_radau5_fd, ode_radau5_mass, ode_radau5_mass_fd, ode_radau5_interp, &
            ode_bdf, ode_bdf_fd, ode_bdf_band, ode_bdf_fixed, ode_bdf_interp, &
            ode_dae, ode_dae_fd, ode_dae_band, ode_dae_differential, ode_dae_consistent_start, &
            ode_dae_consistent_start_fd, &
            ode_fd_jacobian, ode_hermite, ode_rosenbrock23_step, ode_rosenbrock23_fd, ode_solve_event, &
            ode_solve_fixed_richardson, &
            ode_error_name, ode_version

  public :: ode_band_len, ode_dop853_work_len, ode_initial_step, ode_radau5_tableau, &
            ode_bdf_observe, ode_dae_observe, ode_radau5_observe, ode_rosenbrock23, &
            ode_solve_event_dir, ode_solve_integral, ode_solve_with

contains

  !> Give the default options. Returns a status (ODE_OK is 0).
  function ode_default_options(options) result(status)
    type(ode_options), intent(out) :: options
    integer :: status
    status = int(c_default_options(options, c_null_ptr))
  end function ode_default_options

  !> Check the options. Returns a status.
  function ode_validate_options(options) result(status)
    type(ode_options), intent(in) :: options
    integer :: status
    status = int(c_validate_options(options, c_null_ptr))
  end function ode_validate_options

  !> The length of the work array that solve needs for a method and n states.
  function ode_work_len(method, n, length) result(status)
    integer, intent(in) :: method, n
    integer, intent(out) :: length
    integer :: status
    integer(c_size_t) :: stages, out
    length = 0
    status = int(c_method_stages(int(method, c_int32_t), stages, c_null_ptr))
    if (status /= 0) return
    status = int(c_work_len(stages, int(max(n, 0), c_size_t), out, c_null_ptr))
    if (status == 0) length = int(out)
  end function ode_work_len

  !> Solve y' = f(t, y) from t0 to t1 with step control. y holds the start and gets the end.
  function ode_solve(method, f, ctx, t0, t1, y, options, stats) result(status)
    integer, intent(in) :: method
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    real(c_double), allocatable :: work(:)
    integer :: wl
    status = ode_work_len(method, size(y), wl)
    if (status /= 0) return
    allocate (work(max(wl, 1)))
    status = int(c_solve(int(method, c_int32_t), c_funloc(f), ctx, t0, t1, y, &
                         int(size(y), c_size_t), options, work, int(wl, c_size_t), stats, c_null_ptr))
  end function ode_solve

  !> Solve y' = f(t, y) from t0 to t1 with a number of equal steps.
  function ode_solve_fixed(method, f, ctx, t0, t1, steps, y, stats) result(status)
    integer, intent(in) :: method, steps
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_stats), intent(out) :: stats
    integer :: status
    real(c_double), allocatable :: work(:)
    integer :: wl
    status = ode_work_len(method, size(y), wl)
    if (status /= 0) return
    allocate (work(max(wl, 1)))
    status = int(c_solve_fixed(int(method, c_int32_t), c_funloc(f), ctx, t0, t1, &
                               int(steps, c_int32_t), y, int(size(y), c_size_t), work, &
                               int(wl, c_size_t), stats, c_null_ptr))
  end function ode_solve_fixed

  !> Factor an n by n matrix a (row by row in a vector of n*n numbers) in place.
  function ode_lu_factor(a, n, pivots) result(status)
    real(c_double), intent(inout) :: a(:)
    integer, intent(in) :: n
    integer(c_size_t), intent(inout) :: pivots(:)
    integer :: status
    status = int(c_lu_factor(a, int(size(a), c_size_t), int(max(n, 0), c_size_t), pivots, &
                             int(size(pivots), c_size_t), c_null_ptr))
  end function ode_lu_factor

  !> Solve a x = b with a factored matrix. b holds the right side and gets x.
  function ode_lu_solve(a, n, pivots, b) result(status)
    real(c_double), intent(in) :: a(:)
    integer, intent(in) :: n
    integer(c_size_t), intent(in) :: pivots(:)
    real(c_double), intent(inout) :: b(:)
    integer :: status
    status = int(c_lu_solve(a, int(size(a), c_size_t), int(max(n, 0), c_size_t), pivots, &
                            int(size(pivots), c_size_t), b, int(size(b), c_size_t), c_null_ptr))
  end function ode_lu_solve

  !> The determinant of a factored matrix.
  function ode_lu_det(a, n, pivots, det) result(status)
    real(c_double), intent(in) :: a(:)
    integer, intent(in) :: n
    integer(c_size_t), intent(in) :: pivots(:)
    real(c_double), intent(out) :: det
    integer :: status
    status = int(c_lu_det(a, int(size(a), c_size_t), int(max(n, 0), c_size_t), pivots, &
                          int(size(pivots), c_size_t), det, c_null_ptr))
  end function ode_lu_det

  !> The 1-norm of a matrix (the largest column sum of absolute values). Use it before ode_lu_factor.
  function ode_matrix_norm1(a, n, norm) result(status)
    real(c_double), intent(in) :: a(:)
    integer, intent(in) :: n
    real(c_double), intent(out) :: norm
    integer :: status
    status = int(c_matrix_norm1(a, int(size(a), c_size_t), int(max(n, 0), c_size_t), norm, c_null_ptr))
  end function ode_matrix_norm1

  !> The reciprocal condition number (1-norm) of a factored matrix. anorm is the norm of the
  !> original matrix. The result is in [0, 1]; a value near 0 means a matrix near singular.
  function ode_lu_rcond1(a, n, pivots, anorm, rcond) result(status)
    real(c_double), intent(in) :: a(:)
    integer, intent(in) :: n
    integer(c_size_t), intent(in) :: pivots(:)
    real(c_double), intent(in) :: anorm
    real(c_double), intent(out) :: rcond
    integer :: status
    real(c_double), allocatable :: work(:)
    allocate (work(max(2 * n, 1)))
    work = 0.0_c_double
    status = int(c_lu_rcond1(a, int(size(a), c_size_t), int(max(n, 0), c_size_t), pivots, &
                             int(size(pivots), c_size_t), anorm, work, int(2 * max(n, 0), c_size_t), &
                             rcond, c_null_ptr))
  end function ode_lu_rcond1

  !> Solve the transpose of a, a' x = b, with a factored matrix. b holds the right side and gets x.
  function ode_lu_solve_transpose(a, n, pivots, b) result(status)
    real(c_double), intent(in) :: a(:)
    integer, intent(in) :: n
    integer(c_size_t), intent(in) :: pivots(:)
    real(c_double), intent(inout) :: b(:)
    integer :: status
    status = int(c_lu_solve_transpose(a, int(size(a), c_size_t), int(max(n, 0), c_size_t), pivots, &
                                      int(size(pivots), c_size_t), b, int(size(b), c_size_t), c_null_ptr))
  end function ode_lu_solve_transpose

  !> Factor a band matrix in place. ab has the LAPACK layout of the C library:
  !> a(i,j) is at ab(kl + ku + i - j + (j - 1) * (2 kl + ku + 1) + 1) (i, j from 1), and the
  !> length is n * (2 kl + ku + 1).
  function ode_band_lu_factor(ab, n, kl, ku, pivots) result(status)
    real(c_double), intent(inout) :: ab(:)
    integer, intent(in) :: n, kl, ku
    integer(c_size_t), intent(inout) :: pivots(:)
    integer :: status
    status = int(c_band_lu_factor(ab, int(size(ab), c_size_t), int(max(n, 0), c_size_t), &
                                  int(max(kl, 0), c_size_t), int(max(ku, 0), c_size_t), pivots, &
                                  int(size(pivots), c_size_t), c_null_ptr))
  end function ode_band_lu_factor

  !> Solve a x = b with a factored band matrix. b holds the right side and gets x.
  function ode_band_lu_solve(ab, n, kl, ku, pivots, b) result(status)
    real(c_double), intent(in) :: ab(:)
    integer, intent(in) :: n, kl, ku
    integer(c_size_t), intent(in) :: pivots(:)
    real(c_double), intent(inout) :: b(:)
    integer :: status
    status = int(c_band_lu_solve(ab, int(size(ab), c_size_t), int(max(n, 0), c_size_t), &
                                 int(max(kl, 0), c_size_t), int(max(ku, 0), c_size_t), pivots, &
                                 int(size(pivots), c_size_t), b, int(size(b), c_size_t), c_null_ptr))
  end function ode_band_lu_solve

  !> The determinant of a factored band matrix.
  function ode_band_lu_det(ab, n, kl, ku, pivots, det) result(status)
    real(c_double), intent(in) :: ab(:)
    integer, intent(in) :: n, kl, ku
    integer(c_size_t), intent(in) :: pivots(:)
    real(c_double), intent(out) :: det
    integer :: status
    status = int(c_band_lu_det(ab, int(size(ab), c_size_t), int(max(n, 0), c_size_t), &
                               int(max(kl, 0), c_size_t), int(max(ku, 0), c_size_t), pivots, &
                               int(size(pivots), c_size_t), det, c_null_ptr))
  end function ode_band_lu_det

  !> The scaled error norm of a step.
  function ode_error_norm(err, y0, y1, atol, rtol, norm) result(status)
    real(c_double), intent(in) :: err(:), y0(:), y1(:), atol, rtol
    real(c_double), intent(out) :: norm
    integer :: status
    if (size(y0) /= size(err) .or. size(y1) /= size(err)) then
      norm = 0.0_c_double
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_error_norm(err, y0, y1, int(size(err), c_size_t), atol, rtol, norm, c_null_ptr))
  end function ode_error_norm

  !> The name of the kind of an error code, for example "InvalidInput".
  function ode_error_name(code) result(name)
    integer, intent(in) :: code
    character(len=:), allocatable :: name
    name = c_text(c_error_kind_name(int(code, c_int32_t)))
  end function ode_error_name

  !> The version of the C library.
  function ode_version() result(text)
    character(len=:), allocatable :: text
    text = c_text(c_version())
  end function ode_version

  function c_text(p) result(text)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: i, k
    if (.not. c_associated(p)) then
      text = ""
      return
    end if
    call c_f_pointer(p, chars, [4096])
    k = 0
    do i = 1, 4096
      if (chars(i) == c_null_char) exit
      k = i
    end do
    allocate (character(len=k) :: text)
    do i = 1, k
      text(i:i) = chars(i)
    end do
  end function c_text

  !> One DOP853 step of size h from (t, y). k needs 16*n numbers; k(1:n) holds f(t, y) on entry.
  !> Gives y_new and the error parts err5 and err3.
  function ode_dop853_step(f, ctx, t, h, y, k, y_new, err5, err3) result(status)
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t, h, y(:)
    real(c_double), intent(inout) :: k(:)
    real(c_double), intent(out) :: y_new(:), err5(:), err3(:)
    integer :: status
    if (size(y_new) < size(y) .or. size(err5) < size(y) .or. size(err3) < size(y)) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_dop853_step(c_funloc(f), ctx, t, h, y, int(size(y), c_size_t), k, int(size(k), c_size_t), &
                               y_new, err5, err3, c_null_ptr))
  end function ode_dop853_step

  !> The DOP853 error norm of a step (a number below 1 means the step is accepted).
  function ode_dop853_error_norm(err5, err3, y0, y1, atol, rtol, norm) result(status)
    real(c_double), intent(in) :: err5(:), err3(:), y0(:), y1(:), atol, rtol
    real(c_double), intent(out) :: norm
    integer :: status
    norm = 0.0_c_double
    if (size(err3) /= size(err5) .or. size(y0) /= size(err5) .or. size(y1) /= size(err5)) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_dop853_error_norm(err5, err3, y0, y1, int(size(err5), c_size_t), atol, rtol, &
                  norm, c_null_ptr))
  end function ode_dop853_error_norm

  !> Prepare the dense output of the step just made. k (16*n) comes from ode_dop853_step; rc needs 7*n.
  function ode_dop853_dense_prepare(f, ctx, t, h, y, y_new, k, rc) result(status)
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t, h, y(:), y_new(:)
    real(c_double), intent(inout) :: k(:)
    real(c_double), intent(out) :: rc(:)
    integer :: status
    if (size(y_new) /= size(y)) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_dop853_dense_prepare(c_funloc(f), ctx, t, h, y, int(size(y), c_size_t), y_new, k, &
                                        int(size(k), c_size_t), rc, int(size(rc), c_size_t), c_null_ptr))
  end function ode_dop853_dense_prepare

  !> The state at t inside the step from t0 (size h), from the rc of ode_dop853_dense_prepare.
  function ode_dop853_dense_eval(t0, h, y0, rc, t, out) result(status)
    real(c_double), intent(in) :: t0, h, y0(:), rc(:), t
    real(c_double), intent(out) :: out(:)
    integer :: status
    status = int(c_dop853_dense_eval(t0, h, y0, int(size(y0), c_size_t), rc, int(size(rc), c_size_t), &
                  t, out, &
                                     int(size(out), c_size_t), c_null_ptr))
  end function ode_dop853_dense_eval

  !> Solve y' = f(t, y) from t0 to t1 with DOP853. y holds the start and gets the end.
  function ode_dop853_solve(f, ctx, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    real(c_double), allocatable :: work(:)
    allocate (work(max(26 * size(y), 1)))
    status = int(c_dop853_solve(c_funloc(f), ctx, t0, t1, y, int(size(y), c_size_t), options, work, &
                                int(size(work), c_size_t), stats, c_null_ptr))
  end function ode_dop853_solve

  !> Solve y' = f(t, y) from t0 to t1 with Radau IIA of order 5. jac writes df/dy (row-major). y holds the start and gets the end.
  function ode_radau5(f, jac, ctx, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    procedure(ode_jacobian) :: jac
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    status = int(c_radau5_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(3 * size(y), 1)))
    status = int(c_radau5(c_funloc(f), c_funloc(jac), ctx, t0, t1, y, int(size(y), c_size_t), &
                  options, work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), &
                  stats, c_null_ptr))
  end function ode_radau5

  !> Radau IIA of order 5 with a finite-difference Jacobian (no jac).
  function ode_radau5_fd(f, ctx, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    status = int(c_radau5_fd_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(3 * size(y), 1)))
    status = int(c_radau5_fd(c_funloc(f), ctx, t0, t1, y, int(size(y), c_size_t), options, work, &
                  int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_radau5_fd

  !> Solve M y' = f(t, y) with Radau IIA of order 5. mass is the row-major n by n matrix M (may be singular).
  function ode_radau5_mass(f, jac, mass, ctx, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    procedure(ode_jacobian) :: jac
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: mass(:)
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    status = int(c_radau5_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(3 * size(y), 1)))
    status = int(c_radau5_mass(c_funloc(f), c_funloc(jac), mass, int(size(mass), c_size_t), &
                  ctx, t0, t1, y, int(size(y), c_size_t), options, work, int(size(work), c_size_t), &
                  pivots, int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_radau5_mass

  !> Radau IIA of order 5 with a mass matrix and a finite-difference Jacobian.
  function ode_radau5_mass_fd(f, mass, ctx, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: mass(:)
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    status = int(c_radau5_fd_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(3 * size(y), 1)))
    status = int(c_radau5_mass_fd(c_funloc(f), mass, int(size(mass), c_size_t), ctx, t0, t1, &
                  y, int(size(y), c_size_t), options, work, int(size(work), c_size_t), pivots, &
                  int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_radau5_mass_fd

  !> Solve y' = f(t, y) from t0 to t1 with the variable-order BDF method (orders 1 to 5). jac writes df/dy (row-major).
  function ode_bdf(f, jac, ctx, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    procedure(ode_jacobian) :: jac
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    status = int(c_bdf_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_bdf(c_funloc(f), c_funloc(jac), ctx, t0, t1, y, int(size(y), c_size_t), options, &
                  work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), stats, &
                  c_null_ptr))
  end function ode_bdf

  !> BDF with a finite-difference Jacobian (no jac).
  function ode_bdf_fd(f, ctx, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    status = int(c_bdf_fd_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_bdf_fd(c_funloc(f), ctx, t0, t1, y, int(size(y), c_size_t), options, work, &
                  int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_bdf_fd

  !> BDF with a banded Jacobian: kl and ku are the lower and upper band widths. jac writes the band layout of ode_band_lu_factor.
  function ode_bdf_band(f, jac, ctx, kl, ku, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    procedure(ode_jacobian) :: jac
    type(c_ptr), intent(in) :: ctx
    integer, intent(in) :: kl, ku
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    if (kl < 0 .or. ku < 0) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_bdf_band_work_len(int(size(y), c_size_t), int(kl, c_size_t), int(ku, c_size_t), &
                  wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_bdf_band(c_funloc(f), c_funloc(jac), ctx, int(kl, c_size_t), int(ku, c_size_t), &
                  t0, t1, y, int(size(y), c_size_t), options, work, int(size(work), c_size_t), &
                  pivots, int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_bdf_band

  !> Follow F(t, y, yp) = 0 (index 1, algebraic constraints allowed) from t0 to t1. y and yp must satisfy F = 0 at t0. jac writes dF/dy + c dF/dyp, row-major.
  function ode_dae(f, jac, ctx, t0, t1, y, yp, options, stats) result(status)
    procedure(ode_residual) :: f
    procedure(ode_dae_jacobian) :: jac
    type(c_ptr), intent(in) :: ctx
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:), yp(:)
    if (size(yp) /= size(y)) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_dae_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_dae(c_funloc(f), c_funloc(jac), ctx, t0, t1, y, yp, int(size(y), c_size_t), &
                  options, work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_dae

  !> The same as ode_dae with a finite-difference Jacobian (no jac).
  function ode_dae_fd(f, ctx, t0, t1, y, yp, options, stats) result(status)
    procedure(ode_residual) :: f
    type(c_ptr), intent(in) :: ctx
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:), yp(:)
    if (size(yp) /= size(y)) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_dae_fd_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_dae_fd(c_funloc(f), ctx, t0, t1, y, yp, int(size(y), c_size_t), &
                  options, work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_dae_fd

  !> The same as ode_dae for a banded Jacobian: kl and ku are the lower and upper band widths; jac writes the band layout of ode_band_lu_factor.
  function ode_dae_band(f, jac, ctx, kl, ku, t0, t1, y, yp, options, stats) result(status)
    procedure(ode_residual) :: f
    procedure(ode_dae_jacobian) :: jac
    integer, intent(in) :: kl, ku
    type(c_ptr), intent(in) :: ctx
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:), yp(:)
    if (size(yp) /= size(y)) then
      status = ODE_INVALID_INPUT
      return
    end if
    if (kl < 0 .or. ku < 0) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_dae_band_work_len(int(size(y), c_size_t), int(kl, c_size_t), int(ku, c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_dae_band(c_funloc(f), c_funloc(jac), ctx, int(kl, c_size_t), int(ku, c_size_t), t0, t1, y, &
                  yp, int(size(y), c_size_t), &
                  options, work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_dae_band

  !> The same as ode_dae, but the error test leaves out the algebraic variables (differential(j) is .false.).
  function ode_dae_differential(f, jac, differential, ctx, t0, t1, y, yp, options, stats) result(status)
    procedure(ode_residual) :: f
    procedure(ode_dae_jacobian) :: jac
    type(c_ptr), intent(in) :: ctx
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:), yp(:)
    logical, intent(in) :: differential(:)
    integer(c_int8_t), allocatable :: flags(:)
    if (size(yp) /= size(y) .or. size(differential) /= size(y)) then
      status = ODE_INVALID_INPUT
      return
    end if
    allocate (flags(size(y)))
    flags = merge(1_c_int8_t, 0_c_int8_t, differential)
    status = int(c_dae_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_dae_differential(c_funloc(f), c_funloc(jac), ctx, flags, int(size(flags), c_size_t), t0, &
                  t1, y, yp, int(size(y), c_size_t), &
                  options, work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_dae_differential

  !> Repair the start values: keep y of each differential variable, find yp of it and y of each algebraic variable.
  function ode_dae_consistent_start(f, jac, differential, ctx, t0, y, yp, options, stats) result(status)
    procedure(ode_residual) :: f
    procedure(ode_dae_jacobian) :: jac
    type(c_ptr), intent(in) :: ctx
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    real(c_double), intent(in) :: t0
    real(c_double), intent(inout) :: y(:), yp(:)
    logical, intent(in) :: differential(:)
    integer(c_int8_t), allocatable :: flags(:)
    if (size(yp) /= size(y) .or. size(differential) /= size(y)) then
      status = ODE_INVALID_INPUT
      return
    end if
    allocate (flags(size(y)))
    flags = merge(1_c_int8_t, 0_c_int8_t, differential)
    status = int(c_dae_consistent_start_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_dae_consistent_start(c_funloc(f), c_funloc(jac), ctx, t0, y, yp, int(size(y), c_size_t), &
                  flags, int(size(flags), c_size_t), &
                  options, work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_dae_consistent_start

  !> The same as ode_dae_consistent_start with a finite-difference Jacobian (no jac).
  function ode_dae_consistent_start_fd(f, differential, ctx, t0, y, yp, options, stats) result(status)
    procedure(ode_residual) :: f
    type(c_ptr), intent(in) :: ctx
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    real(c_double), intent(in) :: t0
    real(c_double), intent(inout) :: y(:), yp(:)
    logical, intent(in) :: differential(:)
    integer(c_int8_t), allocatable :: flags(:)
    if (size(yp) /= size(y) .or. size(differential) /= size(y)) then
      status = ODE_INVALID_INPUT
      return
    end if
    allocate (flags(size(y)))
    flags = merge(1_c_int8_t, 0_c_int8_t, differential)
    status = int(c_dae_consistent_start_fd_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_dae_consistent_start_fd(c_funloc(f), ctx, t0, y, yp, int(size(y), c_size_t), flags, &
                  int(size(flags), c_size_t), &
                  options, work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_dae_consistent_start_fd

  !> Take steps of a fixed size h with BDF of a fixed order, for tests of the order. hist holds order+1 states
  !> (n values each, oldest first) at t0, t0+h, ...; the state at t0+(order+steps)*h goes to y.
  function ode_bdf_fixed(order, steps, f, jac, ctx, t0, h, hist, y) result(status)
    integer, intent(in) :: order, steps
    procedure(ode_rhs) :: f
    procedure(ode_jacobian) :: jac
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, h, hist(:)
    real(c_double), intent(inout) :: y(:)
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    if (order < 0 .or. steps < 0) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_bdf_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_bdf_fixed(int(order, c_size_t), int(steps, c_int32_t), c_funloc(f), c_funloc(jac), &
                  ctx, t0, h, &
                             hist, int(size(hist), c_size_t), y, int(size(y), c_size_t), work, &
                             int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), c_null_ptr))
  end function ode_bdf_fixed

  !> The state at the step fraction s (0 is the end of the last step) from the BDF difference table d
  !> (order+1 rows of size(out) values).
  function ode_bdf_interp(s, order, d, out) result(status)
    real(c_double), intent(in) :: s, d(:)
    integer, intent(in) :: order
    real(c_double), intent(out) :: out(:)
    integer :: status
    if (order < 0) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_bdf_interp(s, int(order, c_size_t), d, int(size(d), c_size_t), out, int(size(out), c_size_t), &
                              c_null_ptr))
  end function ode_bdf_interp

  !> The state at the step fraction theta of a Radau IIA step from y0 and the stage increments z (3 rows of size(y0)).
  function ode_radau5_interp(theta, y0, z, out) result(status)
    real(c_double), intent(in) :: theta, y0(:), z(:)
    real(c_double), intent(out) :: out(:)
    integer :: status
    status = int(c_radau5_interp(theta, y0, int(size(y0), c_size_t), z, int(size(z), c_size_t), out, &
                                 int(size(out), c_size_t), c_null_ptr))
  end function ode_radau5_interp

  !> DOP853 with output at the times t_out (increasing). y_out holds size(y) values for each time, row by row.
  function ode_dop853_solve_dense(f, ctx, t0, y, t_out, y_out, options, stats) result(status)
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t_out(:)
    real(c_double), intent(inout) :: y(:)
    real(c_double), intent(out) :: y_out(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    real(c_double), allocatable :: work(:)
    allocate (work(max(26 * size(y), 1)))
    status = int(c_dop853_solve_dense(c_funloc(f), ctx, t0, y, int(size(y), c_size_t), t_out, &
                                      int(size(t_out), c_size_t), y_out, int(size(y_out), c_size_t), options, work, &
                                      int(size(work), c_size_t), stats, c_null_ptr))
  end function ode_dop853_solve_dense

  !> DOP853 up to the first sign change of g(t, y). event%found is 1 when it stopped at an event (time event%t).
  function ode_dop853_solve_event(f, g, ctx, t0, t1, y, options, event) result(status)
    procedure(ode_rhs) :: f
    procedure(ode_event_fn) :: g
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_event), intent(out) :: event
    integer :: status
    real(c_double), allocatable :: work(:)
    allocate (work(max(26 * (size(y) + 1), 1)))
    status = int(c_dop853_solve_event(c_funloc(f), c_funloc(g), ctx, t0, t1, y, int(size(y), c_size_t), &
                  options, work, &
                                      int(size(work), c_size_t), event, c_null_ptr))
  end function ode_dop853_solve_event

  !> A forward finite-difference Jacobian at (t, y). f0 is f(t, y). jy gets df/dy (row-major, n*n values),
  !> jt gets df/dt (n values).
  function ode_fd_jacobian(f, ctx, t, y, f0, jy, jt) result(status)
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t, y(:), f0(:)
    real(c_double), intent(inout) :: jy(:), jt(:)
    integer :: status
    real(c_double), allocatable :: work(:)
    allocate (work(max(2 * size(y), 1)))
    status = int(c_fd_jacobian(c_funloc(f), ctx, t, y, int(size(y), c_size_t), f0, int(size(f0), c_size_t), &
                               jy, int(size(jy), c_size_t), jt, int(size(jt), c_size_t), work, &
                               int(size(work), c_size_t), c_null_ptr))
  end function ode_fd_jacobian

  !> The cubic Hermite value at t inside the accepted step [t0, t1]: y0, y1 are the states and f0, f1 the
  !> slopes at the ends. out gets size(y0) values.
  function ode_hermite(t0, t1, y0, y1, f0, f1, t, out) result(status)
    real(c_double), intent(in) :: t0, t1, t
    real(c_double), intent(in), target :: y0(:), y1(:), f0(:), f1(:)
    real(c_double), intent(inout) :: out(:)
    integer :: status
    type(ode_accepted) :: step
    step%t0 = t0
    step%t1 = t1
    step%n = int(size(y0), c_size_t)
    if (size(y0) > 0) step%y0 = c_loc(y0)
    if (size(y1) > 0) step%y1 = c_loc(y1)
    if (size(f0) > 0) step%f0 = c_loc(f0)
    if (size(f1) > 0) step%f1 = c_loc(f1)
    if (size(y1) /= size(y0) .or. size(f0) /= size(y0) .or. size(f1) /= size(y0)) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_hermite(step, t, out, int(size(out), c_size_t), c_null_ptr))
  end function ode_hermite

  !> One step of the stiff Rosenbrock method (order 2, error estimate of order 3) with a given Jacobian.
  !> out holds 2*size(y) values: the new state, then the error estimate.
  function ode_rosenbrock23_step(f, jac, ctx, t, h, y, out) result(status)
    procedure(ode_rhs) :: f
    procedure(ode_jac_dt) :: jac
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t, h, y(:)
    real(c_double), intent(inout) :: out(:)
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    status = int(c_rosenbrock23_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_rosenbrock23_step(c_funloc(f), c_funloc(jac), ctx, t, h, y, int(size(y), c_size_t), &
                                     out, int(size(out), c_size_t), work, int(wlen, c_size_t), &
                                     pivots, int(size(y), c_size_t), c_null_ptr))
  end function ode_rosenbrock23_step

  !> Solve a stiff problem from t0 to t1 with the Rosenbrock method and a finite-difference Jacobian.
  function ode_rosenbrock23_fd(f, ctx, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    status = int(c_rosenbrock23_fd_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_rosenbrock23_fd(c_funloc(f), ctx, t0, t1, y, int(size(y), c_size_t), options, work, &
                                   int(wlen, c_size_t), pivots, int(size(y), c_size_t), stats, c_null_ptr))
  end function ode_rosenbrock23_fd

  !> Solve up to the first sign change of g(t, y) with an explicit method (ODE_METHOD_*).
  !> event%found is 1 when it stopped at an event (time event%t).
  function ode_solve_event(method, f, g, ctx, t0, t1, y, options, event) result(status)
    integer, intent(in) :: method
    procedure(ode_rhs) :: f
    procedure(ode_event_fn) :: g
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_event), intent(out) :: event
    integer :: status
    real(c_double), allocatable :: work(:)
    integer :: wl
    status = ode_work_len(method, size(y), wl)
    if (status /= ODE_OK) return
    allocate (work(max(wl + size(y), 1)))
    status = int(c_solve_event(int(method, c_int32_t), c_funloc(f), c_funloc(g), ctx, t0, t1, y, &
                               int(size(y), c_size_t), options, work, int(size(work), c_size_t), event, c_null_ptr))
  end function ode_solve_event

  !> Solve with a number of equal steps and a Richardson error estimate. y gets the end state and
  !> err gets the estimate of its error (size(y) values).
  function ode_solve_fixed_richardson(method, f, ctx, t0, t1, steps, y, err, stats) result(status)
    integer, intent(in) :: method, steps
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:), err(:)
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: stages, wlen
    real(c_double), allocatable :: work(:)
    status = int(c_method_stages(int(method, c_int32_t), stages, c_null_ptr))
    if (status /= ODE_OK) return
    status = int(c_richardson_work_len(stages, int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)))
    status = int(c_solve_fixed_richardson(int(method, c_int32_t), c_funloc(f), ctx, t0, t1, int(steps, c_int32_t), &
                                          y, int(size(y), c_size_t), err, int(size(err), c_size_t), work, &
                                          int(wlen, c_size_t), stats, c_null_ptr))
  end function ode_solve_fixed_richardson

  !> Solve and report each accepted step through a borrowed interpolation table.
  function ode_bdf_observe(f, jac, observe, ctx, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    procedure(ode_jacobian) :: jac
    procedure(ode_bdf_observer) :: observe
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    status = int(c_bdf_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_bdf_observe(c_funloc(f), c_funloc(jac), c_funloc(observe), ctx, t0, t1, y, int(size(y), c_size_t), options, &
                  work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), stats, &
                  c_null_ptr))
  end function ode_bdf_observe

  !> Solve and report each accepted step through a borrowed interpolation table.
  function ode_radau5_observe(f, jac, observe, ctx, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    procedure(ode_jacobian) :: jac
    procedure(ode_radau_observer) :: observe
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    status = int(c_radau5_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(3 * size(y), 1)))
    status = int(c_radau5_observe(c_funloc(f), c_funloc(jac), c_funloc(observe), ctx, t0, t1, y, int(size(y), c_size_t), &
                  options, work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), &
                  stats, c_null_ptr))
  end function ode_radau5_observe

  !> Solve and report each accepted step through a borrowed interpolation table.
  function ode_dae_observe(f, jac, observe, ctx, t0, t1, y, yp, options, stats) result(status)
    procedure(ode_residual) :: f
    procedure(ode_dae_jacobian) :: jac
    procedure(ode_bdf_observer) :: observe
    type(c_ptr), intent(in) :: ctx
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:), yp(:)
    if (size(yp) /= size(y)) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_dae_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_dae_observe(c_funloc(f), c_funloc(jac), c_funloc(observe), ctx, t0, t1, y, yp, int(size(y), c_size_t), &
                  options, work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), stats, c_null_ptr))
  end function ode_dae_observe

  !> Solve with an observer; a nonzero callback result stops after the accepted step.
  function ode_solve_with(method, f, observe, ctx, t0, t1, y, options, stats) result(status)
    integer, intent(in) :: method
    procedure(ode_rhs) :: f
    procedure(ode_observer) :: observe
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    real(c_double), allocatable :: work(:)
    integer :: wl
    status = ode_work_len(method, size(y), wl)
    if (status /= 0) return
    allocate (work(max(wl, 1)))
    status = int(c_solve_with(int(method, c_int32_t), c_funloc(f), c_funloc(observe), ctx, t0, t1, y, &
                         int(size(y), c_size_t), options, work, int(wl, c_size_t), stats, c_null_ptr))
  end function ode_solve_with

  !> Solve and integrate each state component over the time interval.
  function ode_solve_integral(method, f, ctx, t0, t1, y, integral, options, stats) result(status)
    integer, intent(in) :: method
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    real(c_double), intent(out) :: integral(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    real(c_double), allocatable :: work(:)
    integer :: wl
    status = ode_work_len(method, size(y), wl)
    if (status /= 0) return
    allocate (work(max(wl, 1)))
    status = int(c_solve_integral(int(method, c_int32_t), c_funloc(f), ctx, t0, t1, y, &
                         int(size(y), c_size_t), integral, int(size(integral), c_size_t), options, &
                         work, int(wl, c_size_t), stats, c_null_ptr))
  end function ode_solve_integral

  !> Locate a crossing with direction -1 (falling), 0 (either), or 1 (rising).
  function ode_solve_event_dir(method, f, g, ctx, t0, t1, y, options, direction, event) result(status)
    integer, intent(in) :: method, direction
    procedure(ode_rhs) :: f
    procedure(ode_event_fn) :: g
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_event), intent(out) :: event
    integer :: status
    real(c_double), allocatable :: work(:)
    integer :: wl
    status = ode_work_len(method, size(y), wl)
    if (status /= ODE_OK) return
    allocate (work(max(wl + size(y), 1)))
    status = int(c_solve_event_dir(int(method, c_int32_t), c_funloc(f), c_funloc(g), ctx, t0, t1, y, &
                               int(size(y), c_size_t), options, int(direction, c_int32_t), work, &
                               int(size(work), c_size_t), event, c_null_ptr))
  end function ode_solve_event_dir

  !> Solve a stiff problem with the supplied state and time Jacobian.
  function ode_rosenbrock23(f, jac, ctx, t0, t1, y, options, stats) result(status)
    procedure(ode_rhs) :: f
    procedure(ode_jac_dt) :: jac
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1
    real(c_double), intent(inout) :: y(:)
    type(ode_options), intent(in) :: options
    type(ode_stats), intent(out) :: stats
    integer :: status
    integer(c_size_t) :: wlen
    real(c_double), allocatable :: work(:)
    integer(c_size_t), allocatable :: pivots(:)
    status = int(c_rosenbrock23_work_len(int(size(y), c_size_t), wlen, c_null_ptr))
    if (status /= ODE_OK) return
    allocate (work(max(int(wlen), 1)), pivots(max(size(y), 1)))
    status = int(c_rosenbrock23(c_funloc(f), c_funloc(jac), ctx, t0, t1, y, int(size(y), c_size_t), &
                  options, work, int(size(work), c_size_t), pivots, int(size(pivots), c_size_t), &
                  stats, c_null_ptr))
  end function ode_rosenbrock23

  !> Estimate a positive first step; f0 contains f(t0, y), q is the error-estimate order.
  function ode_initial_step(f, ctx, t0, t1, y, f0, q, options, h) result(status)
    procedure(ode_rhs) :: f
    type(c_ptr), intent(in) :: ctx
    real(c_double), intent(in) :: t0, t1, y(:), f0(:)
    integer, intent(in) :: q
    type(ode_options), intent(in) :: options
    real(c_double), intent(out) :: h
    integer :: status
    real(c_double), allocatable :: work(:)
    h = 0.0_c_double
    if (size(f0) /= size(y) .or. q < 0) then
      status = ODE_INVALID_INPUT
      return
    end if
    allocate (work(max(2 * size(y), 1)))
    status = int(c_initial_step(c_funloc(f), ctx, t0, t1, y, f0, int(size(y), c_size_t), &
                               int(q, c_int32_t), options, work, int(size(work), c_size_t), h, c_null_ptr))
  end function ode_initial_step

  !> Give the three Radau nodes and the nine matrix entries in row-major order.
  function ode_radau5_tableau(c, a) result(status)
    real(c_double), intent(out) :: c(:), a(:)
    integer :: status
    if (size(c) < 3 .or. size(a) < 9) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_radau5_tableau(c, a, c_null_ptr))
  end function ode_radau5_tableau

  !> Give the storage length of a band matrix.
  function ode_band_len(n, kl, ku, length) result(status)
    integer, intent(in) :: n, kl, ku
    integer, intent(out) :: length
    integer :: status
    integer(c_size_t) :: out
    length = 0
    if (n < 0 .or. kl < 0 .or. ku < 0) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_band_len(int(n, c_size_t), int(kl, c_size_t), int(ku, c_size_t), out, c_null_ptr))
    if (status /= ODE_OK) return
    if (out < 0_c_size_t .or. out > int(huge(length), c_size_t)) then
      status = ODE_INVALID_INPUT
      return
    end if
    length = int(out)
  end function ode_band_len

  !> Give the work length for DOP853.
  function ode_dop853_work_len(n, length) result(status)
    integer, intent(in) :: n
    integer, intent(out) :: length
    integer :: status
    integer(c_size_t) :: out
    length = 0
    if (n < 0) then
      status = ODE_INVALID_INPUT
      return
    end if
    status = int(c_dop853_work_len(int(n, c_size_t), out, c_null_ptr))
    if (status /= ODE_OK) return
    if (out < 0_c_size_t .or. out > int(huge(length), c_size_t)) then
      status = ODE_INVALID_INPUT
      return
    end if
    length = int(out)
  end function ode_dop853_work_len
end module ricemath_ode
