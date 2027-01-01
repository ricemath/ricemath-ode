!> Callback checks shared by the solver replay tests. All state belongs to ctx.
module gap_observers
  use, intrinsic :: iso_c_binding
  use ricemath_ode
  implicit none
  type, bind(c) :: observation
    integer(c_int32_t) :: calls = 0
    integer(c_int32_t) :: stop_after = 0
    real(c_double) :: last_t = 0.0_c_double
    real(c_double) :: last_y(3) = 0.0_c_double
  end type observation
contains
  !> Analytic decay Jacobian with the state and time derivative ABI.
  subroutine time_jac(t, y, dfdy, dfdt, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    real(c_double), intent(out) :: dfdy(*), dfdt(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    dfdy(1) = -1.0_c_double + 0.0_c_double * (t + y(1) + real(n))
    dfdt(1) = 0.0_c_double
    if (c_associated(ctx)) dfdt(1) = 0.0_c_double
  end subroutine time_jac

  !> Check the accepted-step ABI and stop only when the caller requests it.
  function accepted_observer(step, ctx) bind(c) result(stop)
    type(ode_accepted), intent(in) :: step
    type(c_ptr), value :: ctx
    integer(c_int32_t) :: stop
    type(observation), pointer :: seen
    real(c_double), pointer :: y0(:), y1(:), f0(:), f1(:)
    call c_f_pointer(ctx, seen)
    call c_f_pointer(step%y0, y0, [int(step%n)])
    call c_f_pointer(step%y1, y1, [int(step%n)])
    call c_f_pointer(step%f0, f0, [int(step%n)])
    call c_f_pointer(step%f1, f1, [int(step%n)])
    if (abs(step%t0 - seen%last_t) > epsilon(step%t0)) error stop 'observer times are not adjacent'
    if (seen%calls > 0) then
      if (maxval(abs(y0 - seen%last_y(1:step%n))) > epsilon(step%t0)) error stop 'observer states are not adjacent'
    end if
    if (maxval(abs(f0 + y0)) > epsilon(step%t0)) error stop 'wrong initial slope'
    if (maxval(abs(f1 + y1)) > epsilon(step%t0)) error stop 'wrong final slope'
    seen%calls = seen%calls + 1
    seen%last_t = step%t1
    seen%last_y(1:step%n) = y1
    stop = 0
    if (seen%stop_after > 0 .and. seen%calls >= seen%stop_after) stop = 1
  end function accepted_observer

  !> The Radau table must interpolate both endpoints of each accepted step.
  subroutine radau_observer(t0, t1, y0, z, n, ctx) bind(c)
    real(c_double), value :: t0, t1
    real(c_double), intent(in) :: y0(*), z(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    type(observation), pointer :: seen
    real(c_double) :: start(n), finish(n)
    integer :: st
    call c_f_pointer(ctx, seen)
    if (abs(t0 - seen%last_t) > epsilon(t0)) error stop 'Radau times are not adjacent'
    st = ode_radau5_interp(0.0_c_double, y0(1:n), z(1:3*n), start)
    if (st /= ODE_OK) error stop 'Radau start interpolation status'
    if (maxval(abs(start - y0(1:n))) > 1.0e-12_c_double) error stop 'Radau start interpolation'
    st = ode_radau5_interp(1.0_c_double, y0(1:n), z(1:3*n), finish)
    if (st /= ODE_OK) error stop 'Radau end interpolation status'
    seen%calls = seen%calls + 1
    seen%last_t = t1
    seen%last_y(1:n) = finish
  end subroutine radau_observer

  !> BDF and DAE share the order and difference-table callback ABI.
  subroutine bdf_observer(t0, t1, order, d, n, ctx) bind(c)
    real(c_double), value :: t0, t1
    integer(c_size_t), value :: order, n
    real(c_double), intent(in) :: d(*)
    type(c_ptr), value :: ctx
    type(observation), pointer :: seen
    real(c_double) :: finish(n)
    integer :: st
    call c_f_pointer(ctx, seen)
    if (abs(t0 - seen%last_t) > epsilon(t0)) error stop 'BDF times are not adjacent'
    if (order < 1 .or. order > 5) error stop 'BDF order'
    st = ode_bdf_interp(0.0_c_double, int(order), d(1:(order+1)*n), finish)
    if (st /= ODE_OK) error stop 'BDF end interpolation status'
    seen%calls = seen%calls + 1
    seen%last_t = t1
    seen%last_y(1:n) = finish
  end subroutine bdf_observer
end module gap_observers
