use crate::errors::CalcError;
use crate::number::ExactNum;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Op { Add, Sub, Mul, Div, Pow }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UnaryOp { Neg }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Prec { Lowest, Sum, Product, Prefix, Power }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Assoc { Left, Right }

impl Op {
    pub fn prec(self) -> Prec {
        match self {
            Op::Add | Op::Sub => Prec::Sum,
            Op::Mul | Op::Div => Prec::Product,
            Op::Pow           => Prec::Power,
        }
    }

    pub fn assoc(self) -> Assoc {
        match self {
            Op::Add | Op::Sub | Op::Mul | Op::Div => Assoc::Left,
            Op::Pow => Assoc::Right,
        }
    }

    pub fn apply(self, a: ExactNum, b: ExactNum) -> Result<ExactNum, CalcError> {
        match self {
            Op::Add => a.add(b),
            Op::Sub => a.sub(b),
            Op::Mul => a.mul(b),
            Op::Div => a.div(b),
            Op::Pow => a.pow(b),
        }
    }
}

impl UnaryOp {
    pub fn prec(self) -> Prec {
        match self {
            UnaryOp::Neg => Prec::Prefix,
        }
    }

    pub fn apply(self, a: ExactNum) -> Result<ExactNum, CalcError> {
        match self {
            UnaryOp::Neg => a.neg(),
        }
    }
}

#[cfg(test)]
mod tests;
