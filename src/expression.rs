use crate::number::ExactNum;
use crate::operations::{Op, UnaryOp};

pub(crate) enum Step {
    Number(ExactNum),
    Unary(UnaryOp),
    Binary(Op),
}