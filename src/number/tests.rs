use super::*;

fn n(s: &str) -> ExactNum {
    s.parse().unwrap()
}

#[test]
fn constants() {
    assert_eq!(ExactNum::ZERO, n("0"));
    assert_eq!(ExactNum::ONE, n("1"));
    assert_eq!(ExactNum::PI, n("3.1415926535897932384626433833"));
    assert_eq!(ExactNum::E, n("2.7182818284590452353602874714"));
}

#[test]
fn rejects_invalid_numbers() {
    for s in ["", "abc", "1..2", "1+2"] {
        assert_eq!(s.parse::<ExactNum>(), Err(ParseNumberError), "input: {s:?}");
    }
}

#[test]
fn display_drops_trailing_zeros() {
    for (input, want) in [("1.500", "1.5"), ("100", "100"), ("-2.0", "-2"), ("0.00", "0")] {
        assert_eq!(n(input).to_string(), want, "input: {input:?}");
    }
}

#[test]
fn trailing_zeros_are_equal() {
    assert_eq!(n("1.50"), n("1.5"));
}

#[test]
fn ordering() {
    assert!(n("-1") < n("0"));
    assert!(n("1.09") < n("1.1"));
}

#[test]
fn is_zero() {
    assert!(n("0.00").is_zero());
    assert!(!n("0.01").is_zero());
}

#[test]
fn is_negative() {
    assert!(n("-1").is_negative());
    assert!(!n("1").is_negative());
}

#[test]
fn negative_zero_is_not_negative() {
    let mut zero = Decimal::ZERO;
    zero.set_sign_negative(true);
    assert!(!ExactNum(zero).is_negative());
}

#[test]
fn is_positive() {
    assert!(n("0.01").is_positive());
    assert!(!n("0").is_positive());
    assert!(!n("-1").is_positive());
}

#[test]
fn sign() {
    let cases = [
        ("-79228162514264337593543950335", Sign::Negative),
        ("-0.0000000000000000000000000001", Sign::Negative),
        ("0", Sign::Zero),
        ("0.00", Sign::Zero),
        ("-0.00", Sign::Zero),
        ("0.0000000000000000000000000001", Sign::Positive),
        ("79228162514264337593543950335", Sign::Positive),
    ];
    for (input, want) in cases {
        assert_eq!(n(input).sign(), want, "input: {input:?}");
    }
    assert_eq!(ExactNum::ZERO.neg().unwrap().sign(), Sign::Zero);
}

#[test]
fn sign_of_product() {
    let cases = [
        ("-2", "-3", Sign::Positive),
        ("-2", "0", Sign::Zero),
        ("-2", "3", Sign::Negative),
        ("0", "-3", Sign::Zero),
        ("0", "0", Sign::Zero),
        ("0", "3", Sign::Zero),
        ("2", "-3", Sign::Negative),
        ("2", "0", Sign::Zero),
        ("2", "3", Sign::Positive),
    ];
    for (left, right, want) in cases {
        let (left, right) = (n(left), n(right));
        assert_eq!(left.sign() * right.sign(), want, "{left} * {right}");
        assert_eq!(left.mul(right).unwrap().sign(), want, "{left} * {right}");
    }
}

#[test]
fn is_integer() {
    assert!(n("2.0").is_integer());
    assert!(!n("2.5").is_integer());
}

#[test]
fn gcd() {
    let cases = [
        ("4", "2", "2"),
        ("2", "4", "2"),
        ("12", "18", "6"),
        ("7", "5", "1"),
        ("9", "9", "9"),
        ("4", "0", "4"),
        ("0", "4", "4"),
        ("12.0", "18", "6"),
        ("79228162514264337593543950335", "5", "5"),
    ];
    for (left, right, want) in cases {
        assert_eq!(n(left).gcd(n(right)), Ok(n(want)), "gcd({left}, {right})");
    }
}

#[test]
fn gcd_errors() {
    assert_eq!(n("0").gcd(n("0")), Err(CalcError::DivByZero));
    for (left, right) in [("1.5", "3"), ("3", "1.5"), ("1.5", "0.5")] {
        assert_eq!(n(left).gcd(n(right)), Err(CalcError::Domain), "gcd({left}, {right})");
    }
}

#[test]
fn rem() {
    let cases = [
        ("7", "3", "1"),
        ("3", "7", "3"),
        ("6", "3", "0"),
        ("0", "3", "0"),
        ("79228162514264337593543950335", "10", "5"),
    ];
    for (left, right, want) in cases {
        assert_eq!(n(left).rem(n(right)), Ok(n(want)), "{left} rem {right}");
    }
}

#[test]
fn to_fraction_of_decimals_and_integers() {
    let cases = [
        ("0", (0, 1)),
        ("7", (7, 1)),
        ("-3", (-3, 1)),
        ("0.5", (1, 2)),
        ("0.50", (1, 2)),
        ("0.2", (1, 5)),
        ("-1.25", (-5, 4)),
        ("0.3333", (3333, 10000)),
    ];
    for (input, want) in cases {
        assert_eq!(n(input).to_fraction(), Some(want), "input: {input:?}");
    }
}

#[test]
fn to_fraction_restores_division_cut_at_28_digits() {
    let cases = [
        ((1, 3), (1, 3)),
        ((2, 3), (2, 3)),
        ((2, 6), (1, 3)),
        ((-1, 3), (-1, 3)),
        ((22, 7), (22, 7)),
        ((1, 97), (1, 97)),
    ];
    for ((num, den), want) in cases {
        let quotient = ExactNum(Decimal::from(num) / Decimal::from(den));
        assert_eq!(quotient.to_fraction(), Some(want), "input: {num}/{den}");
    }
}

#[test]
fn to_fraction_gives_up_beyond_i32() {
    for input in ["3000000000", "0.00000000001", "1.4142135623730950488016887242"] {
        assert_eq!(n(input).to_fraction(), None, "input: {input:?}");
    }
}

#[test]
fn limit_digits_counts_integer_and_decimal_digits() {
    let cases = [
        ("123.456", 5, "123.46"),
        ("-123.456", 5, "-123.46"),
        ("9.996", 3, "10"),
    ];
    for (input, max_digits, want) in cases {
        assert_eq!(n(input).limit_digits(max_digits), n(want), "input: {input:?}, max digits: {max_digits}");
    }
}

#[test]
fn limit_digits_does_not_count_zero_before_point() {
    let cases = [
        ("0.123456", 3, "0.123"),
        ("0.00123", 3, "0.001"),
        ("0.0001", 3, "0"),
    ];
    for (input, max_digits, want) in cases {
        assert_eq!(n(input).limit_digits(max_digits), n(want), "input: {input:?}, max digits: {max_digits}");
    }
}

#[test]
fn limit_digits_keeps_numbers_within_limit() {
    for (input, max_digits) in [("1.25", 24), ("1.25", u32::MAX), ("0", 0)] {
        assert_eq!(n(input).limit_digits(max_digits), n(input), "input: {input:?}, max digits: {max_digits}");
    }
}

#[test]
fn limit_digits_keeps_integers() {
    for input in ["12345", "-12345", "79228162514264337593543950335"] {
        for max_digits in [0, 3, 24] {
            assert_eq!(n(input).limit_digits(max_digits), n(input), "input: {input:?}, max digits: {max_digits}");
        }
    }
    assert_eq!(n("12345.678").limit_digits(3), n("12346"));
}

#[test]
fn limit_digits_removes_calculation_error() {
    let cases = [
        ("0.9999999999999999999999999999", "1"),
        ("2.0000000000000000000000000003", "2"),
        ("99999.99999999999999999999999", "100000"),
        ("-0.0000000000000000000000000001", "0"),
    ];
    for (input, want) in cases {
        assert_eq!(n(input).limit_digits(24), n(want), "input: {input:?}");
    }
}

#[test]
fn round_to_decimal_places() {
    let cases = [
        ("2.5", 0, ["2", "3", "2", "3"]),
        ("-2.5", 0, ["-2", "-3", "-2", "-3"]),
        ("3.5", 0, ["4", "4", "3", "4"]),
        ("1.234", 2, ["1.23", "1.23", "1.23", "1.24"]),
        ("-1.234", 2, ["-1.23", "-1.23", "-1.23", "-1.24"]),
        ("1.236", 2, ["1.24", "1.24", "1.23", "1.24"]),
    ];
    for (input, dp, [half_even, half_up, down, up]) in cases {
        let x = n(input);
        assert_eq!(x.round(dp, Rounding::HalfEven), n(half_even), "HalfEven: {input:?}");
        assert_eq!(x.round(dp, Rounding::HalfUp), n(half_up), "HalfUp: {input:?}");
        assert_eq!(x.round(dp, Rounding::Down), n(down), "Down: {input:?}");
        assert_eq!(x.round(dp, Rounding::Up), n(up), "Up: {input:?}");
    }
}

#[test]
fn round_keeps_numbers_within_places() {
    for rounding in [Rounding::HalfEven, Rounding::HalfUp, Rounding::Down, Rounding::Up] {
        assert_eq!(n("1.5").round(2, rounding), n("1.5"));
    }
}
