# Replays the reference rows of tests/data (read in place) through the stiff functions and gives
# one invalid input to each kind of call.
library(ricemathode)

data_rows <- function(file, problem) {
  path <- file.path(Sys.getenv("RICEMATH_ODE_DATA", "../../../tests/data"), file)
  if (!file.exists(path)) path <- file.path("..", "..", "..", "tests", "data", file)
  lines <- grep("^#", readLines(path), value = TRUE, invert = TRUE)
  parts <- strsplit(lines, "\t")
  parts <- Filter(function(p) length(p) >= 6 && p[3] == problem, parts)
  expect_gt(length(parts), 0)
  lapply(parts, function(p) c(as.double(p[4]), as.double(p[5]), as.double(p[6])))
}
close <- function(got, want, rel, abs) expect_lte(abs(got - want), rel * abs(want) + abs)
o <- function(rtol, atol) ode_options(rtol = rtol, atol = atol, max_steps = 100000)

stiff <- function(t, y) c(-1000 * y[1] + y[2], y[1] - 2 * y[2])
stiff_j <- function(t, y) matrix(c(-1000, 1, 1, -2), 2, 2, byrow = TRUE)
rob <- function(t, y) {
  r <- c(0.04 * y[1], 1e4 * y[2] * y[3], 3e7 * y[2]^2)
  c(-r[1] + r[2], r[1] - r[2] - r[3], r[3])
}
rob_j <- function(t, y) {
  b <- y[2]
  cc <- y[3]
  c(-0.04, 1e4 * cc, 1e4 * b, 0.04, -1e4 * cc - 6e7 * b, -1e4 * b, 0, 6e7 * b, 0)
}
lin <- function(t, y) c(-y[1] + y[2], 0.5 * y[1] - 2 * y[2])
lin_j <- function(t, y) matrix(c(-1, 1, 0.5, -2), 2, 2, byrow = TRUE)

test_that("Given n, when the work lengths are asked, then they are the Rust ones", {
  expect_equal(ode_radau5_work_len(2), 56)
  expect_equal(ode_bdf_work_len(1), 25)
  expect_gt(ode_radau5_fd_work_len(2), ode_radau5_work_len(2))
  expect_gt(ode_bdf_fd_work_len(1), ode_bdf_work_len(1))
  expect_gt(ode_bdf_band_work_len(3, 1, 1), 0)
})

test_that("Given the stiff linear rows, when radau5 and radau5_fd run, then they agree", {
  for (p in data_rows("radau5.tsv", "stiff_linear")) {
    close(ode_radau5(stiff, stiff_j, 0, p[1], c(1, 1), o(1e-10, 1e-13))$y[p[2] + 1], p[3], 1e-7, 1e-9)
    close(ode_radau5_fd(stiff, 0, p[1], c(1, 1), o(1e-10, 1e-13))$y[p[2] + 1], p[3], 1e-6, 1e-8)
  }
})

test_that("Given the Robertson rows, when radau5 runs, then it agrees", {
  for (p in data_rows("radau5.tsv", "robertson")) {
    close(ode_radau5(rob, rob_j, 0, p[1], c(1, 0, 0), o(1e-10, 1e-14))$y[p[2] + 1], p[3], 1e-6, 1e-12)
  }
})

test_that("Given the index 1 rows, when radau5_mass and radau5_mass_fd run, then they agree", {
  g <- function(t, y) c(-y[1] + y[2], y[1] + 2 * y[2])
  j <- function(t, y) matrix(c(-1, 1, 1, 2), 2, 2, byrow = TRUE)
  m <- matrix(c(1, 0, 0, 0), 2, 2, byrow = TRUE)
  for (p in data_rows("radau5.tsv", "index1")) {
    close(ode_radau5_mass(g, j, m, 0, p[1], c(1, -0.5), o(1e-10, 1e-12))$y[p[2] + 1], p[3], 1e-7, 1e-9)
    close(ode_radau5_mass_fd(g, m, 0, p[1], c(1, -0.5), o(1e-10, 1e-12))$y[p[2] + 1], p[3], 1e-6, 1e-8)
  }
})

test_that("Given the Robertson rows, when bdf and bdf_fd run, then they agree", {
  for (p in data_rows("bdf_reference.tab", "robertson")) {
    close(ode_bdf(rob, rob_j, 0, p[1], c(1, 0, 0), o(1e-8, 1e-12))$y[p[2] + 1], p[3], 1e-5, 1e-10)
  }
  r <- ode_bdf(rob, rob_j, 0, 40, c(1, 0, 0), o(1e-8, 1e-12))
  expect_lt(r$stats[["jacobians"]], r$stats[["steps"]])
  for (p in data_rows("bdf_reference.tab", "robertson_x")) {
    close(ode_bdf_fd(rob, 0, p[1], c(1, 0, 0), o(1e-8, 1e-12))$y[p[2] + 1], p[3], 1e-3, 1e-8)
  }
})

test_that("Given a full band, when bdf_band runs, then it equals bdf", {
  dense <- ode_bdf(lin, lin_j, 0, 1, c(1, 1), o(1e-9, 1e-12))
  band <- ode_bdf_band(lin, lin_j, 1, 1, 0, 1, c(1, 1), o(1e-9, 1e-12))
  close(band$y[1], dense$y[1], 1e-6, 1e-9)
  close(band$y[2], dense$y[2], 1e-6, 1e-9)
})

test_that("Given theta or s of 0, when the interpolants run, then they return the start", {
  expect_equal(ode_radau5_interp(0, 2, c(0.1, 0.2, 0.3)), 2)
  expect_equal(ode_bdf_interp(0, 1, c(5, 4), 1), 5)
})

test_that("Given a start history, when bdf_fixed steps, then it follows exp(-t)", {
  y <- ode_bdf_fixed(function(t, y) -y, function(t, y) -1, 1, 9, 0, 0.1, c(1, exp(-0.1)), 1)
  expect_lt(abs(y - exp(-1)), 3e-2)
})

test_that("Given an invalid input, when a new function runs, then it is a ricemath_ode_error", {
  expect_error(ode_radau5(stiff, stiff_j, 0, 1, numeric(0)), class = "ricemath_ode_error")
  expect_error(ode_bdf(stiff, stiff_j, 0, 1, c(1, 1), o(-1, 1e-9)), class = "ricemath_ode_error")
  expect_error(ode_bdf_fixed(stiff, stiff_j, 0, 1, 0, 0.1, c(1, 1), c(1, 1)),
               class = "ricemath_ode_error")
  boom <- function(t, y) stop("boom")
  expect_error(ode_radau5_fd(boom, 0, 1, 1), "boom")
  expect_error(ode_bdf(stiff, boom, 0, 1, c(1, 1)), "boom")
})
