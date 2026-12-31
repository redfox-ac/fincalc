use crate::errors::SyntaxError;
use crate::expression::Step;
use crate::expression::Step::{Number, Unary, Binary};
use crate::expression::tokenizer::Token;
use crate::expression::operations::{Assoc, Op, Prec, UnaryOp};

enum Pending { LParen(usize), Step(Step) }

pub(crate) fn parse<'a, E: From<SyntaxError>>(tokens: impl Iterator<Item = Result<(usize, Token<'a>), E>>) -> Result<Vec<Step>, E> {
    let mut steps = Vec::new();
    let mut pending = Vec::new();
    let mut expects_value = true;

    for item in tokens {
        let (pos, token) = item?;
        match (expects_value, token) {
            (true, Token::Num(num)) => {
                expects_value = false;
                steps.push(Number(num));
            },
            (true, Token::LParen) => {
                pending.push(Pending::LParen(pos));
            }
            (true, Token::Sym(_)) => {
                let op = token.to_unary_op().ok_or(SyntaxError::UnexpectedToken { pos })?;
                pending.push(Pending::Step(Unary(op)));
            }
            (false, Token::RParen) => {
                while let Pending::Step(step) = pending.pop().ok_or(SyntaxError::UnexpectedToken { pos })? {
                    steps.push(step);
                }
                if let Some(Pending::Step(step)) = pending.pop_if(|top| matches!(top, Pending::Step(Unary(op)) if op.is_function())) {
                    steps.push(step);
                }
            }
            (false, Token::Sym(_)) => {
                expects_value = true;

                let op = token.to_binary_op().ok_or(SyntaxError::UnexpectedToken { pos })?;
                while let Some(Pending::Step(step)) = pending.pop_if(|top| top.comes_first(op)) {
                    steps.push(step);
                }
                pending.push(Pending::Step(Binary(op)));
            },
            _ => return Err(SyntaxError::UnexpectedToken { pos }.into()),
        }
    }

    if expects_value {
        return Err(SyntaxError::UnexpectedEnd.into());
    }

    while let Some(top) = pending.pop() {
        match top {
            Pending::Step(step) => steps.push(step),
            Pending::LParen(pos) => return Err(SyntaxError::UnclosedParen { pos }.into()),
        }
    }
    Ok(steps)
}

impl Token<'_> {
    fn to_binary_op(self) -> Option<Op> {
        match self {
            Token::Sym("+") => Some(Op::Add),
            Token::Sym("-") => Some(Op::Sub),
            Token::Sym("*") => Some(Op::Mul),
            Token::Sym("/") => Some(Op::Div),
            Token::Sym("^") => Some(Op::Pow),
            _ => None,
        }
    }

    fn to_unary_op(self) -> Option<UnaryOp> {
        match self {
            Token::Sym("-") => Some(UnaryOp::Neg),
            Token::Sym("ln") => Some(UnaryOp::Ln),
            Token::Sym("sqrt") => Some(UnaryOp::Sqrt),
            _ => None,
        }
    }
}

impl Pending {
    fn comes_first(&self, op: Op) -> bool {
        let prec = match self {
            Pending::LParen(_) => Prec::Lowest,
            Pending::Step(Unary(op)) => op.prec(),
            Pending::Step(Binary(op)) => op.prec(),
            Pending::Step(_) => unreachable!(),
        };
        prec > op.prec() || prec == op.prec() && op.assoc() == Assoc::Left
    }
}

#[cfg(test)]
mod tests;
