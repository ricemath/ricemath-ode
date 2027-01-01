!> Reference problems with unique C binding labels for the gap replay executable.
module gap_problems
  use, intrinsic :: iso_c_binding
  implicit none
contains
  subroutine gap_decay(t, y, dy, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    real(c_double), intent(out) :: dy(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    dy(1) = -y(1)
    if (n > 1_c_size_t) dy(1) = dy(1) + 0.0_c_double * t
    if (c_associated(ctx)) dy(1) = dy(1) + 0.0_c_double
  end subroutine gap_decay
  function gap_half(t, y, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_double) :: gap_half
    gap_half = y(1) - 0.5_c_double + 0.0_c_double * (t + real(n))
    if (c_associated(ctx)) gap_half = gap_half + 0.0_c_double
  end function gap_half
  subroutine gap_decay_jac(t, y, dfdy, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    real(c_double), intent(out) :: dfdy(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    dfdy(1) = -1.0_c_double + 0.0_c_double * (t + y(1) + real(n))
    if (c_associated(ctx)) dfdy(1) = dfdy(1) + 0.0_c_double
  end subroutine gap_decay_jac
  subroutine gap_oscillator(t, y, dy, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    real(c_double), intent(out) :: dy(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    dy(1) = y(2) + 0.0_c_double * t
    dy(2) = -y(1)
    if (n > 2_c_size_t .or. c_associated(ctx)) dy(2) = -y(1)
  end subroutine gap_oscillator
  subroutine gap_robertson(t, y, yp, out, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*), yp(*)
    real(c_double), intent(out) :: out(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    out(1) = yp(1) + 0.04_c_double * y(1) - 1.0e4_c_double * y(2) * y(3) + 0.0_c_double * t
    out(2) = yp(2) - 0.04_c_double * y(1) + 1.0e4_c_double * y(2) * y(3) + 3.0e7_c_double * y(2)**2
    out(3) = y(1) + y(2) + y(3) - 1.0_c_double
    if (n > 3_c_size_t .or. c_associated(ctx)) out(1) = out(1) + 0.0_c_double
  end subroutine gap_robertson
  subroutine gap_robertson_jac(t, y, yp, c, out, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*), yp(*)
    real(c_double), value :: c
    real(c_double), intent(out) :: out(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    out(1:9) = [0.04_c_double + c, -1.0e4_c_double * y(3), -1.0e4_c_double * y(2), &
                -0.04_c_double, 1.0e4_c_double * y(3) + 6.0e7_c_double * y(2) + c, 1.0e4_c_double * y(2), &
                1.0_c_double, 1.0_c_double, 1.0_c_double] + 0.0_c_double * (t + yp(1) + real(n))
    if (c_associated(ctx)) out(1) = out(1) + 0.0_c_double
  end subroutine gap_robertson_jac
  !> The two-state rule used by start_step in tests/plain_api.rs.
  subroutine plain_rhs(t, y, dy, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    real(c_double), intent(out) :: dy(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    dy(1) = -1.3_c_double * y(1) + 0.21_c_double * y(2) + 0.0_c_double * (t + real(n))
    dy(2) = 0.77_c_double * y(1) - 2.9_c_double * y(2)
    if (c_associated(ctx)) dy(1) = dy(1) + 0.0_c_double
  end subroutine plain_rhs
end module gap_problems
