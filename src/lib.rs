//! fincalc: Evaluates text expressions for financial calculations, avoiding floating-point errors
#![warn(missing_docs)]

mod engine;
mod number;
mod operations;
mod errors;
mod expression;
mod tokenizer;
mod parser;
mod evaluator;

pub use engine::{Config, FinCalc};
pub use errors::{CalcError, ParseNumberError, SyntaxError, TokenizerError};
pub use number::{ExactNum, Rounding};
