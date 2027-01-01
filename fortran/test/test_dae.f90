!> Tests of the implicit equation solvers. They replay the Robertson rows of tests/data/dae_reference.tab
!> (read in place) and check one invalid input for each kind of call.
module dae_problems
  use, intrinsic :: iso_c_binding
  implicit none
contains
  !> The Robertson problem as F(t, y, yp) = 0 with one algebraic constraint.
  subroutine robertson(t, y, yp, out, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*), yp(*)
    real(c_double), intent(out) :: out(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    out(1) = yp(1) + 0.04_c_double * y(1) - 1.0e4_c_double * y(2) * y(3) + 0.0_c_double * t
    out(2) = yp(2) - 0.04_c_double * y(1) + 1.0e4_c_double * y(2) * y(3) + 3.0e7_c_double * y(2)**2
    out(3) = y(1) + y(2) + y(3) - 1.0_c_double
    if (n > 3_c_size_t .or. c_associated(ctx)) out(1) = out(1) + 0.0_c_double
  end subroutine robertson
  !> dF/dy + c dF/dyp of the Robertson problem, row by row.
  subroutine robertson_jac(t, y, yp, c, out, n, ctx) bind(c)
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
  end subroutine robertson_jac
  !> The diagonal problem yp + y = 0.
  subroutine diagonal(t, y, yp, out, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*), yp(*)
    real(c_double), intent(out) :: out(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    out(1:2) = yp(1:2) + y(1:2) + 0.0_c_double * (t + real(n))
    if (c_associated(ctx)) out(1) = out(1) + 0.0_c_double
  end subroutine diagonal
  !> The band layout (kl = ku = 0) of the diagonal problem.
  subroutine diagonal_band(t, y, yp, c, out, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*), yp(*)
    real(c_double), value :: c
    real(c_double), intent(out) :: out(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    out(1:2) = 1.0_c_double + c + 0.0_c_double * (t + y(1) + yp(1) + real(n))
    if (c_associated(ctx)) out(1) = out(1) + 0.0_c_double
  end subroutine diagonal_band
end module dae_problems

program test_dae
  use, intrinsic :: iso_c_binding
  use dae_problems
  use gap_observers
  use ricemath_ode
  implicit none
  integer :: failures = 0
  integer :: replayed = 0

  call check_robertson()
  call check_others()
  call check_rejects()
  print '(a,i0,a)', 'dae rows replayed: ', replayed, '.'
  if (failures /= 0) then
    print '(i0,a)', failures, ' check(s) failed.'
    error stop 1
  end if
  print '(a)', 'all dae tests passed'

contains

  subroutine check(ok, text)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: text
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAILED: ', text
    end if
  end subroutine check

  !> Read the Robertson rows of tests/data/dae_reference.tab (t, index, value).
  subroutine reference_rows(t, idx, value, count)
    real(c_double), intent(out) :: t(:), value(:)
    integer, intent(out) :: idx(:), count
    character(len=1024) :: path, line
    character(len=64) :: f(6)
    integer :: unit, ios, i, j, n
    call get_environment_variable('RICEMATH_ODE_FIXTURES', path, status=ios)
    if (ios /= 0) path = '../tests/fixtures/cases.tsv'
    i = index(path, 'fixtures/cases.tsv')
    if (i > 0) path = path(1:i - 1)//'data/dae_reference.tab'
    count = 0
    open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    call check(ios == 0, 'the reference file opens')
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
      if (trim(f(3)) /= 'robertson') cycle
      count = count + 1
      read (f(4), *) t(count)
      read (f(5), *) idx(count)
      read (f(6), *) value(count)
    end do
    close (unit)
  end subroutine reference_rows

  subroutine check_robertson()
    real(c_double) :: t(16), value(16), y(3), yp(3)
    integer :: idx(16), count, k
    type(ode_options) :: opts
    type(ode_stats) :: stats
    type(observation), target :: seen
    call check(ode_default_options(opts) == ODE_OK, 'default options')
    opts%rtol = 1.0e-8_c_double
    opts%atol = 1.0e-12_c_double
    opts%max_steps = 100000
    call reference_rows(t, idx, value, count)
    call check(count == 9, 'nine Robertson rows')
    do k = 1, count
      y = [1.0_c_double, 0.0_c_double, 0.0_c_double]
      yp = [-0.04_c_double, 0.04_c_double, 0.0_c_double]
      call check(ode_dae(robertson, robertson_jac, c_null_ptr, 0.0_c_double, t(k), y, yp, opts, stats) == ODE_OK, &
                 'dae status')
      call check(abs(y(idx(k) + 1) - value(k)) <= 1.0e-5_c_double * abs(value(k)) + 1.0e-9_c_double, 'dae reference')
      y = [1.0_c_double, 0.0_c_double, 0.0_c_double]
      yp = [-0.04_c_double, 0.04_c_double, 0.0_c_double]
      call check(ode_dae_fd(robertson, c_null_ptr, 0.0_c_double, t(k), y, yp, opts, stats) == ODE_OK, 'dae_fd status')
      call check(abs(y(idx(k) + 1) - value(k)) <= 1.0e-5_c_double * abs(value(k)) + 1.0e-9_c_double, &
                 'dae_fd reference')
      seen = observation()
      y = [1.0_c_double, 0.0_c_double, 0.0_c_double]
      yp = [-0.04_c_double, 0.04_c_double, 0.0_c_double]
      call check(ode_dae_observe(robertson, robertson_jac, bdf_observer, c_loc(seen), &
                 0.0_c_double, t(k), y, yp, opts, stats) == ODE_OK, 'dae_observe status')
      call check(abs(y(idx(k) + 1) - value(k)) <= 1.0e-5_c_double * abs(value(k)) + 1.0e-9_c_double, &
                 'dae_observe reference')
      call check(seen%calls == stats%accepted, 'DAE callback count')
      call check(maxval(abs(seen%last_y - y)) < 1.0e-12_c_double, 'DAE table final state')
      replayed = replayed + 3
    end do
  end subroutine check_robertson

  subroutine check_others()
    real(c_double) :: y(3), yp(3), a(3), yd(2), ypd(2)
    type(ode_options) :: opts
    type(ode_stats) :: stats
    call check(ode_default_options(opts) == ODE_OK, 'default options')
    opts%rtol = 1.0e-8_c_double
    opts%atol = 1.0e-12_c_double
    y = [1.0_c_double, 0.0_c_double, 0.0_c_double]
    yp = [-0.04_c_double, 0.04_c_double, 0.0_c_double]
    a = y
    call check(ode_dae(robertson, robertson_jac, c_null_ptr, 0.0_c_double, 0.4_c_double, a, yp, opts, stats) == ODE_OK, &
               'dae 0.4')
    yp = [-0.04_c_double, 0.04_c_double, 0.0_c_double]
    call check(ode_dae_differential(robertson, robertson_jac, [.true., .true., .false.], c_null_ptr, 0.0_c_double, &
                                    0.4_c_double, y, yp, opts, stats) == ODE_OK, 'dae_differential status')
    call check(abs(y(1) - a(1)) <= 1.0e-6_c_double * abs(a(1)) + 1.0e-9_c_double, 'dae_differential agrees with dae')
    yd = [1.0_c_double, 2.0_c_double]
    ypd = [-1.0_c_double, -2.0_c_double]
    call check(ode_dae_band(diagonal, diagonal_band, c_null_ptr, 0, 0, 0.0_c_double, 1.0_c_double, yd, ypd, opts, stats) &
               == ODE_OK, 'dae_band status')
    call check(abs(yd(1) - exp(-1.0_c_double)) <= 1.0e-6_c_double, 'dae_band value')
    y = [1.0_c_double, 0.0_c_double, 0.0_c_double]
    yp = 0.0_c_double
    call check(ode_dae_consistent_start(robertson, robertson_jac, [.true., .true., .false.], c_null_ptr, 0.0_c_double, &
                                        y, yp, opts, stats) == ODE_OK, 'dae_consistent_start status')
    call check(abs(yp(1) + 0.04_c_double) <= 1.0e-6_c_double, 'dae_consistent_start yp')
    yp = 0.0_c_double
    call check(ode_dae_consistent_start_fd(robertson, [.true., .true., .false.], c_null_ptr, 0.0_c_double, &
                                           y, yp, opts, stats) == ODE_OK, 'dae_consistent_start_fd status')
    call check(abs(yp(1) + 0.04_c_double) <= 1.0e-6_c_double, 'dae_consistent_start_fd yp')
  end subroutine check_others

  !> One invalid input for each kind of call.
  subroutine check_rejects()
    real(c_double) :: y(3), yp(3), short(2)
    type(ode_options) :: opts
    type(ode_stats) :: stats
    call check(ode_default_options(opts) == ODE_OK, 'default options')
    y = [1.0_c_double, 0.0_c_double, 0.0_c_double]
    yp = [-0.04_c_double, 0.04_c_double, 0.0_c_double]
    short = 0.0_c_double
    opts%rtol = -1.0_c_double
    call check(ode_dae(robertson, robertson_jac, c_null_ptr, 0.0_c_double, 1.0_c_double, y, yp, opts, stats) &
               /= ODE_OK, 'a negative rtol is rejected by dae')
    call check(ode_dae_fd(robertson, c_null_ptr, 0.0_c_double, 1.0_c_double, y, yp, opts, stats) /= ODE_OK, &
               'a negative rtol is rejected by dae_fd')
    call check(ode_default_options(opts) == ODE_OK, 'default options')
    call check(ode_dae(robertson, robertson_jac, c_null_ptr, 0.0_c_double, 1.0_c_double, y, short, opts, stats) &
               == ODE_INVALID_INPUT, 'a short yp is rejected')
    call check(ode_dae_band(robertson, robertson_jac, c_null_ptr, -1, 0, 0.0_c_double, 1.0_c_double, y, yp, opts, stats) &
               == ODE_INVALID_INPUT, 'a negative band width is rejected')
    call check(ode_dae_differential(robertson, robertson_jac, [.true., .false.], c_null_ptr, 0.0_c_double, &
                                    1.0_c_double, y, yp, opts, stats) == ODE_INVALID_INPUT, 'short flags are rejected')
    call check(ode_dae_consistent_start(robertson, robertson_jac, [.true., .false.], c_null_ptr, 0.0_c_double, y, yp, &
                                        opts, stats) == ODE_INVALID_INPUT, 'short start flags are rejected')
    call check(ode_dae_consistent_start_fd(robertson, [.true., .false.], c_null_ptr, 0.0_c_double, y, yp, opts, stats) &
               == ODE_INVALID_INPUT, 'short fd start flags are rejected')
    ! A start that does not satisfy F = 0 is an error, not a wrong result.
    y = [1.0_c_double, 1.0_c_double, 1.0_c_double]
    call check(ode_dae(robertson, robertson_jac, c_null_ptr, 0.0_c_double, 1.0_c_double, y, yp, opts, stats) &
               /= ODE_OK, 'an inconsistent start is rejected')
  end subroutine check_rejects
end program test_dae
