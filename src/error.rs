//! The error type of every function, and the shared input checks.
//!
//! Design point D3 (`PLAN.md`). A function checks its inputs first, in the order of its
//! arguments, and computes nothing before they pass. The first input that fails is the name
//! in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error<T> {
    /// An input is not valid: NaN, infinite, outside its domain, or a slice that is too short.
    InvalidInput {
        /// The name of the argument or option (for example `"t1"`, `"y"`, `"work"`, `"rtol"`,
        /// `"atol"`, `"max_steps"`, `"steps"`, `"t_out"`, `"pivots"`, `"a"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The step size fell to `16 * EPSILON * |t|` or below before the end was reached.
    StepSizeTooSmall {
        /// The time of the last accepted point.
        t: T,
        /// The step size that was too small.
        h: T,
    },
    /// The solver made `max_steps` steps (accepted and rejected) before the end was reached.
    TooManySteps {
        /// The time of the last accepted point.
        t: T,
    },
    /// The right-hand side gave NaN or an infinite value at the start point.
    NonFiniteValue {
        /// The time of the call.
        t: T,
    },
    /// A matrix of a linear solve has a zero pivot (it is singular in the arithmetic of the
    /// type).
    SingularMatrix {
        /// The column of the zero pivot (from 0).
        column: usize,
    },
}

impl<T: fmt::Display> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::StepSizeTooSmall { t, h } => write!(f, "step size {h} too small at t = {t}"),
            Self::TooManySteps { t } => write!(f, "too many steps, stopped at t = {t}"),
            Self::NonFiniteValue { t } => write!(f, "non-finite value of f at t = {t}"),
            Self::SingularMatrix { column } => write!(f, "singular matrix at column {column}"),
        }
    }
}

impl<T: fmt::Debug + fmt::Display> core::error::Error for Error<T> {}

/// The error of an argument that is not valid.
pub(crate) fn invalid<T>(name: &'static str, reason: &'static str) -> Error<T> {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error<T>> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that the state `y` is not empty and that each value is finite (name `"y"`).
pub(crate) fn check_state<T: Float>(y: &[T]) -> Result<(), Error<T>> {
    if y.is_empty() {
        return Err(invalid("y", "must hold at least one value"));
    }
    if y.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid("y", "each value must be finite"))
    }
}

/// Checks that each value of `v` is finite (the name is the argument that holds them).
pub(crate) fn check_all_finite<T: Float>(name: &'static str, v: &[T]) -> Result<(), Error<T>> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "each value must be finite"))
    }
}

/// Checks that a result has no NaN (an overflow in the arithmetic gives one), else an error.
pub(crate) fn check_no_nan<T: Float>(name: &'static str, v: &[T]) -> Result<(), Error<T>> {
    if v.iter().any(|x| x.is_nan()) {
        Err(invalid(name, "the result is NaN: the values overflow"))
    } else {
        Ok(())
    }
}

/// Checks that a slice holds at least `needed` values.
pub(crate) fn check_len<T, U>(name: &'static str, s: &[U], needed: usize) -> Result<(), Error<T>> {
    if s.len() >= needed {
        Ok(())
    } else {
        Err(invalid(
            name,
            "is shorter than the length that the function needs",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_len, check_state};

    #[test]
    fn checks() {
        assert_eq!(check_finite("t1", 1.0_f64), Ok(()));
        assert!(matches!(
            check_finite("t1", f64::NAN),
            Err(Error::InvalidInput { name: "t1", .. })
        ));
        assert!(check_finite("t0", f32::INFINITY).is_err());
        assert_eq!(check_state(&[1.0_f64, 2.0]), Ok(()));
        assert!(matches!(
            check_state::<f64>(&[]),
            Err(Error::InvalidInput { name: "y", .. })
        ));
        assert!(check_state(&[1.0_f32, f32::NAN]).is_err());
        assert_eq!(check_len::<f64, f64>("work", &[0.0; 4], 4), Ok(()));
        assert!(matches!(
            check_len::<f64, usize>("pivots", &[0; 2], 3),
            Err(Error::InvalidInput { name: "pivots", .. })
        ));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e: Error<f64> = Error::InvalidInput {
            name: "t1",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input t1: x");
        assert_eq!(
            Error::StepSizeTooSmall { t: 1.0_f64, h: 0.5 }.to_string(),
            "step size 0.5 too small at t = 1"
        );
        assert_eq!(
            Error::TooManySteps { t: 2.0_f64 }.to_string(),
            "too many steps, stopped at t = 2"
        );
        assert_eq!(
            Error::NonFiniteValue { t: 0.0_f32 }.to_string(),
            "non-finite value of f at t = 0"
        );
        assert_eq!(
            Error::<f64>::SingularMatrix { column: 3 }.to_string(),
            "singular matrix at column 3"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
