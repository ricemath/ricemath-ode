# Replays the R lines that the native example fixture_results writes from tests/fixtures, and
# compares the bits, the status and the field. RICEMATH_ODE_RESULTS names that file.
library(ricemathode)

hex <- function(x) {
  vapply(x, function(v) paste(format(writeBin(v, raw(), size = 8, endian = "big")), collapse = ""),
         "")
}
unhex <- function(text) {
  if (text == "-") return(double(0))
  vapply(strsplit(text, ",")[[1]], function(h) {
    bytes <- as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L))
    readBin(bytes, "double", size = 8, endian = "big")
  }, 0, USE.NAMES = FALSE)
}

path <- Sys.getenv("RICEMATH_ODE_RESULTS")
if (!nzchar(path)) stop("RICEMATH_ODE_RESULTS must name the native fixture_results.tsv")
lines <- readLines(path)
fields <- function(tag) strsplit(lines[startsWith(lines, paste0(tag, "\t"))], "\t")
trig <- new.env()
for (t in fields("T")) assign(t[2], c(unhex(t[3]), unhex(t[4])), trig)

rounder <- function(single) {
  if (!single) return(identity)
  function(x) readBin(writeBin(x, raw(), size = 4), "double", n = length(x), size = 4)
}

# The test problems of the fixtures, one rounding per operation.
problem <- function(p, r) {
  force(p)
  function(t, y) {
    a <- y[1]
    if (p == 0) return(-a)
    if (p == 1) return(c(y[2], -a))
    if (p == 2) return(r(a * r(1 - a)))
    if (p == 3) return(r(-r(2 * t) * a))
    if (p == 4) {
      r2 <- r(r(a * a) + r(y[2] * y[2]))
      r3 <- r(r2 * r(sqrt(r2)))
      return(c(y[3], y[4], r(-a / r3), r(-y[2] / r3)))
    }
    if (p == 5) return(c(r(r(-501 * a) + r(500 * y[2])), r(r(500 * a) + r(-501 * y[2]))))
    sc <- get(hex(t), trig)
    r(r(-10000 * r(a - r(sc[1]))) + r(sc[2]))
  }
}
jacobian <- function(p, r) {
  force(p)
  function(t, y) {
    data <- if (p == 0) {
      c(-1, 0)
    } else if (p == 1) {
      c(0, 1, -1, 0, 0, 0)
    } else if (p == 2) {
      c(r(1 - r(2 * y[1])), 0)
    } else if (p == 3) {
      c(r(-2 * t), r(-2 * y[1]))
    } else if (p == 5) {
      c(-501, 500, 500, -501, 0, 0)
    } else {
      sc <- get(hex(t), trig)
      c(-10000, r(r(10000 * r(sc[2])) - r(sc[1])))
    }
    n <- length(y)
    list(data[seq_len(n * n)], data[n * n + seq_len(n)])
  }
}
guard <- function(p, r) {
  force(p)
  function(t, y) if (p == 0) r(y[1] - 0.5) else y[if (p == 4) 2 else 1]
}

names_by_number <- c(
  "error_norm", "initial_step", "hermite", "step", "work_len", "solve", "solve_with",
  "solve_dense", "solve_integral", "solve_event", "solve_event_dir", "solve_fixed",
  "richardson_work_len", "solve_fixed_richardson", "lu_factor", "lu_solve", "band_len",
  "band_lu_factor", "band_lu_solve", "lu_det", "lu_solve_transpose", "band_lu_det",
  "matrix_norm1", "lu_rcond1", "rosenbrock23_work_len", "fd_jacobian", "rosenbrock23_step",
  "rosenbrock23", "rosenbrock23_fd_work_len", "rosenbrock23_fd")

run <- function(name, args, single) {
  r <- rounder(single)
  take <- function(k = 1) {
    force(k) # k can itself take a number first
    v <- args[seq_len(k)]
    args <<- args[seq_len(max(length(args) - k, 0)) + k]
    v
  }
  options <- function() {
    stats::setNames(as.list(take(5)), c("rtol", "atol", "first_step", "max_step", "max_steps"))
  }
  stats <- function(s) unname(s$stats)
  if (name == "work_len") return(ode_work_len(take(), take()))
  if (name == "richardson_work_len") return(ode_richardson_work_len(take(), take()))
  if (name == "band_len") return(ode_band_len(take(), take(), take(), single = single))
  if (name == "rosenbrock23_work_len") return(ode_rosenbrock23_work_len(take(), single))
  if (name == "rosenbrock23_fd_work_len") return(ode_rosenbrock23_fd_work_len(take(), single))
  if (name == "error_norm") {
    atol <- take()
    rtol <- take()
    n <- take()
    err <- take(n)
    y0 <- take(n)
    y1 <- take(n)
    return(ode_error_norm(err, y0, y1, atol, rtol, single))
  }
  if (name == "hermite") {
    t <- take()
    t0 <- take()
    t1 <- take()
    n <- take()
    s <- list(t0 = t0, t1 = t1, y0 = take(n), y1 = take(n), f0 = take(n), f1 = take(n))
    return(ode_hermite(s, t, single))
  }
  if (grepl("^(lu_|band_lu_|matrix_norm)", name)) {
    n <- take()
    band <- startsWith(name, "band_")
    kl <- if (band) take() else 0
    ku <- if (band) take() else 0
    anorm <- if (name == "lu_rcond1") take()
    a <- take(min(length(args), if (band) n * (2 * kl + ku + 1) else n * n))
    if (name == "lu_factor") {
      out <- ode_lu_factor(a, n, single)
      return(c(t(out$a), out$pivots - 1))
    }
    if (name == "band_lu_factor") {
      out <- ode_band_lu_factor(a, n, kl, ku, single)
      return(c(out$ab, out$pivots - 1))
    }
    if (name == "matrix_norm1") return(ode_matrix_norm1(a, n, single))
    piv <- take(n) + 1
    return(switch(name,
      lu_solve = ode_lu_solve(a, piv, take(n), n, single),
      lu_solve_transpose = ode_lu_solve_transpose(a, piv, take(n), n, single),
      band_lu_solve = ode_band_lu_solve(a, n, kl, ku, piv, take(n), single),
      lu_det = ode_lu_det(a, piv, n, single),
      band_lu_det = ode_band_lu_det(a, n, kl, ku, piv, single),
      lu_rcond1 = ode_lu_rcond1(a, piv, anorm, n, single)))
  }
  if (name == "initial_step") {
    f <- problem(take(), r)
    t0 <- take()
    t1 <- take()
    q <- take()
    o <- options()
    n <- take()
    y <- take(n)
    return(ode_initial_step(f, t0, t1, y, q, take(n), o, single))
  }
  method <- if (name == "step" || startsWith(name, "solve")) take()
  f <- problem(take(), r)
  if (name == "step") {
    t <- take()
    h <- take()
    y <- take(take())
    out <- ode_step(f, t, h, y, method, k = args, single = single)
    return(c(out$y, out$err))
  }
  if (name %in% c("rosenbrock23", "rosenbrock23_step")) jac <- jacobian(take(), r)
  if (name %in% c("solve_event", "solve_event_dir")) g <- guard(take(), r)
  if (name == "solve_with") take() # the observer number: it never stops
  if (name == "fd_jacobian") {
    t <- take()
    n <- take()
    y <- take(n)
    out <- ode_fd_jacobian(f, t, y, take(n), single)
    return(c(t(out$dfdy), out$dfdt))
  }
  if (name == "rosenbrock23_step") {
    t <- take()
    h <- take()
    out <- ode_rosenbrock23_step(f, jac, t, h, take(take()), single)
    return(c(out$y, out$err))
  }
  t0 <- take()
  if (name != "solve_dense") t1 <- take()
  if (name %in% c("solve_fixed", "solve_fixed_richardson")) {
    steps <- take()
    y <- take(take())
    out <- if (name == "solve_fixed") {
      ode_solve_fixed(f, t0, t1, y, steps, method, single)
    } else {
      ode_solve_fixed_richardson(f, t0, t1, y, steps, method, single)
    }
    return(c(out$y, out$err, stats(out)))
  }
  o <- options()
  direction <- if (name == "solve_event_dir") take()
  n <- take()
  times <- if (name == "solve_dense") take()
  y <- take(n)
  out <- switch(name,
    solve = ode_solve(f, t0, t1, y, method, o, single),
    solve_with = ode_solve_with(f, t0, t1, y, function(s) FALSE, method, o, single),
    solve_dense = ode_solve_dense(f, t0, y, take(times), method, o, single),
    solve_integral = ode_solve_integral(f, t0, t1, y, method, o, single),
    solve_event = ode_solve_event(f, g, t0, t1, y, method, o, single),
    solve_event_dir = ode_solve_event_dir(f, g, t0, t1, y, direction, method, o, single),
    rosenbrock23 = ode_rosenbrock23(f, jac, t0, t1, y, o, single),
    rosenbrock23_fd = ode_rosenbrock23_fd(f, t0, t1, y, o, single))
  c(if (name == "solve_dense") t(out$y_out), out$y, out$integral,
    if (!is.null(out$event)) c(out$event$found, out$event$t), stats(out))
}

test_that("Given each fixture row, when R replays it, then bits, status and field agree", {
  rows <- fields("R")
  end <- as.integer(sub("^END ", "", grep("^END ", lines, value = TRUE)))
  expect_equal(length(rows), end)
  differences <- character(0)
  for (row in rows) {
    name <- names_by_number[as.integer(row[3]) + 1]
    got <- tryCatch({
      v <- run(name, unhex(row[5]), row[2] == "f32")
      c("0", "-", if (length(v)) paste(hex(as.double(v)), collapse = ",") else "-")
    }, ricemath_ode_error = function(e) {
      c(as.character(e$status), if (nzchar(e$field)) e$field else "-", "-")
    }, error = function(e) c("R error", conditionMessage(e), "-"))
    want <- c(row[7], row[8], row[6])
    if (!identical(got, want)) {
      differences <- c(differences, paste(row[4], row[2], name, "R", paste(got, collapse = "/"),
                                          "native", paste(want, collapse = "/")))
    }
  }
  expect_identical(head(differences, 10), character(0),
                   info = paste(length(differences), "differences"))
})
