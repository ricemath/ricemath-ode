//! Replay of the `rosenbrock23_fd` rows and route P against the exact-Jacobian driver.
use ricemath_ode::rosenbrock23::{rosenbrock23, rosenbrock23_fd, rosenbrock23_fd_work_len};
use ricemath_ode::{Error, Float, Options, Stats};

fn rhs<T: Float>(p: &str, t: T, y: &[T], dy: &mut [T]) {
    let c = T::from_f64;
    match p {
        "oscillator" => {
            dy[0] = y[1];
            dy[1] = -y[0];
        }
        "logistic" => dy[0] = y[0] * (c(1.0) - y[0]),
        "stiff_linear" => {
            dy[0] = c(-501.0) * y[0] + c(500.0) * y[1];
            dy[1] = c(500.0) * y[0] + c(-501.0) * y[1];
        }
        "prothero_robinson" => dy[0] = c(-10000.0) * (y[0] - t.sin()) + t.cos(),
        _ => panic!("unknown problem {p}"),
    }
}

fn jac<T: Float>(p: &str, t: T, y: &[T], jy: &mut [T], jt: &mut [T]) {
    let c = T::from_f64;
    jt.fill(T::ZERO);
    match p {
        "oscillator" => jy.copy_from_slice(&[c(0.0), c(1.0), c(-1.0), c(0.0)]),
        "logistic" => jy[0] = c(1.0) - c(2.0) * y[0],
        "stiff_linear" => jy.copy_from_slice(&[c(-501.0), c(500.0), c(500.0), c(-501.0)]),
        "prothero_robinson" => {
            jy[0] = c(-10000.0);
            jt[0] = c(10000.0) * t.cos() - t.sin();
        }
        _ => panic!("unknown problem {p}"),
    }
}

fn start<T: Float>(p: &str) -> Vec<T> {
    match p {
        "oscillator" => vec![T::ONE, T::ZERO],
        "logistic" => vec![T::from_f64(0.1)],
        "stiff_linear" => vec![T::TWO, T::ZERO],
        _ => vec![T::ZERO],
    }
}

/// Replays every data row of `text` in type `T` and returns the number of rows checked.
fn replay<T: Float>(text: &str) -> usize {
    let mut count = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 10, "row {line}");
        let mut y = start::<T>(c[2]);
        let n = y.len();
        let mut o = Options::default();
        o.rtol = T::from_f64(c[4].parse().unwrap());
        o.atol = T::from_f64(c[5].parse().unwrap());
        let t1 = T::from_f64(c[3].parse().unwrap());
        let mut len = rosenbrock23_fd_work_len(n);
        let mut np = n;
        if c[1] == "E" {
            len -= usize::from(c[7] == "InvalidInput:work");
            np -= usize::from(c[7] == "InvalidInput:pivots");
        }
        let r = rosenbrock23_fd(
            |t, y: &[T], d: &mut [T]| rhs(c[2], t, y, d),
            T::ZERO,
            t1,
            &mut y,
            &o,
            &mut vec![T::ZERO; len],
            &mut vec![0; np],
        );
        if c[1] == "E" {
            let name = c[7].strip_prefix("InvalidInput:").unwrap();
            assert!(
                matches!(r, Err(Error::InvalidInput { name: m, .. }) if m == name),
                "row {line}"
            );
            count += 1;
            continue;
        }
        r.unwrap();
        let [ov, k, scale]: [f64; 3] = [7, 8, 9].map(|x| c[x].parse().unwrap());
        let i: usize = c[6].parse().unwrap();
        let unit = o.atol.to_f64() + o.rtol.to_f64() * scale;
        assert!(
            (y[i].to_f64() - ov).abs() <= k * unit,
            "row {line}: {} vs {ov}",
            y[i].to_f64()
        );
        count += 1;
    }
    count
}

/// 4 problems, 3 tolerances, 6 components in all, routes O and X, and 4 error rows.
const ROWS: usize = 2 * 3 * 6 + 4;

#[test]
fn replay_f64() {
    assert_eq!(
        replay::<f64>(include_str!("data/rosenbrock23_fd.tsv")),
        ROWS
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay::<f32>(include_str!("data/rosenbrock23_fd_f32.tsv")),
        ROWS
    );
}

/// Runs the fd driver or the exact-jac driver; returns the state and the stats.
fn run(p: &str, fd: bool, t1: f64) -> (Vec<f64>, Stats) {
    let mut y = start::<f64>(p);
    let n = y.len();
    let o = Options::<f64>::default();
    let mut piv = vec![0; n];
    let stats = if fd {
        rosenbrock23_fd(
            |t, y: &[f64], d: &mut [f64]| rhs(p, t, y, d),
            0.0,
            t1,
            &mut y,
            &o,
            &mut vec![0.0; rosenbrock23_fd_work_len(n)],
            &mut piv,
        )
    } else {
        rosenbrock23(
            |t, y: &[f64], d: &mut [f64]| rhs(p, t, y, d),
            |t, y: &[f64], jy: &mut [f64], jt: &mut [f64]| jac(p, t, y, jy, jt),
            0.0,
            t1,
            &mut y,
            &o,
            &mut vec![0.0; n * n + 9 * n],
            &mut piv,
        )
    };
    (y, stats.unwrap())
}

const CASES: [(&str, f64); 4] = [
    ("stiff_linear", 1.0),
    ("prothero_robinson", 2.0),
    ("logistic", 10.0),
    ("oscillator", 10.0),
];

#[test]
fn matches_exact_jacobian_driver() {
    let o = Options::<f64>::default();
    for (p, t1) in CASES {
        let (a, sa) = run(p, true, t1);
        let (b, sb) = run(p, false, t1);
        for (a, b) in a.iter().zip(&b) {
            assert!(
                (a - b).abs() <= 10.0 * (o.atol + o.rtol * b.abs()),
                "{p}: {a} vs {b}"
            );
        }
        let extra = u32::try_from(a.len()).unwrap() + 1;
        assert!(
            sa.evaluations >= sa.steps * (extra + 2),
            "{p}: {sa:?} {sb:?}"
        );
    }
}

#[test]
fn linear_f_same_accepted_steps() {
    let (_, sa) = run("stiff_linear", true, 1.0);
    let (_, sb) = run("stiff_linear", false, 1.0);
    assert_eq!(sa.accepted, sb.accepted);
}
