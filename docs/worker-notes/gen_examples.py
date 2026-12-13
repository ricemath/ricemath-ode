"""Example bodies for README.md. Outputs are never typed: gen.py gets them from a real run."""

F = "let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];\n"


def head(use):
    return "use ricemath_ode::{" + use + "};\n" + F


EX = {}
EX["solve"] = head("DOPRI5, Options, solve, work_len") + """let mut y = [1.0];
let mut work = [0.0; work_len(7, 1)];
let stats = solve(&DOPRI5, f, 0.0, 1.0, &mut y, &Options::default(), &mut work).unwrap();
println!("y(1) = {:.4}", y[0]);
println!("accepted steps: {}", stats.accepted);
println!("rejected steps: {}", stats.rejected);
"""
EX["solve_with"] = head("Accepted, DOPRI5, Options, solve_with, work_len") + """let mut y = [1.0];
let mut work = [0.0; work_len(7, 1)];
let mut seen = 0;
let options = Options::default();
let observe = |step: &Accepted<'_, f64>| {
    seen += 1;
    step.t1 >= 0.5
};
solve_with(&DOPRI5, f, 0.0, 1.0, &mut y, &options, &mut work, observe).unwrap();
println!("steps seen: {seen}");
println!("y at the stop = {:.4}", y[0]);
"""
EX["work_len"] = """use ricemath_ode::work_len;
println!("{}", work_len(7, 3));
"""
EX["step"] = """use ricemath_ode::{DOPRI5, step};
let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let y = [1.0];
let mut k = [0.0; 7];
let mut y_new = [0.0];
let mut err = [0.0];
f(0.0, &y, &mut k[..1]);
step(&DOPRI5, &mut f, 0.0, 0.1, &y, &mut k, &mut y_new, &mut err).unwrap();
println!("y(0.1) = {:.8}", y_new[0]);
println!("error estimate = {:.2e}", err[0]);
"""
EX["error_norm"] = """use ricemath_ode::error_norm;
let norm = error_norm(&[1e-4], &[1.0], &[1.0001], 1e-6, 1e-3);
println!("{norm:.4}");
"""
EX["initial_step"] = """use ricemath_ode::{Options, initial_step};
let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let y0 = [1.0];
let mut f0 = [0.0];
f(0.0, &y0, &mut f0);
let mut work = [0.0; 2];
let h = initial_step(&mut f, 0.0, 1.0, &y0, &f0, 5, &Options::default(), &mut work).unwrap();
println!("first step = {h:.6}");
"""
EX["solve_dense"] = head("DOPRI5, Options, solve_dense, work_len") + """let t_out = [0.25, 0.5, 1.0];
let mut y = [1.0];
let mut y_out = [0.0; 3];
let mut work = [0.0; work_len(7, 1)];
solve_dense(&DOPRI5, f, 0.0, &mut y, &t_out, &mut y_out, &Options::default(), &mut work).unwrap();
for (t, value) in t_out.iter().zip(&y_out) {
    println!("y({t}) = {value:.4}");
}
"""
EX["hermite"] = """use ricemath_ode::{Accepted, hermite};
let (y0, y1, f0, f1) = ([0.0], [1.0], [1.0], [1.0]);
let step = Accepted { t0: 0.0, t1: 1.0, y0: &y0, y1: &y1, f0: &f0, f1: &f1 };
let mut out = [0.0];
hermite(&step, 0.5, &mut out);
println!("y(0.5) = {:.4}", out[0]);
"""
EX["solve_integral"] = head("DOPRI5, Options, solve_integral, work_len") + """let mut y = [1.0];
let mut area = [0.0];
let mut work = [0.0; work_len(7, 1)];
let options = Options::default();
solve_integral(&DOPRI5, f, 0.0, 1.0, &mut y, &mut area, &options, &mut work).unwrap();
println!("y(1) = {:.4}", y[0]);
println!("area = {:.4}", area[0]);
"""
EX["solve_event"] = "use ricemath_ode::{DOPRI5, Options, solve_event};\n" + """let f = |_t: f64, y: &[f64], dy: &mut [f64]| {
    dy[0] = y[1];
    dy[1] = -9.81;
};
let mut y = [10.0, 0.0];
let mut work = [0.0; 20];
let g = |_t: f64, y: &[f64]| y[0];
let event = solve_event(&DOPRI5, f, g, 0.0, 5.0, &mut y, &Options::default(), &mut work).unwrap();
println!("found: {}", event.found);
println!("time of impact = {:.3}", event.t);
"""
EX["solve_event_dir"] = "use ricemath_ode::{DOPRI5, EventOptions, Options, solve_event_dir};\n" + """let f = |_t: f64, y: &[f64], dy: &mut [f64]| {
    dy[0] = y[1];
    dy[1] = -y[0];
};
let mut y = [0.0, 1.0];
let mut work = [0.0; 20];
let g = |_t: f64, y: &[f64]| y[0];
let options = Options::default();
let rising = EventOptions::new(&options).with_direction(1);
let event = solve_event_dir(&DOPRI5, f, g, 0.0, 10.0, &mut y, &rising, &mut work).unwrap();
println!("first rising zero at t = {:.3}", event.t);
"""
EX["solve_fixed"] = head("RK4, solve_fixed, work_len") + """let mut y = [1.0];
let mut work = [0.0; work_len(4, 1)];
solve_fixed(&RK4, f, 0.0, 1.0, 10, &mut y, &mut work).unwrap();
println!("y(1) = {:.6}", y[0]);
"""
EX["solve_fixed_richardson"] = head("RK4, richardson_work_len, solve_fixed_richardson") + """let mut y = [1.0];
let mut err = [0.0];
let mut work = [0.0; richardson_work_len(4, 1)];
solve_fixed_richardson(&RK4, f, 0.0, 1.0, 10, &mut y, &mut err, &mut work).unwrap();
println!("y(1) = {:.6}", y[0]);
println!("error estimate = {:.2e}", err[0]);
"""
EX["richardson_work_len"] = """use ricemath_ode::richardson_work_len;
println!("{}", richardson_work_len(4, 3));
"""
STIFF = "let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -100.0 * (y[0] - 1.0);\n"
JAC = """let jac = |_t: f64, _y: &[f64], dfdy: &mut [f64], dfdt: &mut [f64]| {
    dfdy[0] = -100.0;
    dfdt[0] = 0.0;
};
"""
EX["rosenbrock23"] = "use ricemath_ode::{Options, rosenbrock23, rosenbrock23_work_len};\n" + STIFF + JAC + """let mut y = [0.0];
let mut work = [0.0; rosenbrock23_work_len(1)];
let mut pivots = [0usize; 1];
let options = Options::default();
let stats = rosenbrock23(f, jac, 0.0, 1.0, &mut y, &options, &mut work, &mut pivots).unwrap();
println!("y(1) = {:.4}", y[0]);
println!("accepted steps: {}", stats.accepted);
"""
EX["rosenbrock23_fd"] = "use ricemath_ode::{Options, rosenbrock23_fd, rosenbrock23_fd_work_len};\n" + STIFF + """let mut y = [0.0];
let mut work = [0.0; rosenbrock23_fd_work_len(1)];
let mut pivots = [0usize; 1];
let options = Options::default();
rosenbrock23_fd(f, 0.0, 1.0, &mut y, &options, &mut work, &mut pivots).unwrap();
println!("y(1) = {:.4}", y[0]);
"""
EX["rosenbrock23_step"] = (
    "use ricemath_ode::{rosenbrock23_step, rosenbrock23_work_len};\n"
    + STIFF.replace("let f", "let mut f")
    + JAC.replace("let jac", "let mut jac")
    + """let mut out = [0.0; 2];
let mut work = [0.0; rosenbrock23_work_len(1)];
let mut pivots = [0usize; 1];
rosenbrock23_step(&mut f, &mut jac, 0.0, 0.01, &[0.0], &mut out, &mut work, &mut pivots).unwrap();
println!("y(0.01) = {:.6}", out[0]);
println!("error estimate = {:.2e}", out[1]);
"""
)
EX["rosenbrock23_work_len"] = """use ricemath_ode::rosenbrock23_work_len;
println!("{}", rosenbrock23_work_len(3));
"""
EX["rosenbrock23_fd_work_len"] = """use ricemath_ode::rosenbrock23_fd_work_len;
println!("{}", rosenbrock23_fd_work_len(3));
"""
EX["fd_jacobian"] = "use ricemath_ode::fd_jacobian;\n" + STIFF.replace("let f", "let mut f") + """let y = [0.0];
let mut f0 = [0.0];
f(0.0, &y, &mut f0);
let (mut jy, mut jt, mut work) = ([0.0], [0.0], [0.0; 2]);
fd_jacobian(&mut f, 0.0, &y, &f0, &mut jy, &mut jt, &mut work).unwrap();
println!("df/dy = {:.3}", jy[0]);
println!("df/dt = {:.3}", jt[0]);
"""
A = "let mut a = [4.0, 3.0, 6.0, 3.0];\nlet mut pivots = [0usize; 2];\nlu_factor(&mut a, 2, &mut pivots).unwrap();\n"
EX["lu_factor"] = "use ricemath_ode::lu_factor;\n" + A + """println!("pivots: {pivots:?}");
println!("packed factors: {a:.4?}");
"""
EX["lu_solve"] = "use ricemath_ode::{lu_factor, lu_solve};\n" + A + """let mut b = [10.0, 12.0];
lu_solve(&a, 2, &pivots, &mut b).unwrap();
println!("x = {b:.4?}");
"""
EX["lu_solve_transpose"] = "use ricemath_ode::{lu_factor, lu_solve_transpose};\n" + A + """let mut b = [10.0, 6.0];
lu_solve_transpose(&a, 2, &pivots, &mut b).unwrap();
println!("x = {b:.4?}");
"""
EX["lu_det"] = "use ricemath_ode::{lu_det, lu_factor};\n" + A + """let det = lu_det(&a, 2, &pivots).unwrap();
println!("det = {det:.4}");
"""
EX["matrix_norm1"] = """use ricemath_ode::matrix_norm1;
let norm = matrix_norm1(&[4.0, 3.0, 6.0, 3.0], 2).unwrap();
println!("{norm:.4}");
"""
EX["lu_rcond1"] = "use ricemath_ode::{lu_factor, lu_rcond1, matrix_norm1};\n" + """let mut a = [4.0, 3.0, 6.0, 3.0];
let anorm = matrix_norm1(&a, 2).unwrap();
let mut pivots = [0usize; 2];
lu_factor(&mut a, 2, &mut pivots).unwrap();
let mut work = [0.0; 4];
let rcond = lu_rcond1(&a, 2, &pivots, anorm, &mut work).unwrap();
println!("rcond = {rcond:.4}");
"""
EX["band_len"] = """use ricemath_ode::band_len;
println!("{}", band_len(3, 1, 1));
"""
BAND = """let (n, kl, ku) = (3_usize, 1_usize, 1_usize);
let dense = [2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0];
let width = 2 * kl + ku + 1;
let mut ab = [0.0; band_len(3, 1, 1)];
for j in 0..n {
    for i in j.saturating_sub(ku)..=(j + kl).min(n - 1) {
        ab[kl + ku + i - j + j * width] = dense[i * n + j];
    }
}
let mut pivots = [0usize; 3];
band_lu_factor(&mut ab, n, kl, ku, &mut pivots).unwrap();
"""
EX["band_lu_factor"] = "use ricemath_ode::{band_len, band_lu_factor};\n" + BAND + """println!("pivots: {pivots:?}");
"""
EX["band_lu_solve"] = "use ricemath_ode::{band_len, band_lu_factor, band_lu_solve};\n" + BAND + """let mut b = [1.0, 0.0, 1.0];
band_lu_solve(&ab, n, kl, ku, &pivots, &mut b).unwrap();
println!("x = {b:.4?}");
"""
EX["band_lu_det"] = "use ricemath_ode::{band_len, band_lu_det, band_lu_factor};\n" + BAND + """let det = band_lu_det(&ab, n, kl, ku, &pivots).unwrap();
println!("det = {det:.4}");
"""

QS_RESULT = head("DOPRI5, Options, solve, work_len") + """let mut y = [1.0];
let mut work = [0.0; work_len(7, 1)];
let options = Options::default();
let stats = solve(&DOPRI5, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
assert!(stats.accepted > 0);
assert_eq!(stats.steps, stats.accepted + stats.rejected);
let expected = (-1.0_f64).exp();
assert!((y[0] - expected).abs() < options.atol + options.rtol);
println!("y(1) = {:.4}", y[0]);
println!("exact = {expected:.4}");
"""
QS_ERROR = head("DOPRI5, Error, Options, solve, work_len") + """let mut y = [1.0];
let mut work = [0.0; work_len(7, 1)];
let options = Options::default();
// The end time is not finite, so the call fails.
match solve(&DOPRI5, f, 0.0, f64::NAN, &mut y, &options, &mut work) {
    Ok(_) => println!("solved"),
    Err(Error::InvalidInput { name, reason }) => println!("bad input {name}: {reason}"),
    Err(other) => println!("other error: {other:?}"),
}
"""
