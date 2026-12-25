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

  interface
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
    function c_radau5_mass(f, jac, mass, mass_len, ctx, t0, t1, y, n, options, work, work_len, pivots, pivots_len, out, detail) &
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
            ode_error_name, ode_version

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

end module ricemath_ode
