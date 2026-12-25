!> Tests of the linear algebra functions of the Fortran binding: matrix_norm1, lu_rcond1,
!> lu_solve_transpose, band_lu_factor, band_lu_solve and band_lu_det. They replay the
!> reference files tests/data/lu_rcond.tsv, tests/data/lu_extras.tsv and tests/data/band_lu.tsv
!> (read in place) at the bound of the row: |result - o| <= k eps scale.
program test_linalg
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_ode
  implicit none

  integer, parameter :: LINE_LEN = 16384
  integer :: failures = 0
  integer :: rows_rcond = 0, rows_transpose = 0, rows_band = 0, rows_det = 0, rows_error = 0

  call replay_rcond()
  call replay_extras()
  call replay_band()
  call check_rejects()

  print '(a,4(i0,1x),i0,a)', 'rows replayed (rcond, transpose, band solve, band det): ', &
    rows_rcond, rows_transpose, rows_band, rows_det, rows_error, ' error rows.'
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

  !> The error kind of a status: the low byte. The next byte names the argument at fault.
  function kind_of(status) result(kind)
    integer, intent(in) :: status
    integer :: kind
    kind = iand(status, 255)
  end function kind_of

  !> Find the tab separated field number k of a line: its first and last character.
  subroutine field_bounds(line, k, first, last)
    character(len=*), intent(in) :: line
    integer, intent(in) :: k
    integer, intent(out) :: first, last
    integer :: i, count, total
    total = len_trim(line)
    count = 1
    first = 1
    last = 0
    do i = 1, total + 1
      if (i > total .or. line(i:i) == char(9)) then
        if (count == k) then
          last = i - 1
          return
        end if
        count = count + 1
        first = i + 1
      end if
    end do
    first = 1
    last = 0
  end subroutine field_bounds

  function field(line, k) result(text)
    character(len=*), intent(in) :: line
    integer, intent(in) :: k
    character(len=:), allocatable :: text
    integer :: first, last
    call field_bounds(line, k, first, last)
    text = line(first:last)
  end function field

  function number(text) result(x)
    character(len=*), intent(in) :: text
    real(c_double) :: x
    integer :: ios
    read (text, *, iostat=ios) x
    if (ios /= 0) x = -huge(1.0_c_double)
  end function number

  function whole(text) result(m)
    character(len=*), intent(in) :: text
    integer :: m, ios
    read (text, *, iostat=ios) m
    if (ios /= 0) m = -1
  end function whole

  !> The numbers of a comma separated list.
  function numbers(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double), allocatable :: v(:)
    integer :: i, count, start, k
    count = 1
    do i = 1, len(text)
      if (text(i:i) == ',') count = count + 1
    end do
    allocate (v(count))
    k = 0
    start = 1
    do i = 1, len(text) + 1
      if (i > len(text) .or. text(min(i, len(text)):min(i, len(text))) == ',') then
        if (i <= len(text) .or. .true.) then
          k = k + 1
          if (k <= count) v(k) = number(text(start:i - 1))
        end if
        start = i + 1
      end if
    end do
  end function numbers

  function open_data(name, unit) result(ok)
    character(len=*), intent(in) :: name
    integer, intent(out) :: unit
    logical :: ok
    character(len=512) :: path
    integer :: ios
    ok = .false.
    path = '../tests/data/'//name
    open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) then
      path = 'tests/data/'//name
      open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    end if
    ok = ios == 0
    call check(ok, 'the data file opens: '//name)
  end function open_data

  !> The LAPACK band storage of a dense row by row matrix. The unused entries hold NaN.
  function to_band(a, n, kl, ku) result(ab)
    real(c_double), intent(in) :: a(:)
    integer, intent(in) :: n, kl, ku
    real(c_double), allocatable :: ab(:)
    integer :: r, c, width
    width = 2 * kl + ku + 1
    allocate (ab(n * width))
    ab = ieee_value(1.0_c_double, ieee_quiet_nan)
    do r = 0, n - 1
      do c = max(0, r - kl), min(n - 1, r + ku)
        ab((kl + ku + r - c) + c * width + 1) = a(r * n + c + 1)
      end do
    end do
  end function to_band

  subroutine replay_rcond()
    character(len=LINE_LEN) :: line
    integer :: unit, ios, n
    real(c_double), allocatable :: a(:), a0(:)
    integer(c_size_t), allocatable :: piv(:)
    real(c_double) :: anorm, measured, o, k, scale, got
    if (.not. open_data('lu_rcond.tsv', unit)) return
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      if (field(line, 8) == '-') cycle
      n = whole(field(line, 4))
      a0 = numbers(field(line, 5))
      anorm = number(field(line, 6))
      o = number(field(line, 7))
      k = number(field(line, 9))
      scale = number(field(line, 10))
      call check(ode_matrix_norm1(a0, n, measured) == ODE_OK, 'matrix_norm1 status')
      call check(abs(measured - anorm) <= 8.0_c_double * epsilon(1.0_c_double) * anorm, &
                 'matrix_norm1 agrees with the row: '//field(line, 3))
      a = a0
      allocate (piv(n))
      piv = 0_c_size_t
      call check(ode_lu_factor(a, n, piv) == ODE_OK, 'lu_factor for rcond')
      call check(ode_lu_rcond1(a, n, piv, measured, got) == ODE_OK, 'lu_rcond1 status')
      call check(abs(got - o) <= k * epsilon(1.0_c_double) * scale, 'lu_rcond1 agrees with the row: '//field(line, 3))
      deallocate (piv)
      rows_rcond = rows_rcond + 1
    end do
    close (unit)
    call check(rows_rcond == 30, 'all 30 rcond rows replayed')
  end subroutine replay_rcond

  subroutine replay_extras()
    character(len=LINE_LEN) :: line
    integer :: unit, ios, n, kl, ku, i
    real(c_double), allocatable :: a(:), b(:), ab(:)
    integer(c_size_t), allocatable :: piv(:)
    real(c_double) :: o, k, scale, det
    character(len=:), allocatable :: kind
    if (.not. open_data('lu_extras.tsv', unit)) return
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      kind = field(line, 1)
      n = whole(field(line, 4))
      kl = whole(field(line, 5))
      ku = whole(field(line, 6))
      a = numbers(field(line, 7))
      b = numbers(field(line, 8))
      i = whole(field(line, 9))
      allocate (piv(n))
      piv = 0_c_size_t
      if (field(line, 10) == 'SingularMatrix') then
        if (kind == 'lu_solve_transpose') then
          call check(ode_lu_solve_transpose(a, n, piv, b) == ODE_SINGULAR_MATRIX, 'singular transpose solve is an error')
          rows_error = rows_error + 1
        end if
        deallocate (piv)
        cycle
      end if
      o = number(field(line, 10))
      k = number(field(line, 11))
      scale = number(field(line, 12))
      if (kind == 'lu_solve_transpose') then
        call check(ode_lu_factor(a, n, piv) == ODE_OK, 'lu_factor for transpose')
        call check(ode_lu_solve_transpose(a, n, piv, b) == ODE_OK, 'lu_solve_transpose status')
        call check(abs(b(i + 1) - o) <= k * epsilon(1.0_c_double) * scale, &
                   'lu_solve_transpose agrees with the row: '//field(line, 3))
        rows_transpose = rows_transpose + 1
      else if (kind == 'band_lu_det') then
        ab = to_band(a, n, kl, ku)
        call check(ode_band_lu_factor(ab, n, kl, ku, piv) == ODE_OK, 'band_lu_factor for det')
        call check(ode_band_lu_det(ab, n, kl, ku, piv, det) == ODE_OK, 'band_lu_det status')
        call check(abs(det - o) <= k * epsilon(1.0_c_double) * scale, 'band_lu_det agrees with the row: '//field(line, 3))
        rows_det = rows_det + 1
      end if
      deallocate (piv)
    end do
    close (unit)
    call check(rows_transpose == 68 - 2 .and. rows_det == 2 .and. rows_error == 2, 'all extras rows replayed')
  end subroutine replay_extras

  subroutine replay_band()
    character(len=LINE_LEN) :: line
    integer :: unit, ios, n, kl, ku, i, errors
    real(c_double), allocatable :: a(:), b(:), ab(:)
    integer(c_size_t), allocatable :: piv(:)
    real(c_double) :: o, k, scale
    errors = 0
    if (.not. open_data('band_lu.tsv', unit)) return
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      n = whole(field(line, 4))
      kl = whole(field(line, 5))
      ku = whole(field(line, 6))
      a = numbers(field(line, 7))
      b = numbers(field(line, 8))
      i = whole(field(line, 9))
      allocate (piv(n))
      piv = 0_c_size_t
      ab = to_band(a, n, kl, ku)
      if (field(line, 10) == 'SingularMatrix') then
        call check(ode_band_lu_factor(ab, n, kl, ku, piv) == ODE_SINGULAR_MATRIX, 'singular band matrix is an error')
        errors = errors + 1
        deallocate (piv)
        cycle
      end if
      o = number(field(line, 10))
      k = number(field(line, 11))
      scale = number(field(line, 12))
      call check(ode_band_lu_factor(ab, n, kl, ku, piv) == ODE_OK, 'band_lu_factor status')
      call check(ode_band_lu_solve(ab, n, kl, ku, piv, b) == ODE_OK, 'band_lu_solve status')
      call check(abs(b(i + 1) - o) <= k * epsilon(1.0_c_double) * scale, 'band_lu_solve agrees with the row: '//field(line, 3))
      rows_band = rows_band + 1
      deallocate (piv)
    end do
    close (unit)
    call check(rows_band == 412 .and. errors == 2, 'all band rows replayed')
  end subroutine replay_band

  subroutine check_rejects()
    real(c_double) :: a(1), norm, rc, b(1), ab(1)
    integer(c_size_t) :: piv(1)
    a = 2.0_c_double
    piv = 0_c_size_t
    b = 1.0_c_double
    ab = 2.0_c_double
    call check(kind_of(ode_matrix_norm1(a, 0, norm)) == ODE_INVALID_INPUT,'matrix_norm1 rejects n = 0')
    call check(ode_matrix_norm1(a, 1, norm) == ODE_OK .and. abs(norm - 2.0_c_double) < 1e-15_c_double, 'matrix_norm1 of [2] is 2')
    call check(kind_of(ode_lu_rcond1(a, 1, piv, ieee_value(1.0_c_double, ieee_quiet_nan), rc)) == ODE_INVALID_INPUT, &
               'lu_rcond1 rejects a NaN anorm')
    call check(kind_of(ode_lu_rcond1(a, 1, piv, -1.0_c_double, rc)) == ODE_INVALID_INPUT, 'lu_rcond1 rejects a negative anorm')
    call check(ode_lu_rcond1(a, 1, piv, 2.0_c_double, rc) == ODE_OK .and. abs(rc - 1.0_c_double) < 1e-15_c_double, &
               'lu_rcond1 of [2] is 1')
    call check(kind_of(ode_lu_solve_transpose(a, 0, piv, b)) == ODE_INVALID_INPUT, 'lu_solve_transpose rejects n = 0')
    call check(kind_of(ode_band_lu_factor(ab, 0, 0, 0, piv)) == ODE_INVALID_INPUT, 'band_lu_factor rejects n = 0')
    call check(kind_of(ode_band_lu_solve(ab, 0, 0, 0, piv, b)) == ODE_INVALID_INPUT, 'band_lu_solve rejects n = 0')
    call check(kind_of(ode_band_lu_det(ab, 0, 0, 0, piv, norm)) == ODE_INVALID_INPUT, 'band_lu_det rejects n = 0')
  end subroutine check_rejects

end program test_linalg
