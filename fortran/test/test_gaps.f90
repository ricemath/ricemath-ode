!> Replay the new Fortran calls from the existing reference data, plus invalid inputs and observer stops.
program test_gaps
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_ode
  use gap_problems, only: decay => gap_decay, half => gap_half, decay_jac => gap_decay_jac, &
                         oscillator => gap_oscillator, robertson => gap_robertson, robertson_jac => gap_robertson_jac, &
                         plain_rhs
  use gap_observers
  implicit none
  integer :: failures = 0, rows = 0

  call replay_helpers()
  call replay_tableau()
  call replay_core()
  call replay_solvers()
  call replay_integral()
  call replay_event()
  call check_edges()
  if (failures /= 0) error stop 1
  print '(a,i0)', 'Fortran gap rows replayed: ', rows
  print '(a)', 'all gap tests passed'
contains
  subroutine check(ok, message)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: message
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', message
    end if
  end subroutine check

  !> Read reference files in place, with the same environment override as the other Fortran tests.
  subroutine open_reference(name, unit)
    character(len=*), intent(in) :: name
    integer, intent(out) :: unit
    character(len=2048) :: path
    integer :: ios, pos
    call get_environment_variable('RICEMATH_ODE_FIXTURES', path, status=ios)
    if (ios /= 0) path = '../tests/fixtures/cases.tsv'
    pos = index(path, 'fixtures/cases.tsv')
    if (pos > 0) path = path(:pos-1)//name
    open(newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) then
      path = 'tests/'//name
      open(newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    end if
    if (ios /= 0) error stop 'reference file could not be opened'
  end subroutine open_reference

  !> Split tabs without truncating the long vector fields of solve_integral.tsv.
  subroutine split(line, f)
    character(len=*), intent(in) :: line
    character(len=*), intent(out) :: f(:)
    integer :: i, pos, k
    f = ''
    pos = 1
    do i = 1, size(f)
      k = index(line(pos:), char(9))
      if (k == 0) then
        f(i) = trim(line(pos:))
        return
      end if
      f(i) = line(pos:pos+k-2)
      pos = pos + k
    end do
  end subroutine split

  function number(text) result(value)
    character(len=*), intent(in) :: text
    real(c_double) :: value
    read(text, *) value
  end function number

  !> Read the semicolon-separated runs, with comma-separated state components.
  subroutine vector(text, values)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: values(:)
    character(len=len(text)) :: copy
    integer :: i
    copy = text
    do i = 1, len_trim(copy)
      if (copy(i:i) == ';' .or. copy(i:i) == ',') copy(i:i) = ' '
    end do
    read(copy, *) values
  end subroutine vector

  integer function method(name) result(code)
    character(len=*), intent(in) :: name
    code = ODE_METHOD_BS23
    if (trim(name) == 'dopri5') code = ODE_METHOD_DOPRI5
  end function method

  subroutine replay_helpers()
    character(len=4096) :: line
    character(len=2048) :: f(2)
    integer :: unit, ios, length, count, order
    real(c_double) :: h, expected, y(2), f0(2)
    type(ode_options) :: opts
    call check(ode_default_options(opts) == ODE_OK, 'helper options')
    count = 0
    call open_reference('data/plain_api.tsv', unit)
    do
      read(unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      call split(line, f)
      select case (trim(f(1)))
      case ('band_len(11, 2, 3)')
        call check(ode_band_len(11, 2, 3, length) == ODE_OK, 'band_len status')
      case ('dop853::dop853_work_len(13)')
        call check(ode_dop853_work_len(13, length) == ODE_OK, 'dop853_work_len status')
      case ('start_step(2)', 'start_step(5)')
        read(f(1)(12:12), *) order
        y = [1.3_c_double, -0.45_c_double]
        call plain_rhs(0.1_c_double, y, f0, 2_c_size_t, c_null_ptr)
        call check(ode_initial_step(plain_rhs, c_null_ptr, 0.1_c_double, 2.7_c_double, y, f0, order, opts, h) &
                   == ODE_OK, 'plain initial_step status')
        expected = number(f(2)(4:len_trim(f(2))-1))
        call check(abs(h - expected) <= 8 * epsilon(h) * abs(expected), 'plain initial_step reference')
        count = count + 1
        cycle
      case default
        cycle
      end select
      call check(length == int(number(f(2))), 'length reference: '//trim(f(1)))
      count = count + 1
    end do
    close(unit)
    call check(count == 4, 'length and initial-step references replayed')
    rows = rows + count
  end subroutine replay_helpers

  subroutine replay_tableau()
    character(len=2048) :: line, f(6)
    real(c_double) :: c(3), a(9), got
    integer :: unit, ios, i, j, count
    call check(ode_radau5_tableau(c, a) == ODE_OK, 'radau5_tableau status')
    call open_reference('data/radau5.tsv', unit)
    count = 0
    do
      read(unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, f)
      i = int(number(f(4)))
      j = int(number(f(5)))
      select case (trim(f(3)))
      case ('node'); got = c(i+1)
      case ('matrix'); got = a(3*i+j+1)
      case default; cycle
      end select
      call check(abs(got - number(f(6))) <= 8 * epsilon(got), 'Radau coefficient reference')
      count = count + 1
    end do
    close(unit)
    call check(count == 12, 'all Radau coefficients replayed')
    rows = rows + count
  end subroutine replay_tableau

  subroutine replay_core()
    character(len=4096) :: line
    character(len=128) :: f(18)
    type(ode_options) :: opts
    real(c_double) :: h, t0, t1, y(1), unit_scale
    type(ode_stats) :: stats
    integer :: unit, ios, st, count
    call open_reference('fixtures/cases.tsv', unit)
    count = 0
    do
      read(unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, f)
      if (trim(f(1)) /= 'initial_step' .and. trim(f(1)) /= 'rosenbrock23') cycle
      if (trim(f(3)) /= 'decay' .or. trim(f(11)) /= '-') cycle
      call check(ode_default_options(opts) == ODE_OK, 'initial options')
      opts%rtol = number(f(7))
      opts%atol = number(f(8))
      t0 = number(f(5)); t1 = number(f(6))
      if (trim(f(1)) == 'initial_step') then
        st = ode_initial_step(decay, c_null_ptr, t0, t1, [1.0_c_double], [-1.0_c_double], &
                              int(number(f(4))), opts, h)
      else
        y = 1.0_c_double
        st = ode_rosenbrock23(decay, time_jac, c_null_ptr, t0, t1, y, opts, stats)
        h = y(1)
      end if
      unit_scale = merge(epsilon(h), 1.0_c_double, trim(f(14)) == 'eps')
      call check(st == ODE_OK, trim(f(1))//' status')
      call check(abs(h - number(f(12))) <= number(f(16)) * unit_scale * number(f(15)), trim(f(1))//' reference')
      count = count + 1
    end do
    close(unit)
    call check(count == 15, 'initial_step and Rosenbrock decay references replayed')
    rows = rows + count
  end subroutine replay_core

  subroutine replay_solvers()
    character(len=4096) :: line, f(6)
    type(ode_options) :: opts
    type(ode_stats) :: stats
    type(observation), target :: seen
    real(c_double) :: y(1), t, expected
    integer :: unit, ios, count
    call check(ode_default_options(opts) == ODE_OK, 'solver options')
    opts%rtol = 1.0e-9_c_double; opts%atol = 1.0e-12_c_double
    call open_reference('data/dop853.tsv', unit)
    count = 0
    do
      read(unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, f)
      if (trim(f(3)) /= 'decay') cycle
      t = number(f(4)); expected = number(f(6))
      y = 1.0_c_double; seen = observation()
      call check(ode_solve_with(ODE_METHOD_DOPRI5, decay, accepted_observer, c_loc(seen), &
                 0.0_c_double, t, y, opts, stats) == ODE_OK, 'solve_with status')
      call check(abs(y(1) - expected) < 1.0e-8_c_double, 'solve_with reference')
      call check(seen%calls == stats%accepted .and. seen%calls > 0, 'solve_with callback count')
      call check(abs(seen%last_t - t) < epsilon(t), 'solve_with final time')
      count = count + 1
    end do
    close(unit)
    call check(count == 6, 'solve_with replays all six decay states')
    rows = rows + count
  end subroutine replay_solvers

  subroutine replay_integral()
    character(len=8192) :: line
    character(len=2048) :: f(11)
    type(ode_options) :: opts
    type(ode_stats) :: stats
    real(c_double) :: times(6), rtols(6), atols(6), oracle(12), bound(12), y(2), sums(2)
    integer :: unit, ios, run, n, count, st, first
    call open_reference('data/solve_integral.tsv', unit)
    count = 0
    do
      read(unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, f)
      if (trim(f(3)) /= 'decay' .and. trim(f(3)) /= 'oscillator') cycle
      if (f(4)(1:1) /= '-') cycle
      n = 1
      if (trim(f(3)) == 'oscillator') n = 2
      call vector(f(5), times); call vector(f(6), rtols); call vector(f(7), atols)
      call vector(f(8), oracle(1:6*n)); call vector(f(9), bound(1:6*n))
      do run = 1, 6
        call check(ode_default_options(opts) == ODE_OK, 'integral options')
        opts%rtol = rtols(run); opts%atol = atols(run)
        y = [1.0_c_double, 0.0_c_double]
        if (n == 1) then
          st = ode_solve_integral(method(f(2)), decay, c_null_ptr, 0.0_c_double, times(run), y(1:1), &
                                  sums(1:1), opts, stats)
        else
          st = ode_solve_integral(method(f(2)), oscillator, c_null_ptr, 0.0_c_double, times(run), y, sums, opts, stats)
        end if
        call check(st == ODE_OK, 'solve_integral status')
        first = (run-1)*n + 1
        call check(all(abs(sums(1:n) - oracle(first:first+n-1)) <= bound(first:first+n-1) * &
                   (opts%atol + opts%rtol * abs(oracle(first:first+n-1)))), &
                   'solve_integral reference: '//trim(f(2))//' '//trim(f(3)))
        count = count + 1
      end do
    end do
    close(unit)
    call check(count == 24, 'all decay and oscillator integral runs replayed')
    rows = rows + count
  end subroutine replay_integral

  subroutine replay_event()
    character(len=4096) :: line, f(15)
    type(ode_options) :: opts
    type(ode_event) :: event
    real(c_double) :: y(1), got, expected
    integer :: unit, ios, st, count
    call open_reference('data/event_dir.tsv', unit)
    count = 0
    do
      read(unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, f)
      if (trim(f(3)) /= 'decay') cycle
      call check(ode_default_options(opts) == ODE_OK, 'event options')
      opts%rtol = number(f(9)); opts%atol = number(f(10))
      y = 1.0_c_double
      st = ode_solve_event_dir(method(f(2)), decay, half, c_null_ptr, number(f(7)), number(f(8)), &
                               y, opts, int(number(f(4))), event)
      if (trim(f(6)) /= '-') then
        call check(iand(st, 255) == ODE_INVALID_INPUT, 'directed event invalid direction')
      else
        call check(st == ODE_OK, 'directed event status')
        select case (trim(f(5)))
        case ('found'); got = real(event%found, c_double)
        case ('t'); got = event%t
        case ('y'); got = y(1)
        case default; error stop 'unknown event reference'
        end select
        expected = number(f(12))
        call check(abs(got - expected) <= number(f(13)) * (opts%atol + opts%rtol * abs(expected)) * &
                   number(f(14)), 'directed event reference: '//trim(f(2))//' '//trim(f(4))//' '//trim(f(5)))
      end if
      count = count + 1
    end do
    close(unit)
    call check(count == 76, 'all directed event decay references replayed')
    rows = rows + count
  end subroutine replay_event

  subroutine check_edges()
    type(ode_options) :: opts
    type(ode_stats) :: stats
    type(observation), target :: seen
    real(c_double) :: y(1), y3(3), yp(3), h, sums(1), c(3), a(9), nan
    integer :: length, st
    nan = ieee_value(1.0_c_double, ieee_quiet_nan)
    call check(ode_default_options(opts) == ODE_OK, 'edge options')
    call check(ode_band_len(-1, 0, 0, length) == ODE_INVALID_INPUT, 'negative band dimension')
    call check(ode_band_len(2, -1, 0, length) == ODE_INVALID_INPUT, 'negative lower bandwidth')
    call check(ode_band_len(2, 0, -1, length) == ODE_INVALID_INPUT, 'negative upper bandwidth')
    call check(ode_band_len(huge(1), 1, 1, length) == ODE_INVALID_INPUT, 'band length overflow')
    call check(ode_band_len(huge(1), huge(1)-1, huge(1)-1, length) == ODE_INVALID_INPUT, &
               'band length exceeds signed C size range')
    call check(ode_dop853_work_len(-1, length) == ODE_INVALID_INPUT, 'negative DOP853 dimension')
    call check(ode_dop853_work_len(huge(1), length) == ODE_INVALID_INPUT, 'DOP853 length overflow')
    call check(ode_radau5_tableau(c(:2), a) == ODE_INVALID_INPUT, 'short Radau nodes')
    call check(ode_radau5_tableau(c, a(:8)) == ODE_INVALID_INPUT, 'short Radau matrix')
    y = 1.0_c_double
    call check(ode_initial_step(decay, c_null_ptr, 0.0_c_double, 1.0_c_double, y, y(:0), 2, opts, h) &
               == ODE_INVALID_INPUT, 'short initial slope')
    call check(ode_initial_step(decay, c_null_ptr, 0.0_c_double, 1.0_c_double, y, -y, -1, opts, h) &
               == ODE_INVALID_INPUT, 'negative initial order')
    st = ode_initial_step(decay, c_null_ptr, 0.0_c_double, 0.0_c_double, y, -y, 2, opts, h)
    call check(iand(st, 255) == ODE_INVALID_INPUT, 'zero initial span')
    seen = observation(); seen%stop_after = 1
    call check(ode_solve_with(ODE_METHOD_BS23, decay, accepted_observer, c_loc(seen), &
               0.0_c_double, 1.0_c_double, y, opts, stats) == ODE_OK, 'observer stop status')
    call check(seen%calls == 1 .and. stats%accepted == 1, 'observer stops on first accepted step')
    call check(abs(y(1) - seen%last_y(1)) < epsilon(h) .and. seen%last_t < 1.0_c_double, 'stopped state')
    seen = observation(); y = 1.0_c_double
    call check(ode_solve_with(ODE_METHOD_BS23, decay, accepted_observer, c_loc(seen), &
               0.0_c_double, 0.0_c_double, y, opts, stats) == ODE_OK, 'zero span status')
    call check(seen%calls == 0, 'zero span has no observer call')
    call check(ode_solve_integral(ODE_METHOD_BS23, decay, c_null_ptr, 0.0_c_double, 0.0_c_double, &
               y, sums, opts, stats) == ODE_OK, 'zero integral span')
    call check(abs(sums(1)) < epsilon(h), 'zero integral result')
    st = ode_solve_integral(ODE_METHOD_BS23, decay, c_null_ptr, 0.0_c_double, 1.0_c_double, &
                            y, sums(:0), opts, stats)
    call check(iand(st, 255) == ODE_INVALID_INPUT, 'short integral result')
    ! Given reversed time, both stiff observer ABIs still report adjacent steps and the final state.
    seen = observation(); y = 1.0_c_double
    call check(ode_radau5_observe(decay, decay_jac, radau_observer, c_loc(seen), &
               0.0_c_double, -1.0_c_double, y, opts, stats) == ODE_OK, 'backward Radau observer')
    call check(abs(y(1) - exp(1.0_c_double)) < 1.0e-3_c_double, 'backward Radau value')
    seen = observation(); y = 1.0_c_double
    call check(ode_bdf_observe(decay, decay_jac, bdf_observer, c_loc(seen), &
               0.0_c_double, -1.0_c_double, y, opts, stats) == ODE_OK, 'backward BDF observer')
    call check(abs(y(1) - exp(1.0_c_double)) < 0.02_c_double, 'backward BDF value')
    ! Given bad options or times, wrappers return a status before calling the observer.
    seen = observation(); y = 1.0_c_double
    opts%rtol = -1.0_c_double
    st = ode_solve_with(ODE_METHOD_BS23, decay, accepted_observer, c_loc(seen), &
                        0.0_c_double, 1.0_c_double, y, opts, stats)
    call check(iand(st, 255) == ODE_INVALID_INPUT .and. seen%calls == 0, 'solve_with invalid options')
    st = ode_rosenbrock23(decay, time_jac, c_null_ptr, 0.0_c_double, 1.0_c_double, y, opts, stats)
    call check(iand(st, 255) == ODE_INVALID_INPUT, 'rosenbrock23 invalid options')
    st = ode_bdf_observe(decay, decay_jac, bdf_observer, c_loc(seen), 0.0_c_double, 1.0_c_double, y, opts, stats)
    call check(iand(st, 255) == ODE_INVALID_INPUT .and. seen%calls == 0, 'BDF observer invalid options')
    st = ode_radau5_observe(decay, decay_jac, radau_observer, c_loc(seen), &
                           0.0_c_double, 1.0_c_double, y, opts, stats)
    call check(iand(st, 255) == ODE_INVALID_INPUT .and. seen%calls == 0, 'Radau observer invalid options')
    y3 = [1.0_c_double, 0.0_c_double, 0.0_c_double]; yp = [-0.04_c_double, 0.04_c_double, 0.0_c_double]
    st = ode_dae_observe(robertson, robertson_jac, bdf_observer, c_loc(seen), &
                         0.0_c_double, 1.0_c_double, y3, yp(:2), opts, stats)
    call check(st == ODE_INVALID_INPUT, 'DAE observer short derivative')
    st = ode_dae_observe(robertson, robertson_jac, bdf_observer, c_loc(seen), &
                         0.0_c_double, nan, y3, yp, opts, stats)
    call check(iand(st, 255) == ODE_INVALID_INPUT .and. seen%calls == 0, 'DAE observer invalid time')
  end subroutine check_edges
end program test_gaps
