//! The coefficients of Radau IIA with 3 stages, derived at run time from the definition.
//!
//! Nodes: the zeros of the right Radau polynomial on `[0, 1]`, `(4 - sqrt 6) / 10`,
//! `(4 + sqrt 6) / 10` and 1. Matrix: `A_ij` is the integral of the Lagrange basis `L_j` from 0
//! to `c_i` (collocation). No other constant is typed: the real eigenvector split of
//! `B = A^-1` follows from its characteristic polynomial.

use crate::float::Float;

/// A 3 by 3 matrix, row-major.
pub(crate) type Mat3<T> = [[T; 3]; 3];

/// The derived coefficients of one method instance.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Coef<T> {
    /// The nodes.
    pub(crate) c: [T; 3],
    /// The Runge-Kutta matrix.
    pub(crate) a: Mat3<T>,
    /// `B = A^-1`.
    pub(crate) b: Mat3<T>,
    /// The real eigenvalue of `B`.
    pub(crate) gamma: T,
    /// The similarity `T` with `T^-1 B T = diag(gamma, cb)`.
    pub(crate) t: Mat3<T>,
    /// `T^-1`.
    pub(crate) ti: Mat3<T>,
    /// The 2 by 2 block of `T^-1 B T` for the complex pair.
    pub(crate) cb: [[T; 2]; 2],
    /// `L_i(0)` of the Lagrange basis on the 3 nodes.
    pub(crate) l0: [T; 3],
}

/// The two nodes other than node `j`.
fn others<T: Float>(c: &[T; 3], j: usize) -> (T, T) {
    match j {
        0 => (c[1], c[2]),
        1 => (c[0], c[2]),
        _ => (c[0], c[1]),
    }
}

/// `m v`.
pub(crate) fn apply3<T: Float>(m: &Mat3<T>, v: [T; 3]) -> [T; 3] {
    let row = |r: &[T; 3]| r[0] * v[0] + r[1] * v[1] + r[2] * v[2];
    [row(&m[0]), row(&m[1]), row(&m[2])]
}

/// Entry `(i, j)`, zero outside.
fn m<T: Float>(x: &Mat3<T>, i: usize, j: usize) -> T {
    x.get(i).and_then(|r| r.get(j)).copied().unwrap_or(T::ZERO)
}

/// Entry `i` of a node vector, zero outside.
fn v<T: Float>(x: &[T; 3], i: usize) -> T {
    x.get(i).copied().unwrap_or(T::ZERO)
}

fn mul3<T: Float>(x: &Mat3<T>, y: &Mat3<T>) -> Mat3<T> {
    let col = |k: usize| apply3(x, [m(y, 0, k), m(y, 1, k), m(y, 2, k)]);
    let (c0, c1, c2) = (col(0), col(1), col(2));
    [
        [c0[0], c1[0], c2[0]],
        [c0[1], c1[1], c2[1]],
        [c0[2], c1[2], c2[2]],
    ]
}

fn cross<T: Float>(u: [T; 3], v: [T; 3]) -> [T; 3] {
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}

fn dot<T: Float>(u: [T; 3], v: [T; 3]) -> T {
    u[0] * v[0] + u[1] * v[1] + u[2] * v[2]
}

fn det3<T: Float>(m: &Mat3<T>) -> T {
    dot(m[0], cross(m[1], m[2]))
}

/// The inverse by cofactors.
fn inv3<T: Float>(m: &Mat3<T>) -> Mat3<T> {
    let d = det3(m);
    let c0 = cross(m[1], m[2]);
    let c1 = cross(m[2], m[0]);
    let c2 = cross(m[0], m[1]);
    [
        [c0[0] / d, c1[0] / d, c2[0] / d],
        [c0[1] / d, c1[1] / d, c2[1] / d],
        [c0[2] / d, c1[2] / d, c2[2] / d],
    ]
}

/// The real root of `x^3 - p x^2 + q x - r` by Newton from `x = p` (convex, monotone there).
fn real_root<T: Float>(p: T, q: T, r: T) -> T {
    let three = T::from_f64(3.0);
    let mut x = p;
    for _ in 0..200 {
        let f = ((x - p) * x + q) * x - r;
        let df = (three * x - T::TWO * p) * x + q;
        let step = f / df;
        x = x - step;
        if step.abs() <= T::EPSILON * x.abs() {
            break;
        }
    }
    x
}

/// Vector `i` of a list of three.
fn vec3<T: Float>(w: &[[T; 3]; 3], i: usize) -> [T; 3] {
    w.get(i).copied().unwrap_or([T::ZERO; 3])
}

/// The column with the largest cross product pair: `(a, b)` of the columns of `m`.
fn pick_pair<T: Float>(w: [[T; 3]; 3]) -> (usize, usize) {
    let size = |a: usize, b: usize| {
        let c = cross(vec3(&w, a), vec3(&w, b));
        dot(c, c)
    };
    let (s01, s02, s12) = (size(0, 1), size(0, 2), size(1, 2));
    if s01 >= s02 && s01 >= s12 {
        (0, 1)
    } else if s02 >= s12 {
        (0, 2)
    } else {
        (1, 2)
    }
}

impl<T: Float> Coef<T> {
    /// Derives the coefficients.
    pub(crate) fn new() -> Self {
        let s6 = T::from_f64(6.0).sqrt();
        let (four, ten) = (T::from_f64(4.0), T::from_f64(10.0));
        let c = [(four - s6) / ten, (four + s6) / ten, T::ONE];
        let third = T::ONE / T::from_f64(3.0);
        let a = [0, 1, 2].map(|i| {
            [0, 1, 2].map(|j| {
                let (p, q) = others(&c, j);
                let cj = v(&c, j);
                let x = v(&c, i);
                (x * x * x * third - (p + q) * x * x * T::HALF + p * q * x) / ((cj - p) * (cj - q))
            })
        });
        let b = inv3(&a);
        let tr = m(&b, 0, 0) + m(&b, 1, 1) + m(&b, 2, 2);
        let minor = |i: usize, j: usize| m(&b, i, i) * m(&b, j, j) - m(&b, i, j) * m(&b, j, i);
        let gamma = real_root(tr, minor(0, 1) + minor(0, 2) + minor(1, 2), det3(&b));
        let shifted = [0, 1, 2]
            .map(|i| [0, 1, 2].map(|j| m(&b, i, j) - if i == j { gamma } else { T::ZERO }));
        let cols = [0, 1, 2].map(|j| [m(&shifted, 0, j), m(&shifted, 1, j), m(&shifted, 2, j)]);
        let (ka, kb) = pick_pair(cols);
        let (ra, rb) = pick_pair(shifted);
        let u = cross(vec3(&shifted, ra), vec3(&shifted, rb));
        let (wa, wb) = (vec3(&cols, ka), vec3(&cols, kb));
        let t = [
            [u[0], wa[0], wb[0]],
            [u[1], wa[1], wb[1]],
            [u[2], wa[2], wb[2]],
        ];
        let ti = inv3(&t);
        let d = mul3(&mul3(&ti, &b), &t);
        let cb = [[m(&d, 1, 1), m(&d, 1, 2)], [m(&d, 2, 1), m(&d, 2, 2)]];
        let l0 = [0, 1, 2].map(|i| {
            let (p, q) = others(&c, i);
            p * q / ((v(&c, i) - p) * (v(&c, i) - q))
        });
        Self {
            c,
            a,
            b,
            gamma,
            t,
            ti,
            cb,
            l0,
        }
    }

    /// The Lagrange basis of the nodes `0, c1, c2, c3` for the nodes `c1, c2, c3` at `theta`.
    pub(crate) fn basis(&self, theta: T) -> [T; 3] {
        [0, 1, 2].map(|j| {
            let (p, q) = others(&self.c, j);
            let cj = v(&self.c, j);
            theta * (theta - p) * (theta - q) / (cj * (cj - p) * (cj - q))
        })
    }
}
