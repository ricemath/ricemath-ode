!> Coverage test: each function of the C header has a Fortran binding in
!> fortran/src/ricemath_ode.f90, or the list of exceptions gives the reason.
module coverage_check
  implicit none
  integer, parameter :: n_excused = 22
  !> Exceptions. Reasons:
  !> observe functions call back with the step tables of the method (no Fortran callback type);
  !> work_len and tableau functions give sizes or constants that the module does not need
  !> (the module makes the work memory itself); the other names are methods and helpers
  !> that this module does not wrap and that the page of this language names one by one.
  character(len=32), parameter :: excused(n_excused) = [character(len=32) :: &
    'bdf_observe', 'radau5_observe', 'radau5_tableau', 'dop853_work_len', &
    'richardson_work_len', 'rosenbrock23_work_len', 'rosenbrock23_fd_work_len', &
    'band_len', 'error_kind', 'fd_jacobian', 'hermite', 'initial_step', &
    'rosenbrock23', 'rosenbrock23_fd', 'rosenbrock23_step', 'solve_dense', &
    'solve_event', 'solve_event_dir', 'solve_fixed_richardson', 'solve_integral', &
    'solve_with', 'step']
contains
  !> Read a whole file into a string.
  function slurp(path) result(text)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: text
    integer :: unit, size_bytes, ios
    open(newunit=unit, file=path, access='stream', form='unformatted', status='old', iostat=ios)
    if (ios /= 0) then
      text = ''
      return
    end if
    inquire(unit=unit, size=size_bytes)
    allocate(character(len=size_bytes) :: text)
    read(unit) text
    close(unit)
  end function slurp

  !> Give the first function of the header that the source does not bind, or ''.
  function first_missing(header, source) result(name)
    character(len=*), intent(in) :: header, source
    character(len=64) :: name
    integer :: pos, start, stop_at, k
    integer :: j
    logical :: skip
    name = ''
    pos = 1
    do
      k = index(header(pos:), 'rm_ode_')
      if (k == 0) return
      start = pos + k - 1 + 7
      stop_at = start
      do while (stop_at <= len(header))
        if (.not. (header(stop_at:stop_at) >= 'a' .and. header(stop_at:stop_at) <= 'z' .or. &
                   header(stop_at:stop_at) >= '0' .and. header(stop_at:stop_at) <= '9' .or. &
                   header(stop_at:stop_at) == '_')) exit
        stop_at = stop_at + 1
      end do
      pos = stop_at
      if (stop_at > len(header)) return
      if (header(stop_at:stop_at) /= '(' .or. stop_at == start) cycle
      if (stop_at - start >= 4) then
        if (header(stop_at - 4:stop_at - 1) == '_f32') cycle
      end if
      skip = .false.
      do j = 1, n_excused
        if (trim(excused(j)) == header(start:stop_at - 1)) skip = .true.
      end do
      if (skip) cycle
      if (index(source, 'name="rm_ode_' // header(start:stop_at - 1) // '"') == 0) then
        name = header(start:stop_at - 1)
        return
      end if
    end do
  end function first_missing
end module coverage_check

program test_coverage
  use coverage_check
  implicit none
  character(len=:), allocatable :: header, source, copy
  character(len=64) :: missing
  integer :: k, failures
  failures = 0
  header = slurp('../capi/include/ricemath_ode.h')
  if (len(header) == 0) header = slurp('capi/include/ricemath_ode.h')
  source = slurp('src/ricemath_ode.f90')
  if (len(source) == 0) source = slurp('fortran/src/ricemath_ode.f90')
  if (len(header) == 0 .or. len(source) == 0) then
    print '(a)', 'FAIL: header or source not found'
    error stop 1
  end if
  ! Given the C header, when the Fortran source is read, then each function is bound or excused.
  missing = first_missing(header, source)
  if (len_trim(missing) > 0) then
    print '(a)', 'FAIL: missing Fortran function: ' // trim(missing)
    failures = failures + 1
  end if
  ! Given a copy of the source without one new function, when the check runs, then it names it.
  copy = source
  k = index(copy, 'name="rm_ode_bdf_interp"')
  if (k == 0) then
    print '(a)', 'FAIL: bdf_interp binding not found'
    failures = failures + 1
  else
    copy(k:k + 23) = 'name="rm_ode_removed__"'
    if (trim(first_missing(header, copy)) /= 'bdf_interp') then
      print '(a)', 'FAIL: the check did not name bdf_interp'
      failures = failures + 1
    end if
  end if
  if (failures > 0) error stop 1
  print '(a)', 'coverage ok'
end program test_coverage
