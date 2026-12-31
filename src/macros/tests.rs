use crate::{Config, ExactNum, FinCalc};

fn check(cases: &[(ExactNum, &str)]) {
    for (got, want) in cases {
        assert_eq!(*got, want.parse().unwrap(), "want: {want}");
    }
}

fn evaluate(src: &str, max_digits: Option<u32>) -> ExactNum {
    FinCalc::new(Config { max_digits }).evaluate(src).unwrap()
}

#[test]
fn percent() {
    check(&[
        (rate!(5%), "0.05"),
        (rate!(4.375%), "0.04375"),
        (rate!(100%), "1"),
        (rate!(0%), "0"),
        (rate!(0.0%), "0"),
    ]);
}

#[test]
fn negative_percent() {
    check(&[
        (rate!(-4%), "-0.04"),
        (rate!(-0.5%), "-0.005"),
        (rate!(-6% / 12), "-0.005"),
        (rate!(-0%), "0"),
    ]);
}

#[test]
fn percent_divided_by_periods() {
    check(&[
        (rate!(6% / 12), "0.005"),
        (rate!(6% / 1), "0.06"),
        (rate!(6% / 0.5), "0.12"),
        (rate!(4.5% / 4), "0.01125"),
        (rate!(0% / 12), "0"),
    ]);
}

#[test]
fn endless_decimals_keep_all_digits() {
    let got = rate!(5% / 12);
    assert_eq!(got, evaluate("5/100/12", None));
    assert_ne!(got, evaluate("5/100/12", Some(24)));
}

#[test]
#[allow(clippy::unreadable_literal)]
fn longest_literals() {
    check(&[
        (rate!(0.00000000000000000000000001%), "0.0000000000000000000000000001"),
        (rate!(1234567890123456789012345678%), "12345678901234567890123456.78"),
        (rate!(100% / 0.00000000000000000000000001), "100000000000000000000000000"),
    ]);
}

#[test]
fn usable_inside_expressions() {
    let total = [rate!(5%), rate!(6% / 12)].map(|rate| rate.to_string()).join("+");
    assert_eq!(evaluate(&total, None), "0.055".parse().unwrap());
}
