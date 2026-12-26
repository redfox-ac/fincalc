use super::*;
use crate::errors::{SyntaxError, TokenizerError};

fn evaluate(src: &str) -> Result<ExactNum, CalcError> {
    FinCalc::new(Config::default()).evaluate(src)
}

fn check(cases: &[(&str, &str)]) {
    for (src, want) in cases {
        assert_eq!(evaluate(src), Ok(want.parse().unwrap()), "input: {src:?}");
    }
}

fn check_error(sources: &[&str], want: CalcError) {
    for src in sources {
        assert_eq!(evaluate(src), Err(want), "input: {src:?}");
    }
}

#[test]
fn basic_operations() {
    check(&[
        ("7", "7"),
        ("1+2", "3"),
        ("1-3", "-2"),
        ("1.5*4", "6"),
        ("1/4", "0.25"),
    ]);
}

#[test]
fn precedence_and_parentheses() {
    check(&[
        ("1+2*3", "7"),
        ("(1+2)*3", "9"),
        ("1-2-3", "-4"),
        ("1-(2-3)", "2"),
        ("8/4/2", "1"),
        ("2*(3+4)-10/5", "12"),
    ]);
}

#[test]
fn negative_sign() {
    check(&[("-3", "-3"), ("--3", "3"), ("2*-3", "-6"), ("-(1+2)", "-3")]);
}

#[test]
fn accepts_str_and_string() {
    let calculator = FinCalc::new(Config::default());
    let want = Ok("3".parse().unwrap());
    let owned = String::from("1+2");

    assert_eq!(calculator.evaluate("1+2"), want);
    assert_eq!(calculator.evaluate(format!("{}+{}", 1, 2)), want);
    assert_eq!(calculator.evaluate(&owned), want);
    assert_eq!(calculator.evaluate(owned.as_str()), want);
    assert_eq!(calculator.evaluate(owned), want);
}

#[test]
fn whitespace_is_ignored() {
    check(&[(" 1 + 2 * 3 ", "7")]);
}

#[test]
fn decimals_are_exact() {
    check(&[("0.1+0.2", "0.3"), ("0.1*3-0.3", "0")]);
}

#[test]
fn endless_decimals_keep_24_digits() {
    check(&[
        ("1/3", "0.333333333333333333333333"),
        ("100000/3", "33333.3333333333333333333"),
        ("1/3*3", "1"),
        ("100000.5/3*3", "100000.5"),
    ]);
}

#[test]
fn max_digits_can_be_changed() {
    let cases = [
        (None, "1/3", "0.3333333333333333333333333333"),
        (None, "1/3*3", "0.9999999999999999999999999999"),
        (Some(3), "2/3", "0.667"),
        (Some(3), "12345", "12345"),
    ];
    for (max_digits, src, want) in cases {
        let got = FinCalc::new(Config { max_digits }).evaluate(src);
        assert_eq!(got, Ok(want.parse().unwrap()), "input: {src:?}, max digits: {max_digits:?}");
    }
}

#[test]
fn max_digits_applies_only_to_final_result() {
    let calculator = FinCalc::new(Config { max_digits: Some(3) });
    assert_eq!(calculator.evaluate("1/3*3000"), Ok("1000".parse().unwrap()));
}

#[test]
fn power() {
    check(&[
        ("2^10", "1024"),
        ("2^-1", "0.5"),
        ("0.5^-90", "1237940039285380274899124224"),
        ("2*3^2", "18"),
        ("2^3^2", "512"),
        ("-2^2", "-4"),
        ("(-2)^2", "4"),
        ("(-2)^3", "-8"),
    ]);
}

#[test]
fn power_with_fraction_exponent_is_cleaned_up() {
    check(&[
        ("4^0.5", "2"),
        ("27^(1/3)", "3"),
        ("(-8)^(1/3)", "-2"),
        ("(-8)^(2/3)", "4"),
        ("(-8)^(-1/3)", "-0.5"),
    ]);
}

#[test]
fn power_errors() {
    check_error(&["0^-1", "0^(1-2)"], CalcError::DivByZero);
    check_error(&["(-4)^0.5", "(-4)^(2/4)"], CalcError::Domain);
}

#[test]
fn power_too_large_or_too_close_to_zero_is_overflow() {
    check_error(&["2^100", "2^-100"], CalcError::Overflow);
}

#[test]
fn functions() {
    check(&[
        ("sqrt(16)", "4"),
        ("sqrt 9*4", "12"),
        ("sqrt(sqrt(16))", "2"),
        ("-sqrt(4)", "-2"),
        ("2^sqrt(4)", "4"),
        ("sqrt(3^2+4^2)", "5"),
        ("ln(1)", "0"),
        ("ln(2)", "0.693147180559945309417232"),
    ]);
}

#[test]
fn power_of_function_depends_on_parentheses() {
    check(&[("sqrt(4)^2", "4"), ("sqrt 4^2", "4"), ("sqrt(4)^3", "8"), ("-sqrt(9)^2", "-9")]);
    assert_eq!(evaluate("ln(2)^2"), evaluate("(ln 2)^2"));
    assert_eq!(evaluate("ln 2^2"), evaluate("ln(2^2)"));
    assert_ne!(evaluate("ln(2)^2"), evaluate("ln 2^2"));
}

#[test]
fn function_results_are_cleaned_up() {
    check(&[
        ("sqrt(2)^2", "2"),
        ("sqrt(2)^2-2", "0"),
        ("ln(8)/ln(2)", "3"),
        ("2^0.5-sqrt(2)", "0"),
    ]);
}

#[test]
fn function_errors() {
    check_error(&["ln(0)", "ln 0", "ln(1-1)"], CalcError::DivByZero);
    check_error(&["sqrt(-4)", "sqrt -4", "ln(-1)", "ln(1-2)"], CalcError::Domain);
}

#[test]
fn long_and_deep_expressions_do_not_overflow_stack() {
    let count = 100_000;
    check(&[
        (&format!("1{}", "+1".repeat(count)), "100001"),
        (&format!("{}1{}", "(".repeat(count), ")".repeat(count)), "1"),
        (&format!("{}1", "-".repeat(count)), "1"),
        (&format!("{}1", "1^".repeat(count)), "1"),
        (&format!("{}1", "sqrt ".repeat(count)), "1"),
        (&format!("{}1{}", "sqrt(".repeat(count), ")".repeat(count)), "1"),
    ]);
}

#[test]
fn tokenizer_errors() {
    check_error(&["1+1..2"], CalcError::Tokenizer(TokenizerError::InvalidNumber { pos: 2 }));
}

#[test]
fn syntax_errors() {
    check_error(&["", "1+"], CalcError::Syntax(SyntaxError::UnexpectedEnd));
    check_error(&["(1+2"], CalcError::Syntax(SyntaxError::UnclosedParen));
    check_error(&["1 2", "1 $ 2"], CalcError::Syntax(SyntaxError::UnexpectedToken));
}

#[test]
fn calculation_errors() {
    check_error(&["1/0", "1/(2-2)"], CalcError::DivByZero);
    check_error(&["79228162514264337593543950335+1"], CalcError::Overflow);
}

#[test]
fn nested_calculation_errors() {
    check_error(&["1+2*(3/0)", "-(1/0)"], CalcError::DivByZero);
}

#[test]
fn earlier_stage_error_comes_first() {
    check_error(&["1/0+"], CalcError::Syntax(SyntaxError::UnexpectedEnd));
    check_error(&["(1..2"], CalcError::Tokenizer(TokenizerError::InvalidNumber { pos: 1 }));
}

#[test]
fn error_messages() {
    let cases = [
        ("2^100", "result out of range"),
        ("1/0", "division by zero"),
        ("(-4)^0.5", "input outside the function's domain"),
        ("1..2", "invalid number at 0"),
        ("1 2", "unexpected token"),
        ("1+", "unexpected end of expression"),
        ("(1", "unclosed parenthesis"),
    ];
    for (src, want) in cases {
        assert_eq!(evaluate(src).unwrap_err().to_string(), want, "input: {src:?}");
    }
}

#[test]
fn calculator_is_reusable() {
    let calculator = FinCalc::new(Config::default());
    assert!(calculator.evaluate("1/0").is_err());
    assert_eq!(calculator.evaluate("1+1"), Ok("2".parse().unwrap()));
    assert_eq!(calculator.evaluate("1+1"), Ok("2".parse().unwrap()));
}
