use crate::ExactNum;

/// Represents when the PMT is paid in time value of money (TVM) calculations.
#[derive(Default, Debug, PartialEq)]
pub enum PaymentTiming {
    /// The PMT occurs at the end of each period. (Default)
    #[default]
    End = 0,
    /// The PMT occurs at the beginning of each period.
    Beginning = 1,
}

/// A struct for time value of money (TVM) calculations.
///
/// The `pv`, `fv`, and `pmt` fields of `Tvm` must follow the cash flow sign convention of standard financial calculators.
/// - Cash inflow: positive `+`
/// - Cash outflow: negative `-`
///
/// The time units of `rate` and `nper` must match.
#[derive(Debug)]
pub struct Tvm {
    /// Present value (PV), the value of the cash flow at the start of the first period.
    pub pv: ExactNum,
    /// Future value (FV), the value of the cash flow at the end of the last period.
    pub fv: ExactNum,
    /// Regular payment per period (PMT), the cash flow that occurs every period.
    pub pmt: ExactNum,
    /// Total number of compounding periods (N), the total number of periods of the investment or loan.
    pub nper: ExactNum,
    /// Interest rate per period (I/Y), the interest rate applied to each period in time value of money calculations.
    ///
    /// # Examples
    ///
    /// ```
    /// use fincalc::{rate, Tvm};
    ///
    /// // 6% per year, monthly payments, 30 years
    /// let tvm = Tvm {
    ///     rate: rate!(6% / 12), // rate: 0.005
    ///     nper: "360".parse().unwrap(),
    ///     ..Tvm::default()
    /// };
    ///
    /// assert_eq!(tvm.rate.to_string(), "0.005");
    /// ```
    pub rate: ExactNum,
    /// Specifies when the PMT is paid in time value of money calculations.
    /// - [`PaymentTiming::End`]: The PMT occurs at the end of each period. (Default)
    /// - [`PaymentTiming::Beginning`]: The PMT occurs at the beginning of each period.
    pub timing: PaymentTiming,
}

impl Default for Tvm {
    fn default() -> Tvm {
        Self {
            pv: ExactNum::ZERO,
            fv: ExactNum::ZERO,
            pmt: ExactNum::ZERO,
            rate: ExactNum::ZERO,
            nper: ExactNum::ZERO,
            timing: PaymentTiming::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CashFlow {
    pub cf: ExactNum,
    pub t: ExactNum,
}