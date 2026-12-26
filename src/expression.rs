pub(crate) mod tokenizer;
pub(crate) mod parser;
pub(crate) mod evaluator;
pub(crate) mod operations;

use crate::number::ExactNum;
use crate::expression::operations::{Op, UnaryOp};

pub(crate) enum Step {
    Number(ExactNum),
    Unary(UnaryOp),
    Binary(Op),
}