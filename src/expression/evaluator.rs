use crate::errors::CalcError;
use crate::expression::Step;
use crate::number::ExactNum;

pub(crate) fn compute(steps: &[Step]) -> Result<ExactNum, CalcError> {
    let mut stack = Vec::new();
    for token in steps {
        let res = match token {
            Step::Number(num) => *num,
            Step::Unary(op) => {
                let operand = stack.pop().unwrap();
                op.apply(operand)?
            },
            Step::Binary(op) => {
                let right = stack.pop().unwrap();
                let left = stack.pop().unwrap();
                op.apply(left, right)?
            },
        };
        stack.push(res);
    }
    Ok(stack[0])
}