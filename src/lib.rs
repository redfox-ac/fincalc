//! fincalc: A simple Rust library for accurate financial calculations, avoiding floating-point errors.
#![warn(missing_docs)]

mod engine;
mod number;
mod errors;
mod expression;
mod macros;
mod finance;
mod solver;

pub use engine::{Config, FinCalc};
pub use finance::{PaymentTiming, Tvm};
pub use errors::{CalcError, ParseNumberError, SyntaxError, TokenizerError};
pub use number::{ExactNum, Rounding, Sign};
