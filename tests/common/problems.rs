//! The test problems of the fixtures: the Rust mirror of `PROBLEMS`, `rhs`, `jacobian` and
//! `event_g` in `tools/oracle/formulas.py` (same operation order).

use ricemath_ode::Float;

/// A test problem of the fixtures (column `problem`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Problem {
    /// `y' = -y`, `y(0) = 1`.
    Decay,
    /// `y0' = y1`, `y1' = -y0`, `y(0) = (1, 0)`.
    Oscillator,
    /// `y' = y (1 - y)`, `y(0) = 0.1`.
    Logistic,
    /// `y' = -2 t y`, `y(0) = 1`.
    Gaussian,
    /// The Kepler problem, `q(0) = (1/2, 0)`, `p(0) = (0, sqrt(3))` (eccentricity 1/2).
    Kepler,
    /// `y' = A y`, `A = [[-501, 500], [500, -501]]`, `y(0) = (2, 0)` (eigenvalues -1, -1001).
    StiffLinear,
    /// Prothero-Robinson: `y' = -10000 (y - sin t) + cos t`, `y(0) = 0`; `y = sin t`.
    ProtheroRobinson,
}

impl Problem {
    /// The problem of a name of the column `problem` (`None` for `-` or a matrix name).
    pub(crate) fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "decay" => Self::Decay,
            "oscillator" => Self::Oscillator,
            "logistic" => Self::Logistic,
            "gaussian" => Self::Gaussian,
            "kepler" => Self::Kepler,
            "stiff_linear" => Self::StiffLinear,
            "prothero_robinson" => Self::ProtheroRobinson,
            _ => return None,
        })
    }

    /// The start values at `t0 = 0`.
    pub(crate) fn y0<T: Float>(self) -> Vec<T> {
        let c = T::from_f64;
        match self {
            Self::Decay | Self::Gaussian => vec![c(1.0)],
            Self::Oscillator => vec![c(1.0), c(0.0)],
            Self::Logistic => vec![c(0.1)],
            Self::Kepler => vec![c(0.5), c(0.0), c(0.0), c(3.0_f64.sqrt())],
            Self::StiffLinear => vec![c(2.0), c(0.0)],
            Self::ProtheroRobinson => vec![c(0.0)],
        }
    }

    /// `dy = f(t, y)`.
    pub(crate) fn rhs<T: Float>(self, t: T, y: &[T], dy: &mut [T]) {
        let c = T::from_f64;
        match self {
            Self::Decay => dy[0] = -y[0],
            Self::Oscillator => {
                dy[0] = y[1];
                dy[1] = -y[0];
            }
            Self::Logistic => dy[0] = y[0] * (c(1.0) - y[0]),
            Self::Gaussian => dy[0] = -(c(2.0) * t) * y[0],
            Self::Kepler => {
                let r2 = y[0] * y[0] + y[1] * y[1];
                let r3 = r2 * r2.sqrt();
                dy[0] = y[2];
                dy[1] = y[3];
                dy[2] = -y[0] / r3;
                dy[3] = -y[1] / r3;
            }
            Self::StiffLinear => {
                dy[0] = c(-501.0) * y[0] + c(500.0) * y[1];
                dy[1] = c(500.0) * y[0] + c(-501.0) * y[1];
            }
            Self::ProtheroRobinson => dy[0] = c(-10000.0) * (y[0] - t.sin()) + t.cos(),
        }
    }

    /// `jy = df/dy` (row by row, `n * n` values) and `jt = df/dt` at `(t, y)`. The Kepler
    /// problem has no Jacobian here: it writes NaN.
    pub(crate) fn jac<T: Float>(self, t: T, y: &[T], jy: &mut [T], jt: &mut [T]) {
        let c = T::from_f64;
        jt.fill(T::ZERO);
        match self {
            Self::Decay => jy[0] = c(-1.0),
            Self::Oscillator => jy.copy_from_slice(&[c(0.0), c(1.0), c(-1.0), c(0.0)]),
            Self::Logistic => jy[0] = c(1.0) - c(2.0) * y[0],
            Self::Gaussian => {
                jy[0] = -(c(2.0) * t);
                jt[0] = -(c(2.0) * y[0]);
            }
            Self::Kepler => {
                jy.fill(T::NAN);
                jt.fill(T::NAN);
            }
            Self::StiffLinear => {
                jy.copy_from_slice(&[c(-501.0), c(500.0), c(500.0), c(-501.0)]);
            }
            Self::ProtheroRobinson => {
                jy[0] = c(-10000.0);
                jt[0] = c(10000.0) * t.cos() - t.sin();
            }
        }
    }

    /// The event function `g(t, y)`: `y0 - 1/2` (decay, logistic) or `y0` (oscillator,
    /// Kepler; the others too).
    pub(crate) fn event<T: Float>(self, _t: T, y: &[T]) -> T {
        match self {
            Self::Decay | Self::Logistic => y[0] - T::from_f64(0.5),
            _ => y[0],
        }
    }
}
