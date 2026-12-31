use crate::errors::CalcError;
use crate::expression::evaluator::compute;
use crate::number::ExactNum;
use crate::expression::parser::parse;
use crate::expression::tokenizer::tokenize;
use crate::finance::{CashFlow, Tvm};
use crate::PaymentTiming;
use crate::solver::{solve_rate, EPSILON};

/// A calculator that evaluates expressions.
///
/// # Examples
///
/// ```
/// use fincalc::{Config, FinCalc};
///
/// let calc = FinCalc::default();
///
/// assert_eq!(calc.evaluate("1+2*3/4").unwrap().to_string(), "2.5");
/// ```
#[derive(Default, Debug)]
pub struct FinCalc {
    config: Config,
}
impl FinCalc {
    /// Creates a calculator with the given configuration.
    #[must_use]
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// Evaluates an expression given as a string and returns the result.
    ///
    /// # Errors
    ///
    /// - [`CalcError::DivByZero`]: The expression divides by zero or its result is infinite.
    /// - [`CalcError::Domain`]: The result is outside the representable number system.
    /// - [`CalcError::Overflow`]: The result or an intermediate value is outside the representable range.
    /// - [`CalcError::Tokenizer`]: A number is malformed or too long.
    /// - [`CalcError::Syntax`]: The expression has an invalid structure.
    ///
    /// # Examples
    ///
    /// ```
    /// use fincalc::{CalcError, Config, FinCalc};
    ///
    /// let calc = FinCalc::new(Config::default());
    ///
    /// assert_eq!(calc.evaluate("1/3*3").unwrap().to_string(), "1");
    /// assert_eq!(calc.evaluate("1/0"), Err(CalcError::DivByZero));
    /// ```
    pub fn evaluate(&self, expression: impl AsRef<str>) -> Result<ExactNum, CalcError> {
        let expression = expression.as_ref();

        let tokens = tokenize(expression).map(|t| t.map_err(CalcError::from));
        let parsed = parse(tokens)?;
        let number = compute(&parsed)?;

        self.apply_max_digits(number)
    }

    /// Calculates the present value (PV) based on the time value of money (TVM).
    ///
    /// Follows the cash flow sign convention of standard financial calculators. <br/>
    /// Cash inflows are positive and cash outflows are negative, and the calculated PV follows the same convention.
    ///
    /// # Arguments
    ///
    /// - `tvm`: A [`Tvm`](crate::Tvm) struct with the financial variables needed for the calculation. `tvm.pv` is not used.
    ///
    /// # Errors
    ///
    /// - [`CalcError::DivByZero`]: The rate is -100% and the number of periods is not zero.
    /// - [`CalcError::Domain`]: The rate is below -100% and the number of periods is not an integer.
    /// - [`CalcError::Overflow`]: The result or an intermediate value is outside the representable range.
    ///
    /// # Examples
    ///
    /// ```
    /// use fincalc::{rate, FinCalc, Tvm};
    ///
    /// let calc = FinCalc::default();
    /// let tvm = Tvm {
    ///     rate: rate!(5%),
    ///     nper: "2".parse().unwrap(),
    ///     fv: "-441".parse().unwrap(),
    ///     ..Tvm::default()
    /// };
    ///
    /// assert_eq!(calc.pv(&tvm).unwrap().to_string(), "400");
    /// ```
    pub fn pv(&self, tvm: &Tvm) -> Result<ExactNum, CalcError> {
        if tvm.rate.is_zero() {
            return self.apply_max_digits(tvm.pmt.mul(tvm.nper)?.add(tvm.fv)?.neg()?);
        }

        let factor = ExactNum::ONE.add(tvm.rate)?.pow(tvm.nper)?;
        let discount_factor = ExactNum::ONE.sub(ExactNum::ONE.div(factor)?)?;

        let pv_fv = tvm.fv.div(factor)?;

        let base_annuity = tvm.pmt.mul(discount_factor)?.div(tvm.rate)?;
        let pv_annuity = match tvm.timing {
            PaymentTiming::End => base_annuity,
            PaymentTiming::Beginning => base_annuity.mul(ExactNum::ONE.add(tvm.rate)?)?,
        };

        self.apply_max_digits(pv_fv.add(pv_annuity)?.neg()?)
    }

    /// Calculates the future value (FV) based on the time value of money (TVM).
    ///
    /// Follows the cash flow sign convention of standard financial calculators. <br/>
    /// Cash inflows are positive and cash outflows are negative, and the calculated FV follows the same convention.
    ///
    /// # Arguments
    ///
    /// - `tvm`: A [`Tvm`](crate::Tvm) struct with the financial variables needed for the calculation. `tvm.fv` is not used.
    ///
    /// # Errors
    ///
    /// - [`CalcError::DivByZero`]: The rate is -100% and the number of periods is negative.
    /// - [`CalcError::Domain`]: The rate is below -100% and the number of periods is not an integer.
    /// - [`CalcError::Overflow`]: The result or an intermediate value is outside the representable range.
    ///
    /// # Examples
    ///
    /// ```
    /// use fincalc::{rate, FinCalc, Tvm};
    ///
    /// let calc = FinCalc::default();
    /// let tvm = Tvm {
    ///     rate: rate!(5%),
    ///     nper: "2".parse().unwrap(),
    ///     pv: "400".parse().unwrap(),
    ///     ..Tvm::default()
    /// };
    ///
    /// assert_eq!(calc.fv(&tvm).unwrap().to_string(), "-441");
    /// ```
    pub fn fv(&self, tvm: &Tvm) -> Result<ExactNum, CalcError> {
        if tvm.rate.is_zero() {
            return self.apply_max_digits(tvm.pmt.mul(tvm.nper)?.add(tvm.pv)?.neg()?);
        }

        let factor = ExactNum::ONE.add(tvm.rate)?.pow(tvm.nper)?;
        let compound_factor = factor.sub(ExactNum::ONE)?;

        let fv_pv = tvm.pv.mul(factor)?;

        let base_annuity = tvm.pmt.mul(compound_factor)?.div(tvm.rate)?;
        let fv_annuity = match tvm.timing {
            PaymentTiming::End => base_annuity,
            PaymentTiming::Beginning => base_annuity.mul(ExactNum::ONE.add(tvm.rate)?)?,
        };

        self.apply_max_digits(fv_pv.add(fv_annuity)?.neg()?)
    }

    /// Calculates the regular payment per period (PMT) based on the time value of money (TVM).
    ///
    /// Follows the cash flow sign convention of standard financial calculators. <br/>
    /// Cash inflows are positive and cash outflows are negative, and the calculated PMT has the sign of the cash flow needed to balance the given PV and FV.
    ///
    /// # Arguments
    ///
    /// - `tvm`: A [`Tvm`](crate::Tvm) struct with the financial variables needed for the calculation. `tvm.pmt` is not used.
    ///
    /// # Errors
    ///
    /// - [`CalcError::DivByZero`]: The number of periods is zero. At a rate of -100%, this also occurs if payments are made at the beginning of each period or the number of periods is negative.
    /// - [`CalcError::Domain`]: The rate is below -100% and the number of periods is not an integer.
    /// - [`CalcError::Overflow`]: The result or an intermediate value is outside the representable range.
    ///
    /// # Examples
    ///
    /// ```
    /// use fincalc::{rate, FinCalc, Tvm};
    ///
    /// let calc = FinCalc::default();
    /// let tvm = Tvm {
    ///     rate: rate!(5%),
    ///     nper: "2".parse().unwrap(),
    ///     pv: "820".parse().unwrap(),
    ///     ..Tvm::default()
    /// };
    ///
    /// assert_eq!(calc.pmt(&tvm).unwrap().to_string(), "-441");
    /// ```
    pub fn pmt(&self, tvm: &Tvm) -> Result<ExactNum, CalcError> {
        if tvm.rate.is_zero() {
            return self.apply_max_digits(tvm.pv.add(tvm.fv)?.div(tvm.nper)?.neg()?);
        }

        let factor = ExactNum::ONE.add(tvm.rate)?.pow(tvm.nper)?;
        let compound_factor = factor.sub(ExactNum::ONE)?;

        let fv_pv = tvm.pv.mul(factor)?;

        let base_pmt = fv_pv.add(tvm.fv)?.mul(tvm.rate)?.div(compound_factor)?;
        let adjusted_pmt = match tvm.timing {
            PaymentTiming::End => base_pmt,
            PaymentTiming::Beginning => base_pmt.div(ExactNum::ONE.add(tvm.rate)?)?,
        };

        self.apply_max_digits(adjusted_pmt.neg()?)
    }

    /// Calculates the total number of compounding periods (N) based on the time value of money (TVM).
    ///
    /// Follows the cash flow sign convention of standard financial calculators. <br/>
    /// Cash inflows are positive and cash outflows are negative, and the result is the number of periods needed to reach the FV with the given PV, PMT, and rate.
    ///
    /// # Arguments
    ///
    /// - `tvm`: A [`Tvm`](crate::Tvm) struct with the financial variables needed for the calculation. `tvm.nper` is not used.
    ///
    /// # Errors
    ///
    /// - [`CalcError::DivByZero`]: The number of periods is infinite, such as when the payment equals the interest. This also occurs if the rate and the payment are both zero, or if the rate is -100%.
    /// - [`CalcError::Domain`]: The rate is below -100%, or the FV cannot be reached, such as when the payment is less than the interest.
    /// - [`CalcError::Overflow`]: The result or an intermediate value is outside the representable range.
    ///
    /// # Examples
    ///
    /// ```
    /// use fincalc::{rate, FinCalc, Tvm};
    ///
    /// let calc = FinCalc::default();
    /// let tvm = Tvm {
    ///     rate: rate!(5%),
    ///     pv: "820".parse().unwrap(),
    ///     pmt: "-441".parse().unwrap(),
    ///     ..Tvm::default()
    /// };
    ///
    /// assert_eq!(calc.nper(&tvm).unwrap().to_string(), "2");
    /// ```
    pub fn nper(&self, tvm: &Tvm) -> Result<ExactNum, CalcError> {
        if tvm.rate.is_zero() {
            return self.apply_max_digits(tvm.pv.add(tvm.fv)?.div(tvm.pmt)?.neg()?);
        }

        let adjusted_pmt = match tvm.timing {
            PaymentTiming::End => tvm.pmt,
            PaymentTiming::Beginning => tvm.pmt.mul(ExactNum::ONE.add(tvm.rate)?)?,
        };

        let num = adjusted_pmt.sub(tvm.fv.mul(tvm.rate)?)?;
        let den = tvm.pv.mul(tvm.rate)?.add(adjusted_pmt)?;

        self.apply_max_digits(num.div(den)?.ln()?.div(ExactNum::ONE.add(tvm.rate)?.ln()?)?)
    }

    /// Calculates the interest rate per period (r) based on the time value of money (TVM).
    ///
    /// Follows the cash flow sign convention of standard financial calculators. <br/>
    /// Cash inflows are positive and cash outflows are negative, and the result is the interest rate needed to reach the FV with the given PV, PMT, and N. <br/>
    /// If there are multiple rates, the one closest to 0 is returned.
    ///
    /// The rate is calculated using the bisection method and Newton's method. <br/>
    /// Because the calculation is numerical, some error may occur.
    ///
    /// # Arguments
    ///
    /// - `tvm`: A [`Tvm`](crate::Tvm) struct with the financial variables needed for the calculation. `tvm.rate` is not used.
    ///
    /// # Errors
    ///
    /// - [`CalcError::Domain`]: No interest rate per period satisfies the given TVM arguments.
    /// - [`CalcError::Overflow`]: The result or an intermediate value is outside the representable range.
    /// - [`CalcError::NoConvergence`]: The numerical calculation could not find a solution.
    ///
    /// # Examples
    ///
    /// ```
    /// use fincalc::{FinCalc, Tvm};
    ///
    /// let calc = FinCalc::default();
    /// let tvm = Tvm {
    ///     nper: "2".parse().unwrap(),
    ///     pv: "400".parse().unwrap(),
    ///     fv: "-441".parse().unwrap(),
    ///     ..Tvm::default()
    /// };
    ///
    /// assert_eq!(calc.rate(&tvm).unwrap().to_string(), "0.05");
    /// ```
    pub fn rate(&self, tvm: &Tvm) -> Result<ExactNum, CalcError> {
        if tvm.pmt.mul(tvm.nper)?.add(tvm.pv)?.add(tvm.fv)?.is_zero() {
            return Ok(ExactNum::ZERO);
        }

        let mut cf = match tvm.timing {
            PaymentTiming::End => vec![
                CashFlow { cf: tvm.pv, t: ExactNum::ZERO },
                CashFlow { cf: tvm.pmt.sub(tvm.pv)?, t: ExactNum::ONE },
                CashFlow { cf: tvm.fv, t: tvm.nper },
                CashFlow { cf: tvm.pmt.add(tvm.fv)?.neg()?, t: tvm.nper.add(ExactNum::ONE)? },
            ],
            PaymentTiming::Beginning => vec![
                CashFlow { cf: tvm.pv.add(tvm.pmt)?, t: ExactNum::ZERO },
                CashFlow { cf: tvm.pv.neg()?, t: ExactNum::ONE },
                CashFlow { cf: tvm.fv.sub(tvm.pmt)?, t: tvm.nper },
                CashFlow { cf: tvm.fv.neg()?, t: tvm.nper.add(ExactNum::ONE)? },
            ],
        };
        cf.sort_by_key(|f| f.t);

        let two = ExactNum::ONE.add(ExactNum::ONE)?;
        let three = two.add(ExactNum::ONE)?;
        let moment = |n: ExactNum| cf.iter().try_fold(ExactNum::ZERO, |acc, f| f.t.pow(n)?.mul(f.cf)?.add(acc));
        if let (Ok(first), Ok(second), Ok(third)) = (moment(ExactNum::ONE), moment(two), moment(three)) && let Ok(near) = first.div(second.div(two)?) && let Ok(cube) = near.pow(three) && (EPSILON.neg()?..=*EPSILON).contains(&cube) {
            let ratio = third.div(three.mul(second)?)?;
            let correction = near.mul(near)?.mul(ExactNum::ONE.div(two)?.add(ratio)?)?;
            return self.apply_max_digits(near.add(correction)?);
        }

        let rate = solve_rate(&cf)?.into_iter().filter(|rate| !rate.is_zero()).min_by_key(|rate| rate.neg().ok().max(Some(*rate))).ok_or(CalcError::Domain)?;
        self.apply_max_digits(rate)
    }
}

impl FinCalc {
    fn apply_max_digits(&self, number: ExactNum) -> Result<ExactNum, CalcError> {
        let number = match self.config.max_digits {
            Some(digits) => number.limit_digits(digits),
            None => number,
        };
        Ok(number)
    }
}


/// Calculation settings for [`FinCalc`].
#[derive(Debug)]
pub struct Config {

    /// Maximum number of digits to keep in the result, counting both the integer and fractional parts.
    ///
    /// Excess fractional digits are rounded, and the integer part is never shortened even if it exceeds the limit. <br/>
    /// If set to None, this limit is not applied. <br/>
    /// Default: Some(24)
    ///
    /// # Examples
    ///
    /// ```
    /// use fincalc::{Config, FinCalc};
    ///
    /// let calculator = FinCalc::new(Config { max_digits: Some(5) });
    ///
    /// assert_eq!(calculator.evaluate("100/3").unwrap().to_string(), "33.333");
    /// assert_eq!(calculator.evaluate("1234567").unwrap().to_string(), "1234567");
    /// ```
    pub max_digits: Option<u32>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_digits: Some(24),
        }
    }
}

#[cfg(test)]
mod tests;
