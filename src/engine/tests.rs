use super::*;
use crate::errors::{SyntaxError, TokenizerError};
use crate::number::Rounding;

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

fn tvm(rate: &str, nper: &str, pv: &str, pmt: &str, fv: &str) -> Tvm {
    let number = |src: &str| src.parse().unwrap();
    Tvm {
        rate: number(rate),
        nper: number(nper),
        pv: number(pv),
        pmt: number(pmt),
        fv: number(fv),
        timing: PaymentTiming::End,
    }
}

fn beginning(mut tvm: Tvm) -> Tvm {
    tvm.timing = PaymentTiming::Beginning;
    tvm
}

fn check_tvm(cases: &[(Result<ExactNum, CalcError>, &str)]) {
    for (got, want) in cases {
        assert_eq!(*got, Ok(want.parse().unwrap()), "want: {want}");
    }
}

#[test]
fn present_value() {
    let calc = FinCalc::default();
    check_tvm(&[
        (calc.pv(&tvm("0.05", "12", "0", "100", "0")), "-886.325163644880953544586"),
        (calc.pv(&beginning(tvm("0.05", "12", "0", "100", "0"))), "-930.641421827125001221815"),
        (calc.pv(&tvm("0.05", "12", "0", "0", "1000")), "-556.837418177559523227707"),
        (calc.pv(&tvm("0.05", "12", "0", "100", "1000")), "-1443.16258182244047677229"),
    ]);
}

#[test]
fn future_value() {
    let calc = FinCalc::default();
    check_tvm(&[
        (calc.fv(&tvm("0.05", "12", "0", "100", "0")), "-1591.71265204425830078125"),
        (calc.fv(&beginning(tvm("0.05", "12", "0", "100", "0"))), "-1671.29828464647121582031"),
        (calc.fv(&tvm("0.05", "12", "1000", "0", "0")), "-1795.85632602212915039062"),
        (calc.fv(&tvm("0.05", "12", "-1000", "100", "0")), "204.143673977870849609375"),
    ]);
}

#[test]
fn payment() {
    let calc = FinCalc::default();
    check_tvm(&[
        (calc.pmt(&tvm("0.0035", "360", "300000000", "0", "0")), "-1467051.52114057858716543"),
        (calc.pmt(&beginning(tvm("0.0035", "360", "300000000", "0", "0"))), "-1461934.74951726814864517"),
        (calc.pmt(&tvm("0.05", "12", "0", "0", "1000")), "-62.8254100208153991016925"),
    ]);
}

#[test]
fn number_of_periods() {
    let calc = FinCalc::default();
    check_tvm(&[
        (calc.nper(&tvm("0.05", "0", "1000", "-100", "0")), "14.2066990828904741303202"),
        (calc.nper(&beginning(tvm("0.05", "0", "1000", "-100", "0"))), "13.2532278981380653398751"),
        (calc.nper(&tvm("0.05", "0", "-1000", "0", "2000")), "14.2066990828904741303202"),
        (calc.nper(&tvm("0.05", "0", "1000", "-70", "-1000")), "0"),
    ]);
}

#[test]
fn zero_rate() {
    let calc = FinCalc::default();
    check_tvm(&[
        (calc.pv(&tvm("0", "12", "0", "100", "1000")), "-2200"),
        (calc.fv(&tvm("0", "12", "1000", "100", "0")), "-2200"),
        (calc.pmt(&tvm("0", "12", "1000", "0", "200")), "-100"),
        (calc.nper(&tvm("0", "0", "1000", "-100", "200")), "12"),
        (calc.pv(&beginning(tvm("0", "12", "0", "100", "1000"))), "-2200"),
        (calc.pmt(&beginning(tvm("0", "12", "1000", "0", "200"))), "-100"),
    ]);
}

#[test]
fn negative_rate() {
    let calc = FinCalc::default();
    check_tvm(&[
        (calc.pv(&tvm("-0.02", "12", "0", "100", "0")), "-1371.72606211688377237107"),
        (calc.fv(&tvm("-0.02", "12", "0", "100", "0")), "-1076.41638132599983306752"),
        (calc.pmt(&tvm("-0.02", "12", "1000", "0", "0")), "-72.9008529922347376769448"),
    ]);
}

#[test]
fn zero_negative_and_fractional_periods() {
    let calc = FinCalc::default();
    check_tvm(&[
        (calc.pv(&tvm("0.05", "0", "0", "100", "1000")), "-1000"),
        (calc.fv(&tvm("0.05", "0", "1000", "100", "0")), "-1000"),
        (calc.pv(&tvm("0.05", "-3", "0", "100", "0")), "315.25"),
        (calc.pv(&tvm("0.05", "2.5", "0", "100", "0")), "-229.659731612638223393407"),
        (calc.fv(&tvm("0.05", "2.5", "0", "100", "0")), "-259.452643894091443500239"),
        (calc.pmt(&tvm("0.05", "2.5", "1000", "0", "0")), "-435.42679118282562227621"),
    ]);
}

#[test]
fn tvm_functions_agree() {
    let calc = FinCalc::default();
    let round = |number: Result<ExactNum, CalcError>| number.unwrap().round(10, Rounding::HalfEven);

    for timing in [PaymentTiming::End, PaymentTiming::Beginning] {
        let mut tvm = Tvm { timing, ..tvm("0.0125", "48", "0", "-250", "-5000") };
        let (nper, pmt, fv) = (tvm.nper, tvm.pmt, tvm.fv);
        tvm.pv = calc.pv(&tvm).unwrap();

        assert_eq!(round(calc.fv(&tvm)), fv);
        assert_eq!(round(calc.pmt(&tvm)), pmt);
        assert_eq!(round(calc.nper(&tvm)), nper);
    }
}

#[test]
fn max_digits_applies_to_tvm_functions() {
    let calc = FinCalc::new(Config { max_digits: Some(6) });
    check_tvm(&[
        (calc.pv(&tvm("0.05", "12", "0", "100", "0")), "-886.325"),
        (calc.fv(&tvm("0.05", "12", "0", "100", "0")), "-1591.71"),
        (calc.pmt(&tvm("0.05", "12", "0", "0", "1000")), "-62.8254"),
        (calc.nper(&tvm("0.05", "0", "1000", "-100", "0")), "14.2067"),
        (calc.pv(&tvm("0", "3", "0", "33.33333333", "0")), "-100"),
        (calc.fv(&tvm("0", "3", "0", "33.33333333", "0")), "-100"),
        (calc.pmt(&tvm("0", "3", "100", "0", "0")), "-33.3333"),
        (calc.nper(&tvm("0", "0", "100", "-3", "0")), "33.3333"),
    ]);
}

#[test]
fn payment_without_periods_is_div_by_zero() {
    let calc = FinCalc::default();
    for rate in ["0", "0.05"] {
        assert_eq!(calc.pmt(&tvm(rate, "0", "1000", "0", "0")), Err(CalcError::DivByZero), "rate: {rate}");
    }
}

#[test]
fn number_of_periods_without_answer() {
    let calc = FinCalc::default();
    let cases = [
        (tvm("0.01", "0", "1000", "-10", "0"), CalcError::DivByZero),
        (beginning(tvm("0.25", "0", "1000", "-200", "0")), CalcError::DivByZero),
        (tvm("0", "0", "1000", "0", "0"), CalcError::DivByZero),
        (tvm("0.01", "0", "1000", "-5", "0"), CalcError::Domain),
        (tvm("0.05", "0", "1000", "0", "2000"), CalcError::Domain),
    ];
    for (tvm, want) in cases {
        assert_eq!(calc.nper(&tvm), Err(want), "rate: {}, pmt: {}", tvm.rate, tvm.pmt);
    }
}

#[test]
fn rate_of_minus_100_percent_or_less() {
    let calc = FinCalc::default();
    assert_eq!(calc.pv(&tvm("-1", "12", "0", "100", "0")), Err(CalcError::DivByZero));
    assert_eq!(calc.nper(&tvm("-1", "0", "1000", "-100", "0")), Err(CalcError::DivByZero));

    let tvm = tvm("-1.5", "0.5", "1000", "100", "1000");
    assert_eq!(calc.pv(&tvm), Err(CalcError::Domain));
    assert_eq!(calc.fv(&tvm), Err(CalcError::Domain));
    assert_eq!(calc.pmt(&tvm), Err(CalcError::Domain));
}
