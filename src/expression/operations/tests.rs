use super::*;

fn n(s: &str) -> ExactNum {
    s.parse().unwrap()
}

fn max() -> ExactNum {
    n("79228162514264337593543950335")
}

fn min() -> ExactNum {
    n("-79228162514264337593543950335")
}

fn assert_close(got: Result<ExactNum, CalcError>, want: &str, input: &str) {
    let got = got.unwrap_or_else(|e| panic!("input: {input}, error: {e:?}"));
    let error = got.sub(n(want)).unwrap();
    let limit = n("0.00000000000000000001");
    assert!(limit.neg().unwrap() < error && error < limit, "input: {input}, got: {got}, expected: {want}");
}

#[test]
fn arithmetic() {
    let cases = [
        (Op::Add, "0.1", "0.2", "0.3"),
        (Op::Sub, "1", "3", "-2"),
        (Op::Mul, "1.5", "2", "3"),
        (Op::Mul, "-2", "-3", "6"),
        (Op::Div, "1", "4", "0.25"),
        (Op::Div, "0", "5", "0"),
    ];
    for (op, a, b, want) in cases {
        assert_eq!(op.apply(n(a), n(b)), Ok(n(want)), "{a} {op:?} {b}");
    }
}

#[test]
fn div_by_zero() {
    for zero in ["0", "0.00"] {
        assert_eq!(Op::Div.apply(n("1"), n(zero)), Err(CalcError::DivByZero), "1 / {zero}");
    }
}

#[test]
fn overflow() {
    assert_eq!(Op::Add.apply(max(), n("1")), Err(CalcError::Overflow));
    assert_eq!(Op::Sub.apply(min(), n("1")), Err(CalcError::Overflow));
    assert_eq!(Op::Mul.apply(max(), n("2")), Err(CalcError::Overflow));
    assert_eq!(Op::Div.apply(max(), n("0.1")), Err(CalcError::Overflow));
}

#[test]
fn power_with_integer_exponent_is_exact() {
    let cases = [
        ("2", "10", "1024"),
        ("1.5", "2", "2.25"),
        ("2", "3.0", "8"),
        ("-2", "2", "4"),
        ("-2", "3", "-8"),
        ("2", "-2", "0.25"),
        ("-2", "-3", "-0.125"),
        ("5", "0", "1"),
        ("0", "0", "1"),
        ("0", "3", "0"),
        ("2", "95", "39614081257132168796771975168"),
        ("10", "-28", "0.0000000000000000000000000001"),
    ];
    for (a, b, want) in cases {
        assert_eq!(Op::Pow.apply(n(a), n(b)), Ok(n(want)), "{a} ^ {b}");
    }
}

#[test]
fn power_of_small_base_with_negative_integer_exponent_keeps_digits() {
    let cases = [
        ("0.5", "-1", "2"),
        ("0.5", "-90", "1237940039285380274899124224"),
        ("-0.5", "-90", "1237940039285380274899124224"),
        ("-0.5", "-91", "-2475880078570760549798248448"),
        ("0.1", "-28", "10000000000000000000000000000"),
        ("0.0000000000000000000000000001", "-1", "10000000000000000000000000000"),
    ];
    for (a, b, want) in cases {
        assert_eq!(Op::Pow.apply(n(a), n(b)), Ok(n(want)), "{a} ^ {b}");
    }
    assert_eq!(Op::Pow.apply(n("0.5"), n("-97")), Err(CalcError::Overflow));
}

#[test]
fn power_with_decimal_exponent() {
    let cases = [
        ("4", "0.5", "2"),
        ("2", "0.5", "1.4142135623730950488016887242"),
        ("100", "-0.5", "0.1"),
        ("0.0001", "0.5", "0.01"),
        ("1000000", "0.5", "1000"),
        ("0", "0.5", "0"),
    ];
    for (a, b, want) in cases {
        assert_close(Op::Pow.apply(n(a), n(b)), want, &format!("{a} ^ {b}"));
    }
}

#[test]
fn power_of_negative_base_with_odd_denominator() {
    let cases = [
        ("-8", ("1", "3"), "-2"),
        ("-8", ("2", "3"), "4"),
        ("-8", ("5", "3"), "-32"),
        ("-8", ("2", "6"), "-2"),
        ("-8", ("-1", "3"), "-0.5"),
        ("-8", ("-2", "3"), "0.25"),
        ("-32", ("1", "5"), "-2"),
        ("-0.001", ("1", "3"), "-0.1"),
        ("-1000000000", ("1", "3"), "-1000"),
    ];
    for (a, (num, den), want) in cases {
        let b = Op::Div.apply(n(num), n(den)).unwrap();
        assert_close(Op::Pow.apply(n(a), b), want, &format!("{a} ^ ({num}/{den})"));
    }
}

#[test]
fn power_of_negative_base_without_odd_denominator_is_domain_error() {
    for (a, b) in [("-4", "0.5"), ("-4", "-0.5"), ("-4", "0.25"), ("-2", "1.4142135623730950488016887242")] {
        assert_eq!(Op::Pow.apply(n(a), n(b)), Err(CalcError::Domain), "{a} ^ {b}");
    }
}

#[test]
fn zero_to_negative_power() {
    for b in ["-1", "-0.5"] {
        assert_eq!(Op::Pow.apply(n("0"), n(b)), Err(CalcError::DivByZero), "0 ^ {b}");
    }
}

#[test]
fn power_overflow() {
    for (a, b) in [("2", "96"), ("-2", "97"), ("10", "28.9"), ("-1000000000000", "2.6")] {
        assert_eq!(Op::Pow.apply(n(a), n(b)), Err(CalcError::Overflow), "{a} ^ {b}");
    }
}

#[test]
fn negate() {
    for (input, want) in [("3", "-3"), ("-3", "3"), ("0", "0")] {
        assert_eq!(UnaryOp::Neg.apply(n(input)), Ok(n(want)), "-({input})");
    }
}

#[test]
fn absolute_value() {
    let cases = [
        ("3", "3"),
        ("-3", "3"),
        ("-0.5", "0.5"),
        ("0", "0"),
        ("-0.0000000000000000000000000001", "0.0000000000000000000000000001"),
        ("-79228162514264337593543950335", "79228162514264337593543950335"),
    ];
    for (input, want) in cases {
        assert_eq!(UnaryOp::Abs.apply(n(input)), Ok(n(want)), "|{input}|");
    }
}

#[test]
fn common_logarithm() {
    let cases = [
        ("2", "0.3010299956639811952137388947"),
        ("0.5", "-0.3010299956639811952137388947"),
        ("12345", "4.0914910942679510818489967651"),
        ("79228162514264337593543950335", "28.898879583742194740518933894"),
    ];
    for (input, want) in cases {
        assert_close(UnaryOp::Log.apply(n(input)), want, &format!("log {input}"));
    }
}

#[test]
fn common_logarithm_of_power_of_ten_is_exact() {
    for exponent in -28..=28 {
        let exponent = n(&exponent.to_string());
        let power = Op::Pow.apply(n("10"), exponent).unwrap();
        assert_eq!(UnaryOp::Log.apply(power), Ok(exponent), "log {power}");
    }
}

#[test]
fn natural_logarithm() {
    let cases = [
        ("1", "0"),
        ("2", "0.6931471805599453094172321215"),
        ("10", "2.3025850929940456840179914547"),
        ("0.5", "-0.6931471805599453094172321215"),
        ("0.0000000000000000000000000001", "-64.472382603833279152503760732"),
        ("79228162514264337593543950335", "66.542129333754749704054283660"),
    ];
    for (input, want) in cases {
        assert_close(UnaryOp::Ln.apply(n(input)), want, &format!("ln {input}"));
    }
}

#[test]
fn square_root() {
    let cases = [
        ("2", "1.4142135623730950488016887242"),
        ("0.5", "0.7071067811865475244008443621"),
        ("79228162514264337593543950335", "281474976710656"),
    ];
    for (input, want) in cases {
        assert_close(UnaryOp::Sqrt.apply(n(input)), want, &format!("sqrt {input}"));
    }
}

#[test]
fn square_root_of_perfect_square_is_exact() {
    let cases = [
        ("0", "0"),
        ("1", "1"),
        ("144", "12"),
        ("2.25", "1.5"),
        ("0.0001", "0.01"),
        ("0.0000000000000000000000000001", "0.00000000000001"),
        ("79228162514263774643590529025", "281474976710655"),
    ];
    for (input, want) in cases {
        assert_eq!(UnaryOp::Sqrt.apply(n(input)), Ok(n(want)), "sqrt {input}");
    }
}

#[test]
fn square_root_of_negative_zero() {
    let zero = n("0").neg().unwrap();
    assert_eq!(UnaryOp::Sqrt.apply(zero), Ok(n("0")));
}

#[test]
fn logarithms_of_zero() {
    let zero = n("0");
    for input in [zero, zero.neg().unwrap()] {
        assert_eq!(UnaryOp::Ln.apply(input), Err(CalcError::DivByZero));
        assert_eq!(UnaryOp::Log.apply(input), Err(CalcError::DivByZero));
    }
}

#[test]
fn functions_of_negative_number_are_domain_errors() {
    for input in ["-1", "-0.0000000000000000000000000001"] {
        assert_eq!(UnaryOp::Ln.apply(n(input)), Err(CalcError::Domain), "ln {input}");
        assert_eq!(UnaryOp::Log.apply(n(input)), Err(CalcError::Domain), "log {input}");
        assert_eq!(UnaryOp::Sqrt.apply(n(input)), Err(CalcError::Domain), "sqrt {input}");
    }
}

#[test]
fn factorial() {
    let cases = [
        ("0", "1"),
        ("1", "1"),
        ("2", "2"),
        ("3", "6"),
        ("3.0", "6"),
        ("5", "120"),
        ("10", "3628800"),
        ("20", "2432902008176640000"),
        ("27", "10888869450418352160768000000"),
    ];
    for (input, want) in cases {
        assert_eq!(UnaryOp::Factorial.apply(n(input)), Ok(n(want)), "{input}!");
    }
}

#[test]
fn factorial_overflow() {
    for input in ["28", "1000000000000", "79228162514264337593543950335"] {
        assert_eq!(UnaryOp::Factorial.apply(n(input)), Err(CalcError::Overflow), "{input}!");
    }
}

#[test]
fn factorial_of_negative_or_non_integer_is_domain_error() {
    for input in [
        "-1",
        "-3",
        "-3.0",
        "3.5",
        "0.5",
        "-3.5",
        "0.0000000000000000000000000001",
        "27.5",
        "-79228162514264337593543950335",
    ] {
        assert_eq!(UnaryOp::Factorial.apply(n(input)), Err(CalcError::Domain), "({input})!");
    }
}

#[test]
fn factorial_of_negative_zero() {
    let zero = n("0").neg().unwrap();
    assert_eq!(UnaryOp::Factorial.apply(zero), Ok(n("1")));
}

#[test]
fn percent() {
    let cases = [
        ("5", "0.05"),
        ("100", "1"),
        ("250", "2.5"),
        ("0.5", "0.005"),
        ("-5", "-0.05"),
        ("0", "0"),
        ("79228162514264337593543950300", "792281625142643375935439503"),
    ];
    for (input, want) in cases {
        assert_eq!(UnaryOp::Percent.apply(n(input)), Ok(n(want)), "{input}%");
    }
}

#[test]
fn only_named_operators_are_functions() {
    assert!(UnaryOp::Abs.is_function());
    assert!(UnaryOp::Ln.is_function());
    assert!(UnaryOp::Log.is_function());
    assert!(UnaryOp::Sqrt.is_function());
    assert!(!UnaryOp::Neg.is_function());
    assert!(!UnaryOp::Factorial.is_function());
    assert!(!UnaryOp::Percent.is_function());
}

#[test]
fn only_postfix_operators_are_not_prefix() {
    for op in [UnaryOp::Neg, UnaryOp::Abs, UnaryOp::Ln, UnaryOp::Log, UnaryOp::Sqrt] {
        assert!(op.is_prefix(), "{op:?}");
    }
    for op in [UnaryOp::Factorial, UnaryOp::Percent] {
        assert!(!op.is_prefix(), "{op:?}");
    }
}

#[test]
fn precedence_order() {
    assert_eq!(Op::Add.prec(), Op::Sub.prec());
    assert_eq!(Op::Mul.prec(), Op::Div.prec());

    assert_eq!(UnaryOp::Neg.prec(), UnaryOp::Abs.prec());
    assert_eq!(UnaryOp::Neg.prec(), UnaryOp::Ln.prec());
    assert_eq!(UnaryOp::Neg.prec(), UnaryOp::Log.prec());
    assert_eq!(UnaryOp::Neg.prec(), UnaryOp::Sqrt.prec());
    assert_eq!(UnaryOp::Factorial.prec(), UnaryOp::Percent.prec());

    assert!(Prec::Lowest < Op::Add.prec());
    assert!(Op::Add.prec() < Op::Mul.prec());
    assert!(Op::Mul.prec() < UnaryOp::Neg.prec());
    assert!(UnaryOp::Neg.prec() < Op::Pow.prec());
    assert!(Op::Pow.prec() < UnaryOp::Factorial.prec());
}

#[test]
fn associativity() {
    for op in [Op::Add, Op::Sub, Op::Mul, Op::Div] {
        assert_eq!(op.assoc(), Assoc::Left, "{op:?}");
    }
    assert_eq!(Op::Pow.assoc(), Assoc::Right);
}
