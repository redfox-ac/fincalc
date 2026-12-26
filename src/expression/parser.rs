use crate::errors::SyntaxError;
use crate::expression::Step;
use crate::expression::Step::{Number, Unary, Binary};
use crate::expression::tokenizer::Token;
use crate::expression::operations::{Assoc, Op, Prec, UnaryOp};

enum Pending { LParen, Step(Step) }

pub(crate) fn parse(tokens: &[Token]) -> Result<Vec<Step>, SyntaxError> {
    let mut steps = Vec::new();
    let mut pending = Vec::new();
    let mut expects_value = true;

    for &token in tokens {
        match (expects_value, token) {
            (true, Token::Num(num)) => {
                expects_value = false;
                steps.push(Number(num));
            },
            (true, Token::LParen) => {
                pending.push(Pending::LParen);
            }
            (true, Token::Sym(_)) => {
                let op = token.to_unary_op().ok_or(SyntaxError::UnexpectedToken)?;
                pending.push(Pending::Step(Unary(op)));
            }
            (false, Token::RParen) => {
                while let Pending::Step(step) = pending.pop().ok_or(SyntaxError::UnexpectedToken)? {
                    steps.push(step);
                }
                if let Some(Pending::Step(step)) = pending.pop_if(|top| matches!(top, Pending::Step(Unary(op)) if op.is_function())) {
                    steps.push(step);
                }
            }
            (false, Token::Sym(_)) => {
                expects_value = true;

                let op = token.to_binary_op().ok_or(SyntaxError::UnexpectedToken)?;
                while let Some(Pending::Step(step)) = pending.pop_if(|top| top.comes_first(op)) {
                    steps.push(step);
                }
                pending.push(Pending::Step(Binary(op)));
            },
            _ => return Err(SyntaxError::UnexpectedToken),
        }
    }

    if expects_value {
        return Err(SyntaxError::UnexpectedEnd);
    }

    while let Some(top) = pending.pop() {
        let Pending::Step(step) = top else { return Err(SyntaxError::UnclosedParen) };
        steps.push(step);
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
            Pending::LParen => Prec::Lowest,
            Pending::Step(Unary(op)) => op.prec(),
            Pending::Step(Binary(op)) => op.prec(),
            Pending::Step(_) => unreachable!(),
        };
        prec > op.prec() || prec == op.prec() && op.assoc() == Assoc::Left
    }
}

#[cfg(test)]
mod tests;
