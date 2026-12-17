module example_decay_rhs
  use, intrinsic :: iso_c_binding
  implicit none
contains
  !> The rule y' = -y.
  subroutine decay(t, y, dy, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    real(c_double), intent(out) :: dy(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    dy(1) = -y(1)
    if (n > 1_c_size_t) dy(1) = dy(1) + 0.0_c_double * t
    if (c_associated(ctx)) dy(1) = dy(1) + 0.0_c_double
  end subroutine decay
end module example_decay_rhs

program example
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use example_decay_rhs
  use ricemath_ode
  implicit none
  type(ode_options) :: opts
  type(ode_stats) :: stats
  real(c_double) :: y(1)
  integer :: status

  status = ode_default_options(opts)
  opts%rtol = 1.0e-8_c_double
  opts%atol = 1.0e-10_c_double
  y(1) = 1.0_c_double
  status = ode_solve(ODE_METHOD_DOPRI5, decay, c_null_ptr, 0.0_c_double, 1.0_c_double, y, opts, stats)
  if (status /= ODE_OK) then
    print '(2a)', 'error: ', ode_error_name(status)
    stop 1
  end if
  print '(a,f10.6)', 'y(1) = ', y(1)

  y(1) = 1.0_c_double
  status = ode_solve(ODE_METHOD_DOPRI5, decay, c_null_ptr, 0.0_c_double, &
                     ieee_value(1.0_c_double, ieee_positive_inf), y, opts, stats)
  print '(2a)', 'error: ', ode_error_name(status)
end program example
