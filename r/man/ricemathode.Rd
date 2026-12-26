\name{ricemathode}
\docType{package}
\alias{ricemathode}
\alias{ode_default_options}
\alias{ode_options}
\alias{ode_validate_options}
\alias{ode_solve}
\alias{ode_solve_with}
\alias{ode_solve_dense}
\alias{ode_solve_integral}
\alias{ode_solve_event}
\alias{ode_solve_event_dir}
\alias{ode_solve_fixed}
\alias{ode_solve_fixed_richardson}
\alias{ode_step}
\alias{ode_initial_step}
\alias{ode_error_norm}
\alias{ode_hermite}
\alias{ode_rosenbrock23}
\alias{ode_rosenbrock23_fd}
\alias{ode_rosenbrock23_step}
\alias{ode_fd_jacobian}
\alias{ode_lu_factor}
\alias{ode_lu_solve}
\alias{ode_lu_solve_transpose}
\alias{ode_lu_det}
\alias{ode_lu_rcond1}
\alias{ode_matrix_norm1}
\alias{ode_band_len}
\alias{ode_band_lu_factor}
\alias{ode_band_lu_solve}
\alias{ode_band_lu_det}
\alias{ode_method_stages}
\alias{ode_work_len}
\alias{ode_richardson_work_len}
\alias{ode_rosenbrock23_work_len}
\alias{ode_radau5}
\alias{ode_radau5_fd}
\alias{ode_radau5_mass}
\alias{ode_radau5_mass_fd}
\alias{ode_radau5_interp}
\alias{ode_radau5_work_len}
\alias{ode_radau5_fd_work_len}
\alias{ode_bdf}
\alias{ode_bdf_fd}
\alias{ode_bdf_band}
\alias{ode_bdf_interp}
\alias{ode_bdf_fixed}
\alias{ode_bdf_work_len}
\alias{ode_bdf_fd_work_len}
\alias{ode_bdf_band_work_len}
\alias{ode_dae}
\alias{ode_dae_fd}
\alias{ode_dae_band}
\alias{ode_dae_differential}
\alias{ode_dae_consistent_start}
\alias{ode_dae_consistent_start_fd}
\alias{ode_dae_work_len}
\alias{ode_dae_fd_work_len}
\alias{ode_dae_band_work_len}
\alias{ode_dae_consistent_start_work_len}
\alias{ode_dae_consistent_start_fd_work_len}
\alias{ode_rosenbrock23_fd_work_len}
\alias{ode_error_kind}
\alias{ode_error_kind_name}
\alias{ode_version}
\title{Solvers for ordinary differential equations}
\description{R functions over the C library of ricemath-ode.}
\usage{
ode_default_options(single = FALSE)
ode_options(..., single = FALSE)
ode_validate_options(options, single = FALSE)
ode_solve(f, t0, t1, y, method = "dopri5", options = ode_options(), single = FALSE)
ode_solve_with(f, t0, t1, y, observe, method = "dopri5", options = ode_options(),
  single = FALSE)
ode_solve_dense(f, t0, y, t_out, method = "dopri5", options = ode_options(),
  single = FALSE)
ode_solve_integral(f, t0, t1, y, method = "dopri5", options = ode_options(),
  single = FALSE)
ode_solve_event(f, g, t0, t1, y, method = "dopri5", options = ode_options(),
  single = FALSE)
ode_solve_event_dir(f, g, t0, t1, y, direction, method = "dopri5",
  options = ode_options(), single = FALSE)
ode_solve_fixed(f, t0, t1, y, steps, method = "rk4", single = FALSE)
ode_solve_fixed_richardson(f, t0, t1, y, steps, method = "rk4", single = FALSE)
ode_step(f, t, h, y, method = "dopri5", k = NULL, single = FALSE)
ode_initial_step(f, t0, t1, y, q, f0 = f(t0, y), options = ode_options(),
  single = FALSE)
ode_error_norm(err, y0, y1, atol, rtol, single = FALSE)
ode_hermite(step, t, single = FALSE)
ode_rosenbrock23(f, jac, t0, t1, y, options = ode_options(), single = FALSE)
ode_rosenbrock23_fd(f, t0, t1, y, options = ode_options(), single = FALSE)
ode_rosenbrock23_step(f, jac, t, h, y, single = FALSE)
ode_fd_jacobian(f, t, y, f0 = f(t, y), single = FALSE)
ode_lu_factor(a, n = NULL, single = FALSE)
ode_lu_solve(a, pivots, b, n = NULL, single = FALSE)
ode_lu_solve_transpose(a, pivots, b, n = NULL, single = FALSE)
ode_lu_det(a, pivots, n = NULL, single = FALSE)
ode_lu_rcond1(a, pivots, anorm, n = NULL, single = FALSE)
ode_matrix_norm1(a, n = NULL, single = FALSE)
ode_band_len(n, kl, ku, single = FALSE)
ode_band_lu_factor(ab, n, kl, ku, single = FALSE)
ode_band_lu_solve(ab, n, kl, ku, pivots, b, single = FALSE)
ode_band_lu_det(ab, n, kl, ku, pivots, single = FALSE)
ode_method_stages(method)
ode_work_len(stages, n)
ode_richardson_work_len(stages, n)
ode_rosenbrock23_work_len(n, single = FALSE)
ode_rosenbrock23_fd_work_len(n, single = FALSE)
ode_radau5(f, jac, t0, t1, y, options = ode_options(), single = FALSE)
ode_radau5_fd(f, t0, t1, y, options = ode_options(), single = FALSE)
ode_radau5_mass(f, jac, mass, t0, t1, y, options = ode_options(), single = FALSE)
ode_radau5_mass_fd(f, mass, t0, t1, y, options = ode_options(), single = FALSE)
ode_radau5_interp(theta, y0, z, single = FALSE)
ode_radau5_work_len(n, single = FALSE)
ode_radau5_fd_work_len(n, single = FALSE)
ode_bdf(f, jac, t0, t1, y, options = ode_options(), single = FALSE)
ode_bdf_fd(f, t0, t1, y, options = ode_options(), single = FALSE)
ode_bdf_band(f, jac, kl, ku, t0, t1, y, options = ode_options(), single = FALSE)
ode_bdf_interp(s, order, d, n, single = FALSE)
ode_bdf_fixed(f, jac, order, steps, t0, h, hist, y, single = FALSE)
ode_bdf_work_len(n, single = FALSE)
ode_bdf_fd_work_len(n, single = FALSE)
ode_bdf_band_work_len(n, kl, ku, single = FALSE)
ode_dae(residual, jac, t0, t1, y, yp, options = ode_options(), single = FALSE)
ode_dae_fd(residual, t0, t1, y, yp, options = ode_options(), single = FALSE)
ode_dae_band(residual, jac, kl, ku, t0, t1, y, yp, options = ode_options(), single = FALSE)
ode_dae_differential(residual, jac, differential, t0, t1, y, yp, options = ode_options(), single = FALSE)
ode_dae_consistent_start(residual, jac, t0, y, yp, differential, options = ode_options(), single = FALSE)
ode_dae_consistent_start_fd(residual, t0, y, yp, differential, options = ode_options(), single = FALSE)
ode_dae_work_len(n, single = FALSE)
ode_dae_fd_work_len(n, single = FALSE)
ode_dae_band_work_len(n, kl, ku, single = FALSE)
ode_dae_consistent_start_work_len(n, single = FALSE)
ode_dae_consistent_start_fd_work_len(n, single = FALSE)
ode_error_kind(code)
ode_error_kind_name(code)
ode_version()
}
\arguments{
  \item{f, jac, g, observe}{Functions for the rate of change, the Jacobian, the event and each accepted step.}
  \item{t0, t1, t, h, t_out}{Times and step sizes, in your unit of time.}
  \item{y, y0, y1, err, f0, k}{States, error estimates and rates, as numeric vectors.}
  \item{method, stages, q, direction, steps}{The method and its counts.}
  \item{options, rtol, atol, ...}{Tolerances and limits, from \code{ode_options}.}
  \item{a, ab, b, pivots, anorm, n, kl, ku}{Matrices and their sizes.}
  \item{mass, theta, z, s, order, d, hist}{Inputs of the stiff functions: the mass matrix, the position in a step, the stage values, the history.}
  \item{step}{An accepted step, as \code{observe} gets it.}
  \item{code}{An error code of the C library.}
  \item{single}{Compute in single precision.}
}
\value{A number, a vector or a list. A failed call stops with a \code{ricemath_ode_error}.}
\examples{
ode_solve(function(t, y) -y, 0, 1, 1)$y
}
