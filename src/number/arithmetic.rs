use rust_decimal::{Decimal, MathematicalOps};
use rust_decimal::prelude::FromPrimitive;
use super::{CalcError, ExactNum};

impl ExactNum {
    pub(crate) fn add(self, rhs: Self) -> Result<ExactNum, CalcError> {
        wrap(self.0.checked_add(rhs.0))
    }

    pub(crate) fn sub(self, rhs: Self) -> Result<ExactNum, CalcError> {
        wrap(self.0.checked_sub(rhs.0))
    }

    pub(crate) fn mul(self, rhs: Self) -> Result<ExactNum, CalcError> {
        wrap(self.0.checked_mul(rhs.0))
    }

    pub(crate) fn div(self, rhs: Self) -> Result<ExactNum, CalcError> {
        if rhs.0.is_zero() {
            return Err(CalcError::DivByZero);
        }
        wrap(self.0.checked_div(rhs.0))
    }

    pub(crate) fn modular(self, rhs: Self) -> Result<ExactNum, CalcError> {
        let rem = self.rem(rhs)?;
        Ok(if rem.is_negative() { rhs.abs()?.add(rem)? } else { rem })
    }

    pub(crate) fn rem(self, rhs: Self) -> Result<ExactNum, CalcError> {
        if rhs.0.is_zero() {
            return Err(CalcError::DivByZero);
        }
        wrap(self.0.checked_rem(rhs.0))
    }

    pub(crate) fn pow(self, rhs: Self) -> Result<ExactNum, CalcError> {
        if self.is_zero() && rhs.is_negative() {
            return Err(CalcError::DivByZero);
        }
        if self.is_negative() && !rhs.is_integer() {
            let (num, den) = rhs.to_fraction().ok_or(CalcError::Domain)?;
            if den & 1 == 0 {
                return Err(CalcError::Domain);
            }

            let dec = self.0.abs().checked_powd(rhs.0);
            return wrap(if num & 1 == 0 { dec } else { dec.map(|v| -v) });
        }
        if rhs.is_negative() && rhs.is_integer() && self.0.abs() < Decimal::ONE {
            return wrap(Decimal::ONE.checked_div(self.0).and_then(|inv| inv.checked_powd(-rhs.0)));
        }

        wrap(self.0.checked_powd(rhs.0))
    }

    pub(crate) fn comb(self, rhs: Self) -> Result<ExactNum, CalcError> {
        if !self.is_integer() || self.is_negative() || !rhs.is_integer() || rhs.is_negative() {
            return Err(CalcError::Domain);
        }

        if self < rhs {
            return Ok(ExactNum::ZERO);
        }

        let r = rhs.min(self.sub(rhs)?);
        let mut res = ExactNum::ONE;

        for i in 1..=r.0.as_i128() {
            let mul = self.sub(ExactNum(Decimal::from_i128(i).ok_or(CalcError::Overflow)?))?.add(ExactNum::ONE)?;
            let div = ExactNum(Decimal::from_i128(i).ok_or(CalcError::Overflow)?);
            let gcd = res.gcd(div)?;

            res = res.div(gcd)?.mul(mul.div(div.div(gcd)?)?)?;
        }
        Ok(res)
    }

    pub(crate) fn perm(self, rhs: Self) -> Result<ExactNum, CalcError> {
        if !self.is_integer() || self.is_negative() || !rhs.is_integer() || rhs.is_negative() {
            return Err(CalcError::Domain);
        }

        if self < rhs {
            return Ok(ExactNum::ZERO);
        }

        let mut res = ExactNum::ONE;
        for i in 0..rhs.0.as_i128() {
            res = res.mul(self.sub(ExactNum(Decimal::from_i128(i).ok_or(CalcError::Overflow)?))?)?;
        }
        Ok(res)
    }

    pub(crate) fn gcd(self, rhs: Self) -> Result<ExactNum, CalcError> {
        if self == ExactNum::ZERO && rhs == ExactNum::ZERO {
            return Err(CalcError::DivByZero);
        }

        if !self.is_integer() || !rhs.is_integer() {
            return Err(CalcError::Domain);
        }

        let mut a = self;
        let mut b = rhs;
        while b != ExactNum::ZERO {
            (a, b) = (b, a.rem(b)?);
        }
        Ok(a)
    }
}

impl ExactNum {
    pub(crate) fn neg(self) -> Result<ExactNum, CalcError> {
        Ok(ExactNum(-self.0))
    }

    pub(crate) fn abs(self) -> Result<ExactNum, CalcError> {
        Ok(ExactNum(self.0.abs()))
    }

    pub(crate) fn ln(self) -> Result<ExactNum, CalcError> {
        if self.is_zero() {
            return Err(CalcError::DivByZero);
        }
        if self.is_negative() {
            return Err(CalcError::Domain)
        }
        wrap(Some(self.0.ln()))
    }

    pub(crate) fn log10(self) -> Result<ExactNum, CalcError> {
        if self.is_zero() {
            return Err(CalcError::DivByZero);
        }
        if self.is_negative() {
            return Err(CalcError::Domain)
        }
        wrap(Some(self.0.log10()))
    }

    pub(crate) fn sqrt(self) -> Result<ExactNum, CalcError> {
        if self.is_negative() {
            return Err(CalcError::Domain);
        }
        wrap(self.0.abs().sqrt())
    }

    pub(crate) fn factorial(self) -> Result<ExactNum, CalcError> {
        if !self.is_integer() || self.is_negative() {
            return Err(CalcError::Domain);
        }
        let mut result = Decimal::ONE;
        for i in 1..=self.0.as_i128() {
            result = result.checked_mul(Decimal::from_i128(i).unwrap()).ok_or(CalcError::Overflow)?;
        }
        wrap(Some(result))
    }

    pub(crate) fn percent(self) -> Result<ExactNum, CalcError> {
        self.div(ExactNum(Decimal::ONE_HUNDRED))
    }
}

fn wrap(r: Option<Decimal>) -> Result<ExactNum, CalcError> {
    r.map(ExactNum).ok_or(CalcError::Overflow)
}