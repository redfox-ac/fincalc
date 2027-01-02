use crate::errors::SyntaxError;
use crate::ExactNum;
use crate::expression::Step;
use crate::expression::Step::{Number, Unary, Binary};
use crate::expression::tokenizer::Token;
use crate::expression::operations::{Assoc, Op, Prec, UnaryOp};

enum Pending<'a> { Paren(Token<'a>, usize), Step(Step) }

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
                pending.push(Pending::Paren(Token::RParen, pos));
            }
            (true, Token::AbsParen) => {
                pending.push(Pending::Paren(Token::AbsParen, pos));
            }
            (true, Token::Sym(_)) => {
                if let Some(op) = token.to_unary_op() && op.is_prefix() {
                    pending.push(Pending::Step(Unary(op)));
                }
                else if let Some(num) = token.to_number() {
                    expects_value = false;
                    steps.push(Number(num));
                }
                else {
                    return Err(SyntaxError::UnexpectedToken { pos }.into());
                }
            }
            (false, Token::Sym(_)) => {
                if let Some(op) = token.to_binary_op() {
                    expects_value = true;

                    while let Some(Pending::Step(step)) = pending.pop_if(|top| top.comes_first(op)) {
                        steps.push(step);
                    }
                    pending.push(Pending::Step(Binary(op)));
                }
                else if let Some(op) = token.to_unary_op() && !op.is_prefix() {
                    steps.push(Unary(op));
                }
                else {
                    return Err(SyntaxError::UnexpectedToken { pos }.into());
                }
            },
            (false, paren) => {
                loop {
                    match pending.pop() {
                        Some(Pending::Step(step)) => steps.push(step),
                        Some(Pending::Paren(pair, ..)) if pair == paren => break,
                        _ => return Err(SyntaxError::UnexpectedToken { pos }.into()),
                    }
                }
                if paren == Token::AbsParen {
                    steps.push(Unary(UnaryOp::Abs));
                }
                if let Some(Pending::Step(step)) = pending.pop_if(|top| matches!(top, Pending::Step(Unary(op)) if op.is_function())) {
                    steps.push(step);
                }
            }
            _ => return Err(SyntaxError::UnexpectedToken { pos }.into()),
        }
    }

    if expects_value {
        return Err(SyntaxError::UnexpectedEnd.into());
    }

    while let Some(top) = pending.pop() {
        match top {
            Pending::Step(step) => steps.push(step),
            Pending::Paren(_, pos) => return Err(SyntaxError::UnclosedParen { pos }.into()),
        }
    }
    Ok(steps)
}

impl Token<'_> {
    fn to_number(self) -> Option<ExactNum> {
        match self {
            Token::Num(num) => Some(num),
            Token::Sym("PI" | "pi") => Some(ExactNum::PI),
            Token::Sym("E" | "e") => Some(ExactNum::E),
            _ => None,
        }
    }

    fn to_binary_op(self) -> Option<Op> {
        match self {
            Token::Sym("+") => Some(Op::Add),
            Token::Sym("-") => Some(Op::Sub),
            Token::Sym("*") => Some(Op::Mul),
            Token::Sym("/") => Some(Op::Div),
            Token::Sym("^") => Some(Op::Pow),
            Token::Sym("MOD" | "mod") => Some(Op::Mod),
            Token::Sym("REM" | "rem") => Some(Op::Rem),
            Token::Sym("C") => Some(Op::Combination),
            Token::Sym("P") => Some(Op::Permutation),
            _ => None,
        }
    }

    fn to_unary_op(self) -> Option<UnaryOp> {
        match self {
            Token::Sym("-") => Some(UnaryOp::Neg),
            Token::Sym("abs") => Some(UnaryOp::Abs),
            Token::Sym("ln") => Some(UnaryOp::Ln),
            Token::Sym("log") => Some(UnaryOp::Log),
            Token::Sym("sqrt") => Some(UnaryOp::Sqrt),
            Token::Sym("!") => Some(UnaryOp::Factorial),
            Token::Sym("%") => Some(UnaryOp::Percent),
            _ => None,
        }
    }
}

impl Pending<'_> {
    fn comes_first(&self, op: Op) -> bool {
        let prec = match self {
            Pending::Paren(_, _) => Prec::Lowest,
            Pending::Step(Unary(op)) => op.prec(),
            Pending::Step(Binary(op)) => op.prec(),
            Pending::Step(_) => unreachable!(),
        };
        prec > op.prec() || prec == op.prec() && op.assoc() == Assoc::Left
    }
}

#[cfg(test)]
mod tests;
