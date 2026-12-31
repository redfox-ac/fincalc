use std::error::Error;
use std::fmt;

/// An error that occurs when evaluating an expression with [`FinCalc::evaluate`](crate::FinCalc::evaluate) or using the TVM calculation functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalcError {
    /// The expression divides by zero or its result is infinite (`1/0`, `ln(0)`).
    DivByZero,
    /// The result is outside the representable number system (`(-4)^0.5`).
    Domain,
    /// The result or an intermediate value is outside the representable range (`2^100`, `2^-100`).
    Overflow,
    /// The numerical calculation could not find a solution.
    NoConvergence,
    /// A number is malformed or too long (`1..2`).
    Tokenizer(TokenizerError),
    /// The expression has an invalid structure (`1+`).
    Syntax(SyntaxError),
}

impl From<TokenizerError> for CalcError {
    fn from(e: TokenizerError) -> Self {
        Self::Tokenizer(e)
    }
}


impl From<SyntaxError> for CalcError {
    fn from(e: SyntaxError) -> Self {
        Self::Syntax(e)
    }
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => write!(f, "result out of range"),
            Self::DivByZero => write!(f, "division by zero"),
            Self::Domain => write!(f, "input outside the function's domain"),
            Self::NoConvergence => write!(f, "cannot converge"),
            Self::Tokenizer(e) => write!(f, "{e}"),
            Self::Syntax(e) => write!(f, "{e}"),
        }
    }
}

impl Error for CalcError {}


/// An error that occurs when splitting an expression into tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenizerError {
    /// An invalid number token.
    InvalidNumber {
        /// Byte position where the invalid number starts.
        pos: usize,
    },
}

impl fmt::Display for TokenizerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidNumber { pos } => write!(f, "invalid number at {pos}"),
        }
    }
}

impl Error for TokenizerError {}


/// An error that occurs when a string cannot be converted to an [`ExactNum`](crate::ExactNum).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseNumberError;

impl fmt::Display for ParseNumberError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid number")
    }
}

impl Error for ParseNumberError {}


/// An error that occurs when parsing the structure of an expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyntaxError {
    /// A token that is not allowed at its position or cannot be interpreted.
    UnexpectedToken {
        /// Byte position of the token that is not allowed at its position or cannot be interpreted.
        pos: usize,
    },
    /// The expression ended in the middle of parsing.
    UnexpectedEnd,
    /// A parenthesis is not closed.
    UnclosedParen {
        /// Byte position where the unclosed parenthesis starts.
        pos: usize,
    },
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedToken { pos } => write!(f, "unexpected token at {pos}"),
            Self::UnexpectedEnd => write!(f, "unexpected end of expression"),
            Self::UnclosedParen { pos } => write!(f, "unclosed parenthesis at {pos}"),
        }
    }
}

impl Error for SyntaxError {}