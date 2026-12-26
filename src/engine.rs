use crate::errors::CalcError;
use crate::expression::evaluator::compute;
use crate::number::ExactNum;
use crate::expression::parser::parse;
use crate::expression::tokenizer::tokenize;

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

        let tokens = tokenize(expression)?;
        let parsed = parse(&tokens)?;
        let number = compute(&parsed)?;

        self.apply_max_digits(number)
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
