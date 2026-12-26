ode_methods <- c(bs23 = 0L, dopri5 = 1L, rkf45 = 2L, cash_karp = 3L, rk4 = 4L, euler = 5L,
                 midpoint = 6L, heun = 7L, ralston = 8L, ssprk3 = 9L, rk38 = 10L)

.method <- function(method) {
  if (is.character(method)) {
    number <- ode_methods[method]
    if (length(number) != 1L || is.na(number)) stop("unknown method: ", method)
    return(unname(number))
  }
  as.integer(method)
}

.fail <- function(f) {
  message <- paste0(f$kind, if (nzchar(f$field)) paste0(" (", f$field, ")"),
                    if (nzchar(f$reason)) paste0(": ", f$reason))
  stop(structure(class = c("ricemath_ode_error", "error", "condition"), list(
    message = message, call = NULL, status = f$code %% 256L, code = f$code,
    kind = f$kind, field = f$field, reason = f$reason)))
}

.failed <- function(x) is.list(x) && !is.null(x[["rm_failure"]])

# Calls the library. The callbacks in `args` keep the first R error, raised here afterwards.
.run <- function(what, single, args) {
  caught <- NULL
  args <- lapply(args, function(a) {
    if (!is.function(a)) return(if (is.numeric(a) && !is.matrix(a)) as.double(a) else a)
    force(a)
    function(...) {
      withCallingHandlers(
        {
          value <- a(...)
          if (is.list(value)) {
            lapply(value, function(v) if (is.matrix(v)) v + 0 else as.double(v))
          } else if (is.numeric(value)) as.double(value) else value
        },
        error = function(e) if (is.null(caught)) caught <<- e)
    }
  })
  out <- .Call(rm_call, what, single, args)
  if (!is.null(caught)) stop(caught)
  if (out$callback_failed) {
    stop("a callback returned a value of the wrong type or length, or was interrupted")
  }
  if (.failed(out$value)) .fail(out$value)
  out$value
}

.fixed <- function(what, x = 0L, z = 0L) {
  out <- .Call(rm_fixed, what, x, z)
  if (.failed(out)) .fail(out)
  out
}

.whole <- function(x, name) {
  if (length(x) != 1L || is.na(x) || x < 0 || x > 4294967295 || x != floor(x)) {
    stop(name, " must be a whole number from 0 to 4294967295")
  }
  as.double(x)
}

.covers <- function(x, n, name) {
  if (length(x) < n) stop(name, " is shorter than the state")
}

.options <- function(o) {
  v <- c(o$rtol, o$atol, o$first_step, o$max_step, .whole(o$max_steps, "max_steps"))
  if (length(v) != 5L) stop("options must come from ode_options()")
  as.double(v)
}

ode_default_options <- function(single = FALSE) {
  v <- .run("default_options", single, list())
  list(rtol = v[1], atol = v[2], first_step = v[3], max_step = v[4], max_steps = v[5])
}

ode_options <- function(..., single = FALSE) {
  o <- ode_default_options(single)
  given <- list(...)
  if (length(given) && (is.null(names(given)) || !all(names(given) %in% names(o)))) {
    stop("options are: ", paste(names(o), collapse = ", "))
  }
  o[names(given)] <- given
  o
}

ode_validate_options <- function(options, single = FALSE) {
  invisible(.run("validate_options", single, list(.options(options))))
}

ode_solve <- function(f, t0, t1, y, method = "dopri5", options = ode_options(), single = FALSE) {
  .run("solve", single, list(.method(method), f, t0, t1, y, .options(options)))
}

ode_solve_with <- function(f, t0, t1, y, observe, method = "dopri5", options = ode_options(),
                           single = FALSE) {
  observe <- match.fun(observe)
  .run("solve_with", single, list(.method(method), f, t0, t1, y, .options(options), observe))
}

ode_solve_dense <- function(f, t0, y, t_out, method = "dopri5", options = ode_options(),
                            single = FALSE) {
  .run("solve_dense", single, list(.method(method), f, t0, t0, y, .options(options), t_out))
}

ode_solve_integral <- function(f, t0, t1, y, method = "dopri5", options = ode_options(),
                               single = FALSE) {
  .run("solve_integral", single, list(.method(method), f, t0, t1, y, .options(options)))
}

ode_solve_event <- function(f, g, t0, t1, y, method = "dopri5", options = ode_options(),
                            single = FALSE) {
  .run("solve_event", single, list(.method(method), f, t0, t1, y, .options(options), g))
}

ode_solve_event_dir <- function(f, g, t0, t1, y, direction, method = "dopri5",
                                options = ode_options(), single = FALSE) {
  .run("solve_event_dir", single,
       list(.method(method), f, t0, t1, y, .options(options), g, as.integer(direction)))
}

ode_solve_fixed <- function(f, t0, t1, y, steps, method = "rk4", single = FALSE) {
  .run("solve_fixed", single, list(.method(method), f, t0, t1, y, .whole(steps, "steps")))
}

ode_solve_fixed_richardson <- function(f, t0, t1, y, steps, method = "rk4", single = FALSE) {
  .run("solve_fixed_richardson", single,
       list(.method(method), f, t0, t1, y, .whole(steps, "steps")))
}

ode_step <- function(f, t, h, y, method = "dopri5", k = NULL, single = FALSE) {
  method <- .method(method)
  if (is.null(k)) {
    stages <- ode_method_stages(method)
    k <- c(as.double(f(t, as.double(y))), double((stages - 1) * length(y)))
  }
  .run("step", single, list(method, f, t, h, y, k))
}

ode_initial_step <- function(f, t0, t1, y, q, f0 = f(t0, y), options = ode_options(),
                             single = FALSE) {
  .covers(f0, length(y), "f0")
  .run("initial_step", single, list(f, t0, t1, y, f0, .whole(q, "q"), .options(options)))
}

ode_error_norm <- function(err, y0, y1, atol, rtol, single = FALSE) {
  .covers(y0, length(err), "y0")
  .covers(y1, length(err), "y1")
  .run("error_norm", single, list(err, y0, y1, atol, rtol))
}

ode_hermite <- function(step, t, single = FALSE) {
  for (name in c("y1", "f0", "f1")) .covers(step[[name]], length(step$y0), name)
  .run("hermite", single, list(step$t0, step$t1, step$y0, step$y1, step$f0, step$f1, t))
}

ode_rosenbrock23 <- function(f, jac, t0, t1, y, options = ode_options(), single = FALSE) {
  .run("rosenbrock23", single, list(0L, f, t0, t1, y, .options(options), jac))
}

ode_rosenbrock23_fd <- function(f, t0, t1, y, options = ode_options(), single = FALSE) {
  .run("rosenbrock23_fd", single, list(0L, f, t0, t1, y, .options(options)))
}

ode_rosenbrock23_step <- function(f, jac, t, h, y, single = FALSE) {
  .run("rosenbrock23_step", single, list(f, jac, t, h, y))
}

ode_fd_jacobian <- function(f, t, y, f0 = f(t, y), single = FALSE) {
  .run("fd_jacobian", single, list(f, t, y, f0))
}

# A matrix is given to the library row by row.
.rows <- function(a) if (is.matrix(a)) as.double(t(a)) else as.double(a)
.size <- function(a, n) {
  if (!is.null(n)) return(as.double(n))
  if (!is.matrix(a) || nrow(a) != ncol(a)) stop("give a square matrix, or n")
  as.double(nrow(a))
}
.square <- function(v, n) {
  if (length(v) == n * n) matrix(v, n, n, byrow = TRUE) else v
}

ode_lu_factor <- function(a, n = NULL, single = FALSE) {
  n <- .size(a, n)
  out <- .run("lu_factor", single, list(.rows(a), n, 0, 0))
  out$a <- .square(out$a, n)
  out
}

.lu <- function(what, single, a, n, pivots, last = 0, kl = 0, ku = 0) {
  .run(what, single, list(a, n, kl, ku, pivots, last))
}

ode_lu_solve <- function(a, pivots, b, n = NULL, single = FALSE) {
  .lu("lu_solve", single, .rows(a), .size(a, n), pivots, b)
}

ode_lu_solve_transpose <- function(a, pivots, b, n = NULL, single = FALSE) {
  .lu("lu_solve_transpose", single, .rows(a), .size(a, n), pivots, b)
}

ode_lu_det <- function(a, pivots, n = NULL, single = FALSE) {
  .lu("lu_det", single, .rows(a), .size(a, n), pivots)
}

ode_lu_rcond1 <- function(a, pivots, anorm, n = NULL, single = FALSE) {
  .lu("lu_rcond1", single, .rows(a), .size(a, n), pivots, anorm)
}

ode_matrix_norm1 <- function(a, n = NULL, single = FALSE) {
  .run("matrix_norm1", single, list(.rows(a), .size(a, n)))
}

# Band storage is the plain vector that the C library uses; it is passed unchanged.
ode_band_lu_factor <- function(ab, n, kl, ku, single = FALSE) {
  out <- .run("band_lu_factor", single, list(as.double(ab), n, kl, ku))
  list(ab = out$a, pivots = out$pivots)
}

ode_band_lu_solve <- function(ab, n, kl, ku, pivots, b, single = FALSE) {
  .lu("band_lu_solve", single, as.double(ab), n, pivots, b, kl, ku)
}

ode_band_lu_det <- function(ab, n, kl, ku, pivots, single = FALSE) {
  .lu("band_lu_det", single, as.double(ab), n, pivots, 0, kl, ku)
}

ode_band_len <- function(n, kl, ku, single = FALSE) .run("band_len", single, list(n, kl, ku))
ode_rosenbrock23_work_len <- function(n, single = FALSE) {
  .run("rosenbrock23_work_len", single, list(n))
}
ode_rosenbrock23_fd_work_len <- function(n, single = FALSE) {
  .run("rosenbrock23_fd_work_len", single, list(n))
}
ode_method_stages <- function(method) .fixed("method_stages", .method(method))
ode_work_len <- function(stages, n) .fixed("work_len", as.double(stages), as.double(n))
ode_richardson_work_len <- function(stages, n) {
  .fixed("richardson_work_len", as.double(stages), as.double(n))
}
ode_error_kind <- function(code) .fixed("error_kind", as.integer(code))
ode_error_kind_name <- function(code) .fixed("error_kind_name", as.integer(code))
ode_version <- function() .fixed("version")

# DOP853 (order 8). The step returns y, err5, err3 and k; pass k on to the dense output.
ode_dop853_step <- function(f, t, h, y, single = FALSE) {
  .run("dop853_step", single, list(0L, f, t, h, y))
}

ode_dop853_error_norm <- function(err5, err3, y0, y1, atol, rtol, single = FALSE) {
  .covers(err3, length(err5), "err3")
  .covers(y0, length(err5), "y0")
  .covers(y1, length(err5), "y1")
  .run("dop853_error_norm", single, list(atol, rtol, err5, err3, y0, y1))
}

ode_dop853_dense_prepare <- function(f, t, h, y, y_new, k, single = FALSE) {
  .covers(y_new, length(y), "y_new")
  .run("dop853_dense_prepare", single, list(0L, f, t, h, y, y_new, k))
}

ode_dop853_dense_eval <- function(t0, h, y0, rc, t, single = FALSE) {
  .covers(rc, 7L * length(y0), "rc")
  .run("dop853_dense_eval", single, list(t0, h, y0, rc, t))
}

ode_dop853_solve <- function(f, t0, t1, y, options = ode_options(), single = FALSE) {
  .run("dop853_solve", single, list(0L, f, t0, t1, y, .options(options)))
}

ode_dop853_solve_dense <- function(f, t0, y, t_out, options = ode_options(), single = FALSE) {
  .run("dop853_solve_dense", single, list(0L, f, t0, t0, y, .options(options), t_out))
}

ode_dop853_solve_event <- function(f, g, t0, t1, y, options = ode_options(), single = FALSE) {
  .run("dop853_solve_event", single, list(0L, f, t0, t1, y, .options(options), g))
}

# Radau IIA (order 5) and BDF (orders 1 to 5) for stiff problems. The Jacobian function returns
# the n by n matrix (a matrix, or a vector by rows). `mass` is the n by n mass matrix.
# The library reads the Jacobian by rows: a matrix is turned into its rows.
.jac <- function(jac) {
  force(jac)
  function(t, y) {
    v <- jac(t, y)
    as.double(if (is.matrix(v)) t(v) else v)
  }
}

ode_radau5_work_len <- function(n, single = FALSE) .run("radau5_work_len", single, list(n))
ode_radau5_fd_work_len <- function(n, single = FALSE) .run("radau5_fd_work_len", single, list(n))
ode_bdf_work_len <- function(n, single = FALSE) .run("bdf_work_len", single, list(n))
ode_bdf_fd_work_len <- function(n, single = FALSE) .run("bdf_fd_work_len", single, list(n))
ode_bdf_band_work_len <- function(n, kl, ku, single = FALSE) {
  .run("bdf_band_work_len", single, list(n, kl, ku))
}

ode_radau5_interp <- function(theta, y0, z, single = FALSE) {
  .run("radau5_interp", single, list(theta, y0, z))
}

ode_bdf_interp <- function(s, order, d, n, single = FALSE) {
  .run("bdf_interp", single, list(s, order, d, n))
}

ode_radau5 <- function(f, jac, t0, t1, y, options = ode_options(), single = FALSE) {
  .run("radau5", single, list(f, .jac(jac), t0, t1, y, .options(options)))
}

ode_radau5_fd <- function(f, t0, t1, y, options = ode_options(), single = FALSE) {
  .run("radau5_fd", single, list(f, NULL, t0, t1, y, .options(options)))
}

ode_radau5_mass <- function(f, jac, mass, t0, t1, y, options = ode_options(), single = FALSE) {
  .run("radau5_mass", single, list(f, .jac(jac), t0, t1, y, .options(options), .rows(mass)))
}

ode_radau5_mass_fd <- function(f, mass, t0, t1, y, options = ode_options(), single = FALSE) {
  .run("radau5_mass_fd", single, list(f, NULL, t0, t1, y, .options(options), .rows(mass)))
}

ode_bdf <- function(f, jac, t0, t1, y, options = ode_options(), single = FALSE) {
  .run("bdf", single, list(f, .jac(jac), t0, t1, y, .options(options)))
}

ode_bdf_fd <- function(f, t0, t1, y, options = ode_options(), single = FALSE) {
  .run("bdf_fd", single, list(f, NULL, t0, t1, y, .options(options)))
}

ode_bdf_band <- function(f, jac, kl, ku, t0, t1, y, options = ode_options(), single = FALSE) {
  .run("bdf_band", single, list(f, .jac(jac), t0, t1, y, .options(options), kl, ku))
}

# The fixed-step diagnostic: `hist` holds order + 1 columns of the history, newest first.
ode_bdf_fixed <- function(f, jac, order, steps, t0, h, hist, y, single = FALSE) {
  .run("bdf_fixed", single, list(order, steps, f, .jac(jac), t0, h, hist, y))
}

# The implicit equations F(t, y, yp) = 0 of index 1. `residual(t, y, yp)` returns n values and
# `jac(t, y, yp, c)` returns dF/dy + c dF/dyp: a matrix, or a row-major vector (band layout for band).
.djac <- function(jac) {
  force(jac)
  function(t, y, yp, c) {
    v <- jac(t, y, yp, c)
    as.double(if (is.matrix(v)) t(v) else v)
  }
}

.flags <- function(x) as.double(as.logical(x))

ode_dae_work_len <- function(n, single = FALSE) .run("dae_work_len", single, list(n))
ode_dae_fd_work_len <- function(n, single = FALSE) .run("dae_fd_work_len", single, list(n))
ode_dae_band_work_len <- function(n, kl, ku, single = FALSE) {
  .run("dae_band_work_len", single, list(n, kl, ku))
}
ode_dae_consistent_start_work_len <- function(n, single = FALSE) {
  .run("dae_consistent_start_work_len", single, list(n))
}
ode_dae_consistent_start_fd_work_len <- function(n, single = FALSE) {
  .run("dae_consistent_start_fd_work_len", single, list(n))
}

ode_dae <- function(residual, jac, t0, t1, y, yp, options = ode_options(), single = FALSE) {
  .run("dae", single, list(residual, .djac(jac), t0, t1, y, yp, .options(options)))
}

ode_dae_fd <- function(residual, t0, t1, y, yp, options = ode_options(), single = FALSE) {
  .run("dae_fd", single, list(residual, NULL, t0, t1, y, yp, .options(options)))
}

ode_dae_band <- function(residual, jac, kl, ku, t0, t1, y, yp, options = ode_options(),
                         single = FALSE) {
  .run("dae_band", single,
       list(residual, .djac(jac), t0, t1, y, yp, .options(options), kl, ku))
}

ode_dae_differential <- function(residual, jac, differential, t0, t1, y, yp,
                                 options = ode_options(), single = FALSE) {
  .run("dae_differential", single,
       list(residual, .djac(jac), t0, t1, y, yp, .options(options), .flags(differential)))
}

ode_dae_consistent_start <- function(residual, jac, t0, y, yp, differential,
                                     options = ode_options(), single = FALSE) {
  .run("dae_consistent_start", single,
       list(residual, .djac(jac), t0, y, yp, .options(options), .flags(differential)))
}

ode_dae_consistent_start_fd <- function(residual, t0, y, yp, differential,
                                        options = ode_options(), single = FALSE) {
  .run("dae_consistent_start_fd", single,
       list(residual, NULL, t0, y, yp, .options(options), .flags(differential)))
}
