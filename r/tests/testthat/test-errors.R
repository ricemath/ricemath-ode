library(ricemathode)

decay <- function(t, y) -y

test_that("Given input the library rejects, when called, then R gets an error and goes on", {
  e <- tryCatch(ode_solve(decay, 0, 1, 1, options = ode_options(rtol = -1)),
                ricemath_ode_error = identity)
  expect_s3_class(e, "ricemath_ode_error")
  expect_equal(e$status, 1L)
  expect_equal(e$field, "rtol")
  expect_error(ode_solve(decay, 0, 1, double(0)), class = "ricemath_ode_error")
  expect_error(ode_lu_factor(matrix(0, 2, 2)), class = "ricemath_ode_error")
  expect_error(ode_method_stages(99), class = "ricemath_ode_error")
  expect_error(ode_validate_options(ode_options(max_step = 0)), class = "ricemath_ode_error")
  expect_error(ode_solve(decay, 0, 1, 1, options = ode_options(max_steps = -1)), "max_steps")
  expect_equal(ode_solve(decay, 0, 0, 1)$y, 1)
})

test_that("Given a callback that fails, when called, then its own error reaches the caller", {
  boom <- function(t, y) stop("boom")
  expect_error(ode_solve(boom, 0, 1, 1), "boom")
  expect_error(ode_solve_event(decay, boom, 0, 1, 1), "boom")
  expect_error(ode_solve_with(decay, 0, 1, 1, function(s) stop("seen")), "seen")
  expect_error(ode_rosenbrock23(decay, boom, 0, 1, 1), "boom")
  expect_error(ode_solve(function(t, y) c(1, 2), 0, 1, 1), "wrong type or length")
  expect_equal(ode_solve(decay, 0, 1, 1)$y, exp(-1), tolerance = 1e-2)
})

test_that("Given the functions without fixture rows, when called, then the C results agree", {
  d <- ode_default_options()
  expect_gt(d$max_steps, 0)
  expect_silent(ode_validate_options(d))
  expect_equal(ode_error_kind(1L + 256L * 3L), 1L)
  expect_type(ode_error_kind_name(3L), "character")
  expect_match(ode_version(), "^[0-9]+\\.[0-9]+")
  expect_equal(ode_method_stages("dopri5"), 7)
  a <- matrix(c(4, 1, 2, 3), 2, 2)
  lu <- ode_lu_factor(a)
  expect_equal(ode_lu_solve(lu$a, lu$pivots, c(1, 2)), base::solve(a, c(1, 2)))
  j <- function(t, y) list(matrix(-1, 1, 1), 0)
  expect_equal(ode_rosenbrock23(decay, j, 0, 1, 1)$y, exp(-1), tolerance = 1e-2)
  path <- list()
  ode_solve_with(decay, 0, 1, 1, function(s) {
    path[[length(path) + 1L]] <<- s
    TRUE
  })
  expect_length(path, 1L)
  expect_equal(ode_hermite(path[[1]], path[[1]]$t1), path[[1]]$y1)
})
