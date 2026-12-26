# Replays the Robertson rows of tests/data/dae_reference.tab (read in place) through the implicit
# solvers and gives invalid input and a failing callback.
library(ricemathode)

data_rows <- function(file, problem) {
  path <- file.path(Sys.getenv("RICEMATH_ODE_DATA", "../../../tests/data"), file)
  if (!file.exists(path)) path <- file.path("..", "..", "..", "tests", "data", file)
  lines <- grep("^(#|function)", readLines(path), value = TRUE, invert = TRUE)
  parts <- strsplit(lines, "\t")
  parts <- Filter(function(p) length(p) >= 6 && p[3] == problem, parts)
  expect_gt(length(parts), 0)
  lapply(parts, function(p) c(as.double(p[4]), as.double(p[5]), as.double(p[6])))
}
close <- function(got, want, rel, abs) expect_lte(abs(got - want), rel * abs(want) + abs)
o <- ode_options(rtol = 1e-8, atol = 1e-12, max_steps = 100000)

res <- function(t, y, yp) {
  c(yp[1] + 0.04 * y[1] - 1e4 * y[2] * y[3],
    yp[2] - 0.04 * y[1] + 1e4 * y[2] * y[3] + 3e7 * y[2]^2,
    y[1] + y[2] + y[3] - 1)
}
jac <- function(t, y, yp, cc) {
  c(0.04 + cc, -1e4 * y[3], -1e4 * y[2], -0.04, 1e4 * y[3] + 6e7 * y[2] + cc, 1e4 * y[2], 1, 1, 1)
}
yp0 <- c(-0.04, 0.04, 0)

test_that("Given n, when the work lengths are asked, then they are positive", {
  expect_gt(ode_dae_work_len(3), 0)
  expect_gt(ode_dae_fd_work_len(3), ode_dae_work_len(3))
  expect_gt(ode_dae_band_work_len(3, 1, 1), 0)
  expect_gt(ode_dae_consistent_start_work_len(3), 0)
  expect_gt(ode_dae_consistent_start_fd_work_len(3), ode_dae_consistent_start_work_len(3))
})

test_that("Given the Robertson rows, when dae and dae_fd run, then they agree to 1e-5", {
  for (p in data_rows("dae_reference.tab", "robertson")) {
    a <- ode_dae(res, jac, 0, p[1], c(1, 0, 0), yp0, o)
    b <- ode_dae_fd(res, 0, p[1], c(1, 0, 0), yp0, o)
    close(a$y[p[2] + 1], p[3], 1e-5, 1e-9)
    close(b$y[p[2] + 1], p[3], 1e-5, 1e-9)
    expect_equal(length(a$yp), 3)
  }
})

test_that("Given the Robertson start, when dae_differential runs, then it agrees with dae", {
  a <- ode_dae(res, jac, 0, 0.4, c(1, 0, 0), yp0, o)
  b <- ode_dae_differential(res, jac, c(TRUE, TRUE, FALSE), 0, 0.4, c(1, 0, 0), yp0, o)
  close(b$y[1], a$y[1], 1e-6, 1e-9)
})

test_that("Given a diagonal system, when dae_band runs, then y1 is exp(-1)", {
  r <- ode_dae_band(function(t, y, yp) yp + y, function(t, y, yp, cc) c(1 + cc, 1 + cc),
                    0, 0, 0, 1, c(1, 2), c(-1, -2),
                    ode_options(rtol = 1e-8, atol = 1e-10))
  close(r$y[1], exp(-1), 0, 1e-6)
})

test_that("Given a start, when dae_consistent_start runs, then yp1 is -0.04", {
  a <- ode_dae_consistent_start(res, jac, 0, c(1, 0, 0), c(0, 0, 0), c(TRUE, TRUE, FALSE), o)
  b <- ode_dae_consistent_start_fd(res, 0, c(1, 0, 0), c(0, 0, 0), c(TRUE, TRUE, FALSE), o)
  close(a$yp[1], -0.04, 1e-6, 1e-9)
  close(b$yp[1], -0.04, 1e-6, 1e-9)
})

test_that("Given single precision, when dae runs, then the result is near exp(-1)", {
  r <- ode_dae(function(t, y, yp) yp + y, function(t, y, yp, cc) 1 + cc, 0, 1, 1, -1,
               ode_options(rtol = 1e-5, atol = 1e-8, single = TRUE), single = TRUE)
  close(r$y[1], exp(-1), 0, 1e-3)
})

test_that("Given a negative rtol, when dae runs, then the error is raised", {
  bad <- o
  bad$rtol <- -1
  expect_error(ode_dae(res, jac, 0, 1, c(1, 0, 0), yp0, bad))
})

test_that("Given a residual that fails, when dae runs, then the R error is raised after the call", {
  expect_error(ode_dae(function(t, y, yp) stop("res boom"), jac, 0, 1, c(1, 0, 0), yp0, o),
               "res boom")
  expect_error(ode_dae(function(t, y, yp) c(1, 2), jac, 0, 1, c(1, 0, 0), yp0, o))
})
