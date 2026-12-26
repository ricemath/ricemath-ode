//! The Butcher tableau of an explicit Runge-Kutta method, and the Bogacki-Shampine 3(2) pair.
//!
//! Design point D2 (`PLAN.md`). A tableau holds its coefficients as `f64` values: each is the
//! `f64` value nearest to the exact rational coefficient, written as `p / q` with integers that
//! `f64` holds exactly. The functions convert each coefficient to the type with
//! [`Float::from_f64`](crate::Float::from_f64) when they use it. The generator of the fixtures
//! checks every order condition of every tableau of the crate in exact rational arithmetic.

/// The Butcher tableau of an explicit Runge-Kutta method with `S` stages, with an embedded
/// method for the error estimate.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Tableau<const S: usize> {
    /// The short name (for example `"bs23"`).
    pub name: &'static str,
    /// The matrix `A`, row by row; zero on and above the diagonal (explicit method).
    pub a: [[f64; S]; S],
    /// The weights `b` of the solution that the solver keeps.
    pub b: [f64; S],
    /// The error weights `e = b - b_hat` (`b_hat`: the weights of the embedded method). All 0
    /// for a method without an error estimate.
    pub e: [f64; S],
    /// The nodes `c` (each the sum of its row of `A`).
    pub c: [f64; S],
    /// The order of the solution of `b`.
    pub order: u32,
    /// The order of the embedded solution (0: no error estimate).
    pub error_order: u32,
    /// First same as last: the last stage is `f(t + h, y_new)`, so it is the first stage of the
    /// next step.
    pub fsal: bool,
}

impl<const S: usize> Tableau<S> {
    /// A tableau from its parts.
    ///
    /// # Usage
    /// Supply the explicit coefficients, orders and first-same-as-last flag.
    /// The constructor stores these parts without validation.
    ///
    /// # Examples
    /// ```
    /// use ricemath_ode::Tableau;
    /// let euler = Tableau::new("euler", [[0.0]], [1.0], [0.0], [0.0], 1, 0, false);
    /// assert_eq!(euler.stages(), 1);
    /// ```
    ///
    /// # See also
    /// [`Self::stages`], [`Self::step_order`], [`BS23`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/tableau.md#tableaunew`.
    /// - Defined or derived in the method section; no outside source.
    #[must_use]
    pub const fn new(
        name: &'static str,
        a: [[f64; S]; S],
        b: [f64; S],
        e: [f64; S],
        c: [f64; S],
        order: u32,
        error_order: u32,
        fsal: bool,
    ) -> Self {
        Self {
            name,
            a,
            b,
            e,
            c,
            order,
            error_order,
            fsal,
        }
    }

    /// The number of stages `S`.
    ///
    /// # Usage
    /// Use the stage count when sizing solver work memory.
    ///
    /// # Examples
    /// ```
    /// use ricemath_ode::BS23;
    /// assert_eq!(BS23.stages(), 4);
    /// ```
    ///
    /// # See also
    /// [`crate::work_len`], [`Self::step_order`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/tableau.md#tableaustages`.
    /// - Defined or derived in the method section; no outside source.
    #[must_use]
    pub const fn stages(&self) -> usize {
        S
    }

    /// The order `q` of the step size rule: the smaller of `order` and `error_order`.
    ///
    /// # Usage
    /// Read the order used by the adaptive step controller; zero denotes no error estimate.
    ///
    /// # Examples
    /// ```
    /// use ricemath_ode::BS23;
    /// assert_eq!(BS23.step_order(), 2);
    /// ```
    ///
    /// # See also
    /// [`Self::stages`], [`crate::solve()`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/tableau.md#tableaustep_order`.
    /// - Defined or derived in the method section; no outside source.
    #[must_use]
    pub const fn step_order(&self) -> u32 {
        if self.error_order < self.order {
            self.error_order
        } else {
            self.order
        }
    }
}

/// The Bogacki-Shampine 3(2) pair: 4 stages, first same as last, solution of order 3, error
/// estimate of order 2 (the pair of `scipy.integrate.RK23` and of MATLAB `ode23`).
///
/// ```text
/// c = 0, 1/2, 3/4, 1
/// A = 1/2; 0, 3/4; 2/9, 1/3, 4/9
/// b = 2/9, 1/3, 4/9, 0           (order 3)
/// b_hat = 7/24, 1/4, 1/3, 1/8    (order 2)
/// e = b - b_hat = -5/72, 1/12, 1/9, -1/8
/// ```
pub const BS23: Tableau<4> = Tableau {
    name: "bs23",
    a: [
        [0.0, 0.0, 0.0, 0.0],
        [1.0 / 2.0, 0.0, 0.0, 0.0],
        [0.0, 3.0 / 4.0, 0.0, 0.0],
        [2.0 / 9.0, 1.0 / 3.0, 4.0 / 9.0, 0.0],
    ],
    b: [2.0 / 9.0, 1.0 / 3.0, 4.0 / 9.0, 0.0],
    e: [-5.0 / 72.0, 1.0 / 12.0, 1.0 / 9.0, -1.0 / 8.0],
    c: [0.0, 1.0 / 2.0, 3.0 / 4.0, 1.0],
    order: 3,
    error_order: 2,
    fsal: true,
};

#[cfg(test)]
mod tests {
    use super::{BS23, Tableau};

    #[test]
    fn bs23_shape() {
        assert_eq!(BS23.stages(), 4);
        assert_eq!(BS23.step_order(), 2);
        for (row, c) in BS23.a.iter().zip(BS23.c) {
            let sum: f64 = row.iter().sum();
            assert!((sum - c).abs() <= 4.0 * f64::EPSILON);
        }
        let b: f64 = BS23.b.iter().sum();
        assert!((b - 1.0).abs() <= 4.0 * f64::EPSILON);
        let e: f64 = BS23.e.iter().sum();
        assert!(e.abs() <= 4.0 * f64::EPSILON);
        let t = Tableau::new("x", [[0.0]], [1.0], [0.0], [0.0], 1, 0, false);
        assert_eq!(t.step_order(), 0);
        assert_eq!(t.name, "x");
    }
}
