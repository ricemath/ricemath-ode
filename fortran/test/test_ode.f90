!> Tests of the Fortran binding. They replay the decay rows of the fixture file
!> tests/fixtures/cases.tsv (solve and solve_fixed) and check the other functions against
!> results that the C library gives.
module decay_rhs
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
end module decay_rhs

program test_ode
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use decay_rhs
  use ricemath_ode
  implicit none

  integer :: failures = 0
  integer :: replayed = 0
  integer :: rejected = 0

  call replay_fixture()
  call check_linear()
  call check_misc()
  call check_rejects()
  call check_dop853()

  print '(a,i0,a,i0,a)', 'fixture rows replayed: ', replayed, ', rejected inputs checked: ', rejected, '.'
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
      print '(2a)', 'FAILED: ', text
    end if
  end subroutine check

  function method_code(name) result(code)
    character(len=*), intent(in) :: name
    integer :: code
    select case (trim(name))
    case ('bs23'); code = ODE_METHOD_BS23
    case ('dopri5'); code = ODE_METHOD_DOPRI5
    case ('rkf45'); code = ODE_METHOD_RKF45
    case ('cash_karp'); code = ODE_METHOD_CASH_KARP
    case ('rk4'); code = ODE_METHOD_RK4
    case default; code = -1
    end select
  end function method_code

  !> Split a line at tabs into at most 24 fields.
  subroutine split(line, fields, count)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: fields(24)
    integer, intent(out) :: count
    integer :: start, i
    count = 0
    fields = ''
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == char(9)) then
        if (count < 24) then
          count = count + 1
          fields(count) = line(start:i - 1)
        end if
        start = i + 1
      end if
    end do
  end subroutine split

  function number(text) result(x)
    character(len=*), intent(in) :: text
    real(c_double) :: x
    integer :: ios
    character(len=64) :: word
    word = adjustl(text)
    if (word == 'nan' .or. word == 'NaN') then
      x = ieee_value(1.0_c_double, ieee_quiet_nan)
      return
    end if
    if (word == 'inf' .or. word == '+inf' .or. word == 'Infinity') then
      x = ieee_value(1.0_c_double, ieee_positive_inf)
      return
    end if
    if (word == '-inf' .or. word == '-Infinity') then
      x = ieee_value(1.0_c_double, ieee_negative_inf)
      return
    end if
    read (word, *, iostat=ios) x
    if (ios /= 0) x = -huge(1.0_c_double)
  end function number

  subroutine replay_fixture()
    character(len=1024) :: path, line
    character(len=64) :: f(24)
    integer :: unit, ios, n, status, method, steps
    real(c_double) :: y(1), o, scale, k, u, t0, t1
    type(ode_options) :: opts
    type(ode_stats) :: stats
    logical :: expect_error, found
    call get_environment_variable('RICEMATH_ODE_FIXTURES', path, status=ios)
    if (ios /= 0) then
      path = '../tests/fixtures/cases.tsv'
      inquire (file=trim(path), exist=found)
      if (.not. found) path = 'tests/fixtures/cases.tsv'
    end if
    open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    call check(ios == 0, 'the fixture file opens')
    if (ios /= 0) return
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, f, n)
      if (n < 18) cycle
      if (trim(f(3)) /= 'decay' .or. trim(f(4)) /= '-') cycle
      if (trim(f(1)) /= 'solve' .and. trim(f(1)) /= 'solve_fixed') cycle
      method = method_code(f(2))
      if (method < 0) cycle
      t0 = number(f(5))
      t1 = number(f(6))
      expect_error = trim(f(11)) /= '-'
      y(1) = 1.0_c_double
      if (trim(f(1)) == 'solve') then
        call check(ode_default_options(opts) == ODE_OK, 'default options')
        if (trim(f(7)) /= '-') opts%rtol = number(f(7))
        if (trim(f(8)) /= '-') opts%atol = number(f(8))
        ! A dash means the default max_steps. nint of that text is not a step limit.
        if (trim(f(9)) /= '-') opts%max_steps = int(nint(number(f(9))), c_int32_t)
        status = ode_solve(method, decay, c_null_ptr, t0, t1, y, opts, stats)
      else
        steps = nint(number(f(9)))
        status = ode_solve_fixed(method, decay, c_null_ptr, t0, t1, steps, y, stats)
      end if
      if (expect_error) then
        call check(status /= ODE_OK, 'a row with an error gives an error status: '//trim(f(1))//' '//trim(f(11)))
        rejected = rejected + 1
      else
        o = number(f(12))
        scale = number(f(15))
        k = number(f(16))
        u = merge(epsilon(1.0_c_double), 1.0_c_double, trim(f(14)) == 'eps')
        call check(status == ODE_OK, 'a row without an error gives status 0')
        call check(abs(y(1) - o) <= k * u * scale, 'the result agrees with the fixture: '//trim(f(1))//' '//trim(f(2)))
        replayed = replayed + 1
      end if
    end do
    close (unit)
    call check(replayed > 30, 'enough fixture rows were replayed')
    call check(rejected > 0, 'fixture rows with an error were replayed')
  end subroutine replay_fixture

  subroutine check_linear()
    real(c_double) :: a(4), b(2), det
    integer(c_size_t) :: piv(2)
    a = [4.0_c_double, 3.0_c_double, 6.0_c_double, 3.0_c_double]
    b = [10.0_c_double, 12.0_c_double]
    call check(ode_lu_factor(a, 2, piv) == ODE_OK, 'lu_factor')
    call check(ode_lu_det(a, 2, piv, det) == ODE_OK, 'lu_det status')
    call check(abs(det + 6.0_c_double) < 1e-12_c_double, 'lu_det of the example is -6')
    call check(ode_lu_solve(a, 2, piv, b) == ODE_OK, 'lu_solve')
    call check(abs(b(1) - 1.0_c_double) < 1e-12_c_double .and. abs(b(2) - 2.0_c_double) < 1e-12_c_double, &
               'lu_solve gives 1 and 2')
  end subroutine check_linear

  subroutine check_misc()
    real(c_double) :: norm
    integer :: wl
    type(ode_options) :: opts
    call check(ode_default_options(opts) == ODE_OK, 'default options')
    call check(ode_validate_options(opts) == ODE_OK, 'default options are valid')
    call check(ode_work_len(ODE_METHOD_DOPRI5, 2, wl) == ODE_OK .and. wl > 0, 'work_len')
    call check(ode_error_norm([1.0_c_double], [1.0_c_double], [1.0_c_double], 1.0_c_double, 0.0_c_double, norm) &
               == ODE_OK, 'error_norm status')
    call check(abs(norm - 1.0_c_double) < 1e-12_c_double, 'error_norm of a simple case is 1')
    call check(len(ode_version()) > 0, 'the version is not empty')
    call check(ode_error_name(ODE_INVALID_INPUT) == 'invalid_input', 'the error kind name')
  end subroutine check_misc

  subroutine check_rejects()
    real(c_double) :: a(4), b(1), y(1)
    integer(c_size_t) :: piv(2)
    type(ode_options) :: opts
    type(ode_stats) :: stats
    ! A singular matrix: the caller gets a status and the program goes on.
    a = [1.0_c_double, 2.0_c_double, 2.0_c_double, 4.0_c_double]
    call check(ode_lu_factor(a, 2, piv) == ODE_SINGULAR_MATRIX, 'a singular matrix gives the singular status')
    ! A matrix of the wrong size.
    call check(ode_lu_factor(a, 3, piv) /= ODE_OK, 'a wrong size gives a status')
    ! A bad method and bad times.
    y = 1.0_c_double
    call check(ode_default_options(opts) == ODE_OK, 'default options')
    call check(ode_solve(99, decay, c_null_ptr, 0.0_c_double, 1.0_c_double, y, opts, stats) /= ODE_OK, &
               'an unknown method gives a status')
    call check(ode_solve(ODE_METHOD_DOPRI5, decay, c_null_ptr, 0.0_c_double, ieee_value(1.0_c_double, ieee_positive_inf), &
                         y, opts, stats) /= ODE_OK, 'an infinite end time gives a status')
    b = 0.0_c_double
    call check(ode_error_norm([1.0_c_double], [1.0_c_double, 2.0_c_double], [1.0_c_double], 1.0_c_double, &
                              1.0_c_double, b(1)) /= ODE_OK, 'sizes that differ give a status')
    rejected = rejected + 5
  end subroutine check_rejects

  !> The DOP853 calls: the solve rows replay tests/data/dop853.tsv (decay), the step and dense
  !> calls are compared with exp(-t), and bad input gives a status.
  subroutine check_dop853()
    character(len=1024) :: path, line
    character(len=64) :: f(6)
    integer :: unit, ios, status, i, j, n, rows
    real(c_double) :: y(1), yn(1), e5(1), e3(1), k(16), rc(7), out(1), norm, want, t
    type(ode_options) :: opts
    type(ode_stats) :: stats
    call get_environment_variable('RICEMATH_ODE_FIXTURES', path, status=ios)
    if (ios /= 0) path = '../tests/fixtures/cases.tsv'
    i = index(path, 'fixtures/cases.tsv')
    if (i > 0) path = path(1:i - 1)//'data/dop853.tsv'
    open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    call check(ios == 0, 'the dop853 reference file opens')
    rows = 0
    call check(ode_default_options(opts) == ODE_OK, 'dop853 default options')
    opts%rtol = 1.0e-13_c_double
    opts%atol = 1.0e-15_c_double
    do while (ios == 0)
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      n = 1
      do j = 1, 6
        i = index(line(n:), char(9))
        if (i == 0) then
          f(j) = line(n:)
        else
          f(j) = line(n:n + i - 2)
          n = n + i
        end if
      end do
      if (trim(f(3)) /= 'decay') cycle
      y(1) = 1.0_c_double
      status = ode_dop853_solve(decay, c_null_ptr, 0.0_c_double, number(f(4)), y, opts, stats)
      call check(status == ODE_OK, 'dop853_solve status on a reference row')
      want = number(f(6))
      call check(abs(y(1) - want) <= 1.0e-10_c_double * max(abs(want), 1.0e-3_c_double), &
                 'dop853_solve matches the reference value')
      rows = rows + 1
      replayed = replayed + 1
    end do
    close (unit)
    call check(rows == 6, 'six dop853 decay rows were replayed')
    ! one step of size 0.1 and its error norm
    y(1) = 1.0_c_double
    k = 0.0_c_double
    k(1) = -1.0_c_double
    call check(ode_dop853_step(decay, c_null_ptr, 0.0_c_double, 0.1_c_double, y, k, yn, e5, e3) == ODE_OK, &
               'dop853_step status')
    call check(abs(yn(1) - exp(-0.1_c_double)) < 1.0e-10_c_double, 'dop853_step gives exp(-0.1)')
    call check(ode_dop853_error_norm(e5, e3, y, yn, 1.0e-6_c_double, 1.0e-6_c_double, norm) == ODE_OK, &
               'dop853_error_norm status')
    call check(norm >= 0.0_c_double .and. norm < 1.0_c_double, 'dop853_error_norm is small for an accepted step')
    call check(ode_dop853_dense_prepare(decay, c_null_ptr, 0.0_c_double, 0.1_c_double, y, yn, k, rc) == ODE_OK, &
               'dop853_dense_prepare status')
    t = 0.05_c_double
    call check(ode_dop853_dense_eval(0.0_c_double, 0.1_c_double, y, rc, t, out) == ODE_OK, 'dop853_dense_eval status')
    call check(abs(out(1) - exp(-t)) < 1.0e-10_c_double, 'dop853_dense_eval gives exp(-0.05)')
    ! invalid input
    k = 0.0_c_double
    k(1) = -1.0_c_double
    call check(ode_dop853_step(decay, c_null_ptr, 0.0_c_double, ieee_value(1.0_c_double, ieee_quiet_nan), y, k, yn, e5, &
                               e3) /= ODE_OK, 'dop853_step with a NaN h is rejected')
    call check(ode_dop853_error_norm([1.0_c_double, 2.0_c_double], e3, y, yn, 1.0_c_double, 1.0_c_double, norm) &
               == ODE_INVALID_INPUT, 'dop853_error_norm with sizes that differ is rejected')
    y(1) = 1.0_c_double
    opts%rtol = -1.0_c_double
    call check(ode_dop853_solve(decay, c_null_ptr, 0.0_c_double, 1.0_c_double, y, opts, stats) /= ODE_OK, &
               'dop853_solve with a negative rtol is rejected')
    rejected = rejected + 3
  end subroutine check_dop853

end program test_ode
