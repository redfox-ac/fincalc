use rust_decimal::{Decimal, RoundingStrategy};
use rust_decimal::prelude::ToPrimitive;
use super::ExactNum;

/// Rounding method used by [`ExactNum::round`].
#[derive(Copy, Clone, Debug, Default)]
pub enum Rounding {
    /// Banker's rounding.
    #[default]
    HalfEven,
    /// Round half away from zero.
    HalfUp,
    /// Round down, toward zero.
    Down,
    /// Round up, away from zero.
    Up,
}

impl ExactNum {
    /// Rounds to `dp` digits after the decimal point using the given method.
    ///
    /// # Examples
    ///
    /// ```
    /// use fincalc::{Config, FinCalc, Rounding};
    ///
    /// let calc = FinCalc::new(Config::default());
    /// let res = calc.evaluate("12.345").unwrap();
    ///
    /// assert_eq!(res.round(2, Rounding::HalfEven).to_string(), "12.34");
    /// assert_eq!(res.round(2, Rounding::HalfUp).to_string(), "12.35");
    /// assert_eq!(res.round(0, Rounding::Down).to_string(), "12");
    /// assert_eq!(res.round(0, Rounding::Up).to_string(), "13");
    /// ```
    #[must_use]
    pub fn round(self, dp: u32, rounding: Rounding) -> Self {
        let rounding = match rounding {
            Rounding::HalfEven => RoundingStrategy::MidpointNearestEven,
            Rounding::HalfUp => RoundingStrategy::MidpointAwayFromZero,
            Rounding::Down => RoundingStrategy::ToZero,
            Rounding::Up => RoundingStrategy::AwayFromZero,
        };
        Self(self.0.round_dp_with_strategy(dp, rounding))
    }
}

impl ExactNum {
    pub(crate) fn to_fraction(self) -> Option<(i32, i32)> {
        let mut rest = self.0;
        let (mut prev, mut curr) = ((0, 1), (1, 0));

        loop {
            let floor = rest.floor();
            let quo = floor.to_i32()?;
            let next = |prev: i32, curr: i32| quo.checked_mul(curr)?.checked_add(prev);

            let num = next(prev.0, curr.0)?;
            let den = next(prev.1, curr.1)?;

            if self.0 == Decimal::from(num).checked_div(Decimal::from(den))? {
                return Some((num, den));
            }

            (prev, curr) = (curr, (num, den));
            rest = Decimal::ONE.checked_div(rest - floor)?;
        }
    }

    pub(crate) fn limit_digits(self, max_digits: u32) -> Self {
        let int = self.0.trunc().mantissa().unsigned_abs();
        let itd = int.checked_ilog10().map_or(0, |n| n + 1);

        Self(self.0.round_dp(max_digits.saturating_sub(itd)))
    }
}