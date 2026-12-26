use std::fmt;
use std::str::FromStr;
use rust_decimal::Decimal;
use crate::errors::{CalcError, ParseNumberError};

/// A number that holds the result of a [`FinCalc`](crate::FinCalc) calculation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExactNum(Decimal);

impl ExactNum {
    /// = 0
    pub const ZERO: Self = Self(Decimal::ZERO);

    /// = 1
    pub const ONE: Self = Self(Decimal::ONE);

    /// Returns true if the number is 0, false otherwise.
    #[must_use]
    pub fn is_zero(self) -> bool {
        self.0.is_zero()
    }

    /// Returns true if the number is less than 0, false otherwise.
    #[must_use]
    pub fn is_negative(self) -> bool {
        self.0.is_sign_negative() && !self.is_zero()
    }

    /// Returns true if the number has no fractional part, false otherwise.
    #[must_use]
    pub fn is_integer(self) -> bool {
        self.0.fract().is_zero()
    }
}

impl FromStr for ExactNum {
    type Err = ParseNumberError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Decimal::from_str_exact(s).map(Self).map_err(|_| ParseNumberError)
    }
}

impl fmt::Display for ExactNum {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0.normalize())
    }
}


#[cfg(test)]
mod tests;
mod arithmetic;
mod functions;

pub use functions::Rounding;
