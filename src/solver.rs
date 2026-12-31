use std::iter::once;
use std::sync::LazyLock;
use crate::{scientific, CalcError, ExactNum};
use crate::finance::CashFlow;
use crate::number::Sign;

type Func<'a> = dyn Fn(ExactNum) -> Result<ExactNum, CalcError> + 'a;

pub(crate) static EPSILON: LazyLock<ExactNum> = LazyLock::new(|| scientific!(1e-25));

fn find_root<'a>(f: &Func<'a>, df: &Func<'a>, bracket: (ExactNum, ExactNum)) -> Result<ExactNum, CalcError> {
    let (mut left, mut right) = bracket;
    let two = "2".parse::<ExactNum>().unwrap();

    let f_left = f(left)?;
    let f_left_is_neg = f_left.is_negative();
    if f_left.is_zero() {
        return Ok(left);
    }

    let f_right = f(right)?;
    let f_right_is_neg = f_right.is_negative();
    if f_right.is_zero() {
        return Ok(right);
    }

    assert_ne!(f_left_is_neg, f_right_is_neg, "same sign at both ends");

    let mut pos = left.add(right)?.div(two)?;
    let mut half = right.sub(left)?;
    for _ in 0..200 {
        let f_pos = f(pos)?;
        if f_pos.is_zero() || right.sub(left)? < *EPSILON {
            return Ok(pos);
        }

        if f_left_is_neg == f_pos.is_negative() {
            left = pos;
        }
        else {
            right = pos;
        }

        half = half.div(two)?;
        if let Ok(df_pos) = df(pos) && let Ok(delta) = f_pos.div(df_pos) && let Ok(newton) = pos.sub(delta) && left <= newton && newton <= right && delta <= half && delta.neg()? <= half {
            if delta <= *EPSILON && delta.neg()? <= *EPSILON {
                return Ok(newton);
            }
            pos = newton;
        }
        else {
            pos = left.add(right)?.div(two)?;
        }
    }

    Err(CalcError::NoConvergence)
}

pub(crate) fn solve_rate(cash_flows: &[CashFlow]) -> Result<Vec<ExactNum>, CalcError> {
    assert!(!cash_flows.is_empty(), "cash flows must not be empty");
    assert!(cash_flows.is_sorted_by_key(|cf| cf.t), "not sorted cash flows");

    let normalize = |cash_flows: &[CashFlow]| -> Result<Vec<CashFlow>, CalcError> {
        let mut flows: Vec<CashFlow> = Vec::new();

        for flow in cash_flows {
            match flows.last_mut() {
                Some(last) if last.t == flow.t => last.cf = last.cf.add(flow.cf)?,
                _ => flows.push(CashFlow { cf: flow.cf, t: flow.t }),
            }
        }

        flows.retain(|flow| !flow.cf.is_zero());

        if let Some(ft) = flows.first().map(|flow| flow.t) {
            let high = flows.iter().max_by_key(|&f| if f.cf.is_positive() { f.cf } else { f.cf.neg().unwrap() }).unwrap().cf;

            for flow in &mut flows {
                flow.t = flow.t.sub(ft)?;
                flow.cf = flow.cf.div(high)?;
            }
        }
        Ok(flows)
    };

    let find_roots = |mut flows: Vec<CashFlow>| -> Result<Vec<ExactNum>, CalcError> {
        let mut stages = vec![flows.clone()];
        while let Some(sign_change_time) = flows.windows(2).find(|f| f[0].cf.is_negative() != f[1].cf.is_negative()).map(|f| f[1].t) {
            for f in &mut flows {
                f.cf = f.cf.mul(f.t.sub(sign_change_time)?)?;
            }
            flows = normalize(&flows)?;
            stages.push(flows.clone());
        }

        let mut prev = Vec::new();
        for stage in stages.into_iter().rev().skip(1) {
            let bound: Vec<ExactNum> = once(ExactNum::ZERO).chain(prev).chain(once(ExactNum::ONE)).collect();

            prev = Vec::new();
            for bracket in bound.windows(2) {
                let f = |x: ExactNum| stage.iter().try_fold(ExactNum::ZERO, |acc, f| x.pow(f.t)?.mul(f.cf)?.add(acc));
                let df = |x: ExactNum| stage.iter().try_fold(ExactNum::ZERO, |acc, f| x.pow(f.t.sub(ExactNum::ONE)?)?.mul(f.cf)?.mul(f.t)?.add(acc));

                let sign = |x: ExactNum| -> Result<Sign, CalcError> {
                    let y = f(x)?;
                    Ok(if !x.is_zero() && (EPSILON.neg()?..=*EPSILON).contains(&y) { Sign::Zero } else { y.sign() })
                };

                let root = match (sign(bracket[0])?, sign(bracket[1])?) {
                    (Sign::Zero, _) => bracket[0],
                    (_, Sign::Zero) => bracket[1],
                    (Sign::Negative, Sign::Positive) | (Sign::Positive, Sign::Negative) => find_root(&f, &df, (bracket[0], bracket[1]))?,
                    _ => continue,
                };

                if prev.last().is_none_or(|&p| root != p) {
                    prev.push(root);
                }
            }
        }
        Ok(prev)
    };

    let flows = normalize(cash_flows)?;
    let flows_rev = flows.iter().rev()
        .map(|flow| Ok(CashFlow { cf: flow.cf, t: flows[flows.len() - 1].t.sub(flow.t)? }))
        .collect::<Result<Vec<_>, CalcError>>()?;

    let mut rate = Vec::new();
    for &root in &find_roots(flows_rev)? {
        rate.push(root.sub(ExactNum::ONE)?);
    }
    for &root in find_roots(flows)?.iter().rev() {
        rate.push(ExactNum::ONE.div(root)?.sub(ExactNum::ONE)?);
    }
    rate.dedup();
    Ok(rate)
}

#[cfg(test)]
mod tests;