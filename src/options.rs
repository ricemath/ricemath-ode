//! The options of every adaptive solver: tolerances, step limits and the step count limit.

use crate::error::{Error, invalid};
use crate::float::Float;

/// Tolerances and limits of an adaptive solver. Design point D4 of `PLAN.md`.
///
/// A step is accepted when the error norm of [`error_norm`](crate::control::error_norm) is at
/// most 1: the root mean square of `err_i / (atol + rtol * max(|y0_i|, |y1_i|))`.
///
/// Defaults: `rtol = 1e-3`, `atol = 1e-6`, `first_step = 0` (the start step rule of
/// [`initial_step`](crate::control::initial_step)), `max_step = +infinity`,
/// `max_steps = 100_000`. Change a field after [`Options::default`]:
///
/// ```
/// let mut options = ricemath_ode::Options::<f64>::default();
/// options.rtol = 1e-8;
/// options.atol = 1e-10;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Options<T> {
    /// Relative tolerance. Finite and at least 0.
    pub rtol: T,
    /// Absolute tolerance. Finite and at least 0; `rtol + atol` greater than 0.
    pub atol: T,
    /// The size of the first step; 0 selects the start step rule. Finite and at least 0.
    pub first_step: T,
    /// The largest step size. Greater than 0 (`+infinity` is allowed).
    pub max_step: T,
    /// The largest number of steps (accepted and rejected). At least 1.
    pub max_steps: u32,
}

impl<T: Float> Default for Options<T> {
    fn default() -> Self {
        Self {
            rtol: T::from_f64(1e-3),
            atol: T::from_f64(1e-6),
            first_step: T::ZERO,
            max_step: T::INFINITY,
            max_steps: 100_000,
        }
    }
}

impl<T: Float> Options<T> {
    /// Checks the fields in the order `rtol`, `atol`, `first_step`, `max_step`, `max_steps`.
    ///
    /// # Usage
    ///
    /// The solvers call it for you; call it yourself to check an [`Options`] value early.
    /// `rtol` and `atol` must be finite and at least 0 with a sum above 0; `first_step` finite
    /// and at least 0; `max_step` above 0 (infinity is allowed); `max_steps` at least 1. A
    /// common mistake is `rtol = 0` and `atol = 0` together.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] naming the first field that is wrong (`rtol + atol = 0` is an
    /// error of `atol`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ode::{Error, Options};
    /// let mut options = Options::<f64>::default();
    /// assert!(options.validate().is_ok());
    /// options.rtol = 0.0;
    /// options.atol = 0.0;
    /// assert!(matches!(options.validate(), Err(Error::InvalidInput { name: "atol", .. })));
    /// ```
    ///
    /// # See also
    ///
    /// - [`solve`](crate::solve()): the driver that checks the options
    /// - [`initial_step`](crate::initial_step): also checks the options
    ///
    /// # References
    ///
    /// - Method: `docs/methods/options.md#optionsvalidate`.
    /// - Defined or derived in the method section; no outside source.
    pub fn validate(&self) -> Result<(), Error<T>> {
        let non_negative = |v: T| v.is_finite() && v >= T::ZERO;
        if !non_negative(self.rtol) {
            return Err(invalid("rtol", "must be finite and at least 0"));
        }
        if !non_negative(self.atol) {
            return Err(invalid("atol", "must be finite and at least 0"));
        }
        if self.rtol + self.atol <= T::ZERO {
            return Err(invalid("atol", "rtol + atol must be greater than 0"));
        }
        if !non_negative(self.first_step) {
            return Err(invalid("first_step", "must be finite and at least 0"));
        }
        if self.max_step.is_nan() || self.max_step <= T::ZERO {
            return Err(invalid("max_step", "must be greater than 0"));
        }
        if self.max_steps == 0 {
            return Err(invalid("max_steps", "must be at least 1"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Options;
    use crate::error::Error;

    fn name(o: &Options<f64>) -> &'static str {
        match o.validate() {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "ok",
        }
    }

    #[test]
    fn validate() {
        let good = Options::<f64>::default();
        assert_eq!(name(&good), "ok");
        assert_eq!(Options::<f32>::default().validate(), Ok(()));
        let mut o = good;
        o.rtol = -1.0;
        assert_eq!(name(&o), "rtol");
        o = good;
        o.atol = f64::NAN;
        assert_eq!(name(&o), "atol");
        o = good;
        o.rtol = 0.0;
        o.atol = 0.0;
        assert_eq!(name(&o), "atol");
        o = good;
        o.first_step = f64::INFINITY;
        assert_eq!(name(&o), "first_step");
        o = good;
        o.max_step = 0.0;
        assert_eq!(name(&o), "max_step");
        o = good;
        o.max_steps = 0;
        assert_eq!(name(&o), "max_steps");
    }
}
