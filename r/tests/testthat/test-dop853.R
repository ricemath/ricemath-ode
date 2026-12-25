library(ricemathode)

# The reference file is read in place: tests/data/dop853.tsv (mpmath, 40 digits).
data_path <- normalizePath(file.path("..", "..", "..", "tests", "data", "dop853.tsv"))
rows <- read.delim(data_path, comment.char = "#", stringsAsFactors = FALSE)
decay <- function(t, y) -y
oscillator <- function(t, y) c(y[2], -y[1])
tight <- ode_options(rtol = 1e-13, atol = 1e-14)

test_that("Given the mpmath rows, when dop853_solve runs, then it agrees to 1e-11", {
  expect_equal(nrow(rows), 18L)
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    out <- if (r$problem == "decay") ode_dop853_solve(decay, 0, r$t, 1, tight)
           else ode_dop853_solve(oscillator, 0, r$t, c(1, 0), tight)
    expect_lt(abs(out$y[r$index + 1] - r$value), 1e-11)
  }
})

test_that("Given a step, when dense output is prepared, then its ends match the step", {
  y <- c(1, 0)
  s <- ode_dop853_step(oscillator, 0, 0.3, y)
  rc <- ode_dop853_dense_prepare(oscillator, 0, 0.3, y, s$y, s$k)
  expect_equal(length(rc), 14L)
  expect_equal(ode_dop853_dense_eval(0, 0.3, y, rc, 0), y)
  expect_equal(ode_dop853_dense_eval(0, 0.3, y, rc, 0.3), s$y, tolerance = 1e-14)
  expect_equal(ode_dop853_error_norm(0, 0, 1, 1, 1e-6, 1e-6), 0)
  e <- 3e-9; b <- 4e-9; sc <- 2e-6
  e5 <- (e / sc)^2; e3 <- (b / sc)^2
  expect_equal(ode_dop853_error_norm(e, b, 1, 0.5, 1e-6, 1e-6), e5 / sqrt((e5 + 0.01 * e3)),
               tolerance = 1e-13)
})

test_that("Given dense times and an event, when solved, then they match the exact answer", {
  d <- ode_dop853_solve_dense(oscillator, 0, c(1, 0), c(0.5, 1, 2), tight)
  expect_equal(d$y_out[, 1], cos(c(0.5, 1, 2)), tolerance = 1e-10)
  ev <- ode_dop853_solve_event(oscillator, function(t, y) y[1], 0, 3, c(1, 0), tight)
  expect_true(ev$event$found)
  expect_equal(ev$event$t, pi / 2, tolerance = 1e-9)
})

test_that("Given bad input or a failing callback, when called, then R gets an error", {
  expect_error(ode_dop853_solve(decay, 0, 1, double(0)), class = "ricemath_ode_error")
  expect_error(ode_dop853_solve(decay, 0, 1, 1, ode_options(rtol = -1)),
               class = "ricemath_ode_error")
  expect_error(ode_dop853_solve(function(t, y) stop("boom"), 0, 1, 1), "boom")
  expect_error(ode_dop853_step(function(t, y) c(1, 2), 0, 0.1, 1), "wrong type or length")
})
