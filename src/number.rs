use std::cmp::Ordering;
use std::fmt;
use std::ops::Mul;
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

    /// = PI (3.141592653...)
    pub const PI: Self = Self(Decimal::PI);

    /// = E (2.7182818284...)
    pub const E: Self = Self(Decimal::E);

    /// Returns the sign of the number as a [`Sign`](crate::Sign).
    #[must_use]
    pub fn sign(self) -> Sign {
        match self.cmp(&Self::ZERO) {
            Ordering::Less => Sign::Negative,
            Ordering::Equal => Sign::Zero,
            Ordering::Greater => Sign::Positive,
        }
    }

    /// Returns true if the number is 0, false otherwise.
    #[must_use]
    pub fn is_zero(self) -> bool {
        self.sign() == Sign::Zero
    }

    /// Returns true if the number is less than 0, false otherwise.
    #[must_use]
    pub fn is_negative(self) -> bool {
        self.sign() == Sign::Negative
    }

    /// Returns true if the number is greater than 0, false otherwise.
    #[must_use]
    pub fn is_positive(self) -> bool {
        self.sign() == Sign::Positive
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

/// Represents the sign of an [`ExactNum`](crate::ExactNum).
///
/// `Sign` implements `Mul`, so the sign of the product of two numbers can be calculated easily.
#[repr(i8)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Sign {
    /// Negative.
    Negative = -1,
    /// 0
    Zero = 0,
    /// Positive.
    Positive = 1,
}

impl Mul for Sign {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let product = (self as i8) * (rhs as i8);
        unsafe { std::mem::transmute(product) }
    }
}


#[cfg(test)]
mod tests;
mod arithmetic;
mod functions;

pub use functions::Rounding;
