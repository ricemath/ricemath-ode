!> Tests of fd_jacobian, hermite, rosenbrock23_step, rosenbrock23_fd, solve_event and
!> solve_fixed_richardson of the Fortran binding. fd_jacobian and solve_fixed_richardson replay the
!> reference files tests/data/fd_jacobian.tsv and tests/data/fixed_richardson.tsv (read in place) at the
!> bound of each row. Each function also gets an invalid input.
module extra_rhs
  use, intrinsic :: iso_c_binding
  implicit none
contains
  subroutine decay(t, y, dy, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    real(c_double), intent(out) :: dy(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    dy(1) = -y(1) + 0.0_c_double * t
    if (n > 1_c_size_t .or. c_associated(ctx)) dy(1) = -y(1)
  end subroutine decay
  subroutine oscillator(t, y, dy, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    real(c_double), intent(out) :: dy(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    dy(1) = y(2) + 0.0_c_double * t
    dy(2) = -y(1)
    if (n > 2_c_size_t .or. c_associated(ctx)) dy(2) = -y(1)
  end subroutine oscillator
  subroutine logistic(t, y, dy, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    real(c_double), intent(out) :: dy(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    dy(1) = y(1) * (1.0_c_double - y(1)) + 0.0_c_double * t
    if (n > 1_c_size_t .or. c_associated(ctx)) dy(1) = y(1) * (1.0_c_double - y(1))
  end subroutine logistic
  !> The Jacobian of decay.
  subroutine decay_jac(t, y, dfdy, dfdt, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    real(c_double), intent(out) :: dfdy(*)
    real(c_double), intent(out) :: dfdt(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    dfdy(1) = -1.0_c_double + 0.0_c_double * (t + y(1) + real(n))
    dfdt(1) = 0.0_c_double
    if (c_associated(ctx)) dfdt(1) = 0.0_c_double
  end subroutine decay_jac
  !> The event function y - 0.5.
  function half(t, y, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_double) :: half
    half = y(1) - 0.5_c_double + 0.0_c_double * (t + real(n))
    if (c_associated(ctx)) half = half + 0.0_c_double
  end function half
end module extra_rhs

program test_extra
  use, intrinsic :: iso_c_binding
  use ricemath_ode
  use extra_rhs
  implicit none
  integer :: failures = 0
  integer :: rows_fd = 0, rows_rich = 0

  call replay_fd()
  call replay_rich()
  call check_others()
  print '(a,i0,a,i0,a)', 'rows replayed: ', rows_fd, ' fd_jacobian, ', rows_rich, ' solve_fixed_richardson.'
  if (failures /= 0) then
    print '(i0,a)', failures, ' check(s) failed.'
    error stop 1
  end if
  print '(a)', 'all tests passed'

contains
  subroutine check(ok, text)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: text
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', text
    end if
  end subroutine check

  function kind_of(status) result(kind)
    integer, intent(in) :: status
    integer :: kind
    kind = iand(status, 255)
  end function kind_of

  !> Split a line at tabs. Fields hold up to 64 characters.
  subroutine split(line, f, nf)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: f(12)
    integer, intent(out) :: nf
    integer :: i, start
    nf = 0
    f = ''
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(min(i, len(line)):min(i, len(line))) == char(9)) then
        if (nf < 12) then
          nf = nf + 1
          f(nf) = line(start:i - 1)
        end if
        start = i + 1
      end if
    end do
  end subroutine split

  function num(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double) :: v
    integer :: ios
    read (text, *, iostat=ios) v
    if (ios /= 0) v = -huge(1.0_c_double)
  end function num

  !> The numbers of a list with ';' between them.
  function nums(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double), allocatable :: v(:)
    character(len=len(text)) :: t
    integer :: i, k
    t = text
    k = 1
    do i = 1, len_trim(t)
      if (t(i:i) == ';') then
        t(i:i) = ' '
        k = k + 1
      end if
    end do
    allocate (v(k))
    read (t, *) v
  end function nums

  subroutine replay_fd()
    character(len=2048) :: line
    character(len=64) :: f(12)
    integer :: unit, ios, nf, i, j, n
    real(c_double), allocatable :: y(:), f0(:), jy(:), jt(:), dy(:)
    real(c_double) :: t, o, k, scale, got
    integer :: st
    open (newunit=unit, file='../tests/data/fd_jacobian.tsv', status='old', action='read', iostat=ios)
    if (ios /= 0) open (newunit=unit, file='tests/data/fd_jacobian.tsv', status='old', action='read', iostat=ios)
    call check(ios == 0, 'fd_jacobian.tsv opens')
    if (ios /= 0) return
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, f, nf)
      if (trim(f(1)) /= 'fd_jacobian' .or. trim(f(2)) /= 'O') cycle
      if (trim(f(3)) /= 'oscillator' .and. trim(f(3)) /= 'logistic') cycle
      t = num(f(4))
      y = nums(f(5))
      i = int(num(f(6)))
      j = int(num(f(7)))
      o = num(f(8))
      k = num(f(9))
      scale = num(f(10))
      n = size(y)
      allocate (f0(n), jy(n * n), jt(n), dy(n))
      if (trim(f(3)) == 'oscillator') then
        call oscillator(t, y, f0, int(n, c_size_t), c_null_ptr)
        st = ode_fd_jacobian(oscillator, c_null_ptr, t, y, f0, jy, jt)
      else
        call logistic(t, y, f0, int(n, c_size_t), c_null_ptr)
        st = ode_fd_jacobian(logistic, c_null_ptr, t, y, f0, jy, jt)
      end if
      call check(st == ODE_OK, 'fd_jacobian status')
      if (j == n) then
        got = jt(i + 1)
      else
        got = jy(i * n + j + 1)
      end if
      call check(abs(got - o) <= k * sqrt(epsilon(1.0_c_double)) * max(1.0_c_double, abs(o), scale), &
                 'fd_jacobian row '//trim(f(3)))
      rows_fd = rows_fd + 1
      deallocate (f0, jy, jt, dy)
    end do
    close (unit)
    call check(rows_fd == 48, 'all 48 oscillator and logistic route O rows replayed')
  end subroutine replay_fd

  function method_code(name) result(code)
    character(len=*), intent(in) :: name
    integer :: code
    select case (trim(name))
    case ('bs23'); code = ODE_METHOD_BS23
    case ('dopri5'); code = ODE_METHOD_DOPRI5
    case ('rkf45'); code = ODE_METHOD_RKF45
    case ('cash_karp'); code = ODE_METHOD_CASH_KARP
    case ('rk4'); code = ODE_METHOD_RK4
    case ('euler'); code = ODE_METHOD_EULER
    case ('midpoint'); code = ODE_METHOD_MIDPOINT
    case ('heun'); code = ODE_METHOD_HEUN
    case ('ralston'); code = ODE_METHOD_RALSTON
    case ('ssprk3'); code = ODE_METHOD_SSPRK3
    case ('rk38'); code = ODE_METHOD_RK38
    case default; code = -1
    end select
  end function method_code

  subroutine replay_rich()
    character(len=2048) :: line
    character(len=64) :: f(12)
    integer :: unit, ios, nf, steps, i, m, st
    real(c_double) :: y1(1), y2(2), e1(1), e2(2), o, k, scale, got
    type(ode_stats) :: stats
    open (newunit=unit, file='../tests/data/fixed_richardson.tsv', status='old', action='read', iostat=ios)
    if (ios /= 0) open (newunit=unit, file='tests/data/fixed_richardson.tsv', status='old', action='read', iostat=ios)
    call check(ios == 0, 'fixed_richardson.tsv opens')
    if (ios /= 0) return
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, f, nf)
      if (trim(f(10)) == 'error') cycle
      m = method_code(f(2))
      if (m < 0) cycle
      steps = int(num(f(4)))
      i = int(num(f(5)))
      o = num(f(6))
      k = num(f(7))
      scale = num(f(8))
      select case (trim(f(3)))
      case ('decay')
        y1 = 1.0_c_double
        st = ode_solve_fixed_richardson(m, decay, c_null_ptr, 0.0_c_double, 1.0_c_double, steps, y1, e1, stats)
        got = merge(y1(1), e1(1), trim(f(10)) == 'y')
      case ('logistic')
        y1 = 0.25_c_double
        st = ode_solve_fixed_richardson(m, logistic, c_null_ptr, 0.0_c_double, 1.0_c_double, steps, y1, e1, stats)
        got = merge(y1(1), e1(1), trim(f(10)) == 'y')
      case ('oscillator')
        y2 = [1.0_c_double, 0.0_c_double]
        st = ode_solve_fixed_richardson(m, oscillator, c_null_ptr, 0.0_c_double, 1.0_c_double, steps, y2, e2, stats)
        got = merge(y2(i + 1), e2(i + 1), trim(f(10)) == 'y')
      case default
        cycle
      end select
      call check(st == ODE_OK, 'solve_fixed_richardson status')
      call check(abs(got - o) <= k * epsilon(1.0_c_double) * scale, 'solve_fixed_richardson '//trim(f(2))//' '//trim(f(3)))
      rows_rich = rows_rich + 1
    end do
    close (unit)
    call check(rows_rich > 0, 'solve_fixed_richardson rows replayed')
  end subroutine replay_rich

  subroutine check_others()
    real(c_double) :: y(1), e(1), out(2), t, jy(1), jt(1), f0(1), o1(1)
    real(c_double) :: y0(1), y1(1), d0(1), d1(1)
    type(ode_options) :: opts
    type(ode_stats) :: stats
    type(ode_event) :: ev
    integer :: st
    ! invalid inputs
    y = 1.0_c_double
    st = ode_solve_fixed_richardson(ODE_METHOD_RK4, decay, c_null_ptr, 0.0_c_double, 1.0_c_double, 0, y, e, stats)
    call check(kind_of(st) == ODE_INVALID_INPUT, 'richardson: zero steps is invalid')
    st = ode_solve_fixed_richardson(99, decay, c_null_ptr, 0.0_c_double, 1.0_c_double, 4, y, e, stats)
    call check(st /= ODE_OK, 'richardson: unknown method is an error')
    f0 = -1.0_c_double
    st = ode_fd_jacobian(decay, c_null_ptr, 0.0_c_double, y, f0, jy, jt)
    call check(st == ODE_OK, 'fd_jacobian of decay')
    call check(abs(jy(1) + 1.0_c_double) < 1.0e-6_c_double .and. abs(jt(1)) < 1.0e-6_c_double, 'fd_jacobian values')
    st = ode_fd_jacobian(decay, c_null_ptr, 0.0_c_double, y, [f0, f0], jy, jt)
    call check(kind_of(st) == ODE_INVALID_INPUT, 'fd_jacobian: a wrong f0 length is invalid'); print *, st
    ! hermite: a cubic is exact for y = t^3 on [0, 1]
    y0 = 0.0_c_double; y1 = 1.0_c_double; d0 = 0.0_c_double; d1 = 3.0_c_double
    st = ode_hermite(0.0_c_double, 1.0_c_double, y0, y1, d0, d1, 0.5_c_double, o1)
    call check(st == ODE_OK .and. abs(o1(1) - 0.125_c_double) < 1.0e-14_c_double, 'hermite is exact for a cubic')
    st = ode_hermite(0.0_c_double, 1.0_c_double, y0, y1, d0, d1, 0.5_c_double, out(1:0))
    call check(kind_of(st) == ODE_INVALID_INPUT, 'hermite: a short out is invalid'); print *, st
    ! rosenbrock23_step and rosenbrock23_fd on y' = -y
    st = ode_rosenbrock23_step(decay, decay_jac, c_null_ptr, 0.0_c_double, 0.01_c_double, y, out)
    call check(st == ODE_OK .and. abs(out(1) - exp(-0.01_c_double)) < 1.0e-5_c_double, 'rosenbrock23_step value')
    st = ode_rosenbrock23_step(decay, decay_jac, c_null_ptr, 0.0_c_double, 0.01_c_double, y, out(1:1))
    call check(kind_of(st) == ODE_INVALID_INPUT, 'rosenbrock23_step: a short out is invalid')
    st = ode_default_options(opts)
    opts%rtol = 1.0e-8_c_double
    opts%atol = 1.0e-10_c_double
    y = 1.0_c_double
    st = ode_rosenbrock23_fd(decay, c_null_ptr, 0.0_c_double, 1.0_c_double, y, opts, stats)
    call check(st == ODE_OK .and. abs(y(1) - exp(-1.0_c_double)) < 1.0e-5_c_double, 'rosenbrock23_fd value')
    y = 1.0_c_double
    st = ode_rosenbrock23_fd(decay, c_null_ptr, 0.0_c_double, ieee_nan(), y, opts, stats)
    call check(kind_of(st) == ODE_INVALID_INPUT, 'rosenbrock23_fd: a NaN end time is invalid')
    ! solve_event: y' = -y from 1 reaches 0.5 at ln 2
    y = 1.0_c_double
    st = ode_solve_event(ODE_METHOD_DOPRI5, decay, half, c_null_ptr, 0.0_c_double, 2.0_c_double, y, opts, ev)
    t = ev%t
    call check(st == ODE_OK .and. ev%found == 1 .and. abs(t - log(2.0_c_double)) < 1.0e-6_c_double, 'solve_event time')
    st = ode_solve_event(ODE_METHOD_DOPRI5, decay, half, c_null_ptr, 0.0_c_double, 2.0_c_double, y(1:0), opts, ev)
    call check(kind_of(st) == ODE_INVALID_INPUT, 'solve_event: an empty state is invalid')
  end subroutine check_others

  function ieee_nan() result(v)
    real(c_double) :: v
    v = 0.0_c_double
    v = v / v
  end function ieee_nan
end program test_extra
