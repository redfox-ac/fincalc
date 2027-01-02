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
        (None, "pi", "3.1415926535897932384626433833"),
        (Some(3), "pi", "3.14"),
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
fn common_logarithm() {
    check(&[
        ("log 1000", "3"),
        ("log(0.001)", "-3"),
        ("log 2", "0.301029995663981195213739"),
        ("log 10^5", "5"),
        ("log(10)^2", "1"),
        ("log(100)^3", "8"),
        ("log(1000)!", "6"),
        ("log(1000)%", "0.03"),
        ("10^log(2)", "2"),
    ]);
    check_error(&["log 0", "log(1-1)"], CalcError::DivByZero);
    check_error(&["log -1", "log(-10)"], CalcError::Domain);
}

#[test]
fn absolute_value() {
    for src in ["|-3|", "|3|", "abs -3", "abs(-3)", "abs(3)", "abs|-3|", "|(1-4)|", "(|1-4|)"] {
        assert_eq!(evaluate(src), Ok("3".parse().unwrap()), "input: {src:?}");
    }
    check(&[
        ("|0|", "0"),
        ("-|-3|", "-3"),
        ("2-|1-4|*2", "-4"),
        ("||-1|-2|", "1"),
        ("|-1|-|-2|", "-1"),
        ("abs(abs(-2)-5)", "3"),
    ]);
}

#[test]
fn power_and_postfix_operators_after_absolute_value() {
    check(&[
        ("|1-4|^3", "27"),
        ("abs(-3)^3", "27"),
        ("abs -3^3", "27"),
        ("|-3|!", "6"),
        ("abs(-3)!", "6"),
        ("|-3|%", "0.03"),
        ("abs(-3)%", "0.03"),
        ("2^|-3|", "8"),
    ]);
}

#[test]
fn function_of_absolute_value() {
    check(&[
        ("ln|-3|", "1.09861228866810969139525"),
        ("ln|0.5|", "-0.693147180559945309417232"),
        ("ln|-3|^2", "1.20694896081258197784378"),
        ("log|-100|", "2"),
        ("log|0.01|", "-2"),
        ("sqrt|-16|", "4"),
    ]);
    check_error(&["ln|0|", "log|1-1|"], CalcError::DivByZero);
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
fn constants() {
    check(&[
        ("pi", "3.14159265358979323846264"),
        ("e", "2.71828182845904523536029"),
        ("(e)", "2.71828182845904523536029"),
        ("-e", "-2.71828182845904523536029"),
        ("ln e", "1"),
        ("ln(e)", "1"),
        ("pi-1", "2.14159265358979323846264"),
        ("pi-5+1", "-0.858407346410206761537357"),
        ("2*pi", "6.28318530717958647692529"),
        ("2^pi", "8.82497782707628762385643"),
        ("e^-1", "0.367879441171442321595524"),
        ("e^2", "7.38905609893065022723043"),
        ("ln(e^2)", "2"),
        ("sqrt(pi^2)-pi", "0"),
        ("PI-pi", "0"),
        ("E-e", "0"),
    ]);
}

#[test]
fn factorial() {
    check(&[
        ("0!", "1"),
        ("5!", "120"),
        ("(1+2)!", "6"),
        ("3!!", "720"),
        ("-3!", "-6"),
        ("2*3!", "12"),
        ("2^3!", "64"),
        ("3!^2", "36"),
        ("5!/3!", "20"),
        ("1/3!", "0.166666666666666666666667"),
        ("sqrt(9)!", "6"),
        ("ln 3!", "1.79175946922805500081248"),
        ("27!", "10888869450418352160768000000"),
    ]);
    check_error(&["28!"], CalcError::Overflow);
}

#[test]
fn factorial_of_negative_or_non_integer_is_domain_error() {
    check_error(&["(-3)!", "(1-4)!", "3.5!", "(-3.5)!", "(1/2)!", "pi!", "ln(3)!", "50%!"], CalcError::Domain);
}

#[test]
fn modulo() {
    check(&[
        ("7 MOD 3", "1"),
        ("7 mod 3", "1"),
        ("7MOD3", "1"),
        ("5.5 MOD 2", "1.5"),
        ("1+7 MOD 3", "2"),
        ("2*7 MOD 3", "2"),
        ("7 MOD 3*2", "2"),
        ("17 MOD 10 MOD 4", "3"),
        ("2^10 MOD 1000", "24"),
        ("7 MOD 2^2", "3"),
        ("5C2 MOD 3", "1"),
        ("-(7 MOD 3)", "-1"),
    ]);
}

#[test]
fn modulo_is_never_negative() {
    check(&[
        ("-7 MOD 3", "2"),
        ("(-7) MOD 3", "2"),
        ("7 MOD -3", "1"),
        ("-7 MOD -3", "2"),
        ("(1-3) MOD 12", "10"),
        ("-5.5 MOD 2", "0.5"),
        ("-6 MOD 3", "0"),
    ]);
}

#[test]
fn remainder() {
    check(&[
        ("7 REM 3", "1"),
        ("7 rem 3", "1"),
        ("-7 REM 3", "-1"),
        ("7 REM -3", "1"),
        ("-7 REM -3", "-1"),
        ("5.5 REM 2", "1.5"),
        ("1+7 REM 3", "2"),
        ("17 REM 10 REM 4", "3"),
    ]);
}

#[test]
fn modulo_by_zero_is_div_by_zero() {
    check_error(&["5 MOD 0", "0 MOD 0", "-5 MOD 0", "5 MOD (2-2)", "1+2*(3 MOD 0)"], CalcError::DivByZero);
}

#[test]
fn combinations_and_permutations() {
    check(&[
        ("5C2", "10"),
        ("5P2", "20"),
        ("5 C 2", "10"),
        ("5C0", "1"),
        ("5P0", "1"),
        ("5C5", "1"),
        ("5P5", "120"),
        ("2C5", "0"),
        ("2P5", "0"),
        ("45C6", "8145060"),
        ("1000000C3", "166666166667000000"),
        ("95C47", "3217533506933149454210801550"),
        ("96C48", "6435067013866298908421603100"),
    ]);
    check_error(&["100C50", "28P28", "1000000P1000000"], CalcError::Overflow);
}

#[test]
fn combinations_and_permutations_in_expressions() {
    check(&[
        ("5C2C3", "120"),
        ("2*5C2", "20"),
        ("2*5P2", "40"),
        ("-5C2", "-10"),
        ("-5P2", "-20"),
        ("5C2^2", "5"),
        ("5P2^2", "120"),
        ("2^5C2", "496"),
        ("(5C2)^2", "100"),
        ("5C2!", "10"),
        ("3!P2", "30"),
        ("5P3/3!", "10"),
        ("(1+4)C(3-1)", "10"),
        ("|-5|C2", "10"),
        ("log 5C2", "1"),
        ("5C2*0.5^2*0.5^3", "0.3125"),
        ("2^5P2", "992"),
        ("500%C2", "10"),
        ("5C200%", "10"),
        ("sqrt(25)P2", "20"),
        ("6C3/52C5", "0.000007695385846646350848"),
        ("1-3C1*5P2", "-59"),
        ("(-5C2)^2", "100"),
    ]);
}

#[test]
fn combinations_and_permutations_are_exact_without_max_digits() {
    let calc = FinCalc::new(Config { max_digits: None });
    let cases = [
        ("6C2", "15"),
        ("6C3", "20"),
        ("52C5", "2598960"),
        ("1000000C3", "166666166667000000"),
        ("95C47", "3217533506933149454210801550"),
        ("99C49", "50445672272782096667406248628"),
        ("27P27", "10888869450418352160768000000"),
    ];
    for (src, want) in cases {
        assert_eq!(calc.evaluate(src), Ok(want.parse().unwrap()), "input: {src:?}");
    }
}

#[test]
fn combinations_and_permutations_of_negative_or_non_integer_are_domain_errors() {
    check_error(
        &[
            "(-5)C2", "(-5)P2", "5C-2", "5P-2", "5C(-2)", "5P(-2)", "(-2)C(-5)", "(-2)P(-5)", "5.5C2", "5.5P2", "5C2.5",
            "5P2.5", "2.5C5", "2.5P5", "5C2%", "ln(5)C2", "1+2*5C2.5", "0*(-5)P2",
        ],
        CalcError::Domain,
    );
}

#[test]
fn percent() {
    check(&[
        ("5%", "0.05"),
        ("5%+3%", "0.08"),
        ("200+10%", "200.1"),
        ("200*10%", "20"),
        ("200*(1+10%)", "220"),
        ("1000*(1+5%)^3", "1157.625"),
        ("6%/12", "0.005"),
        ("-50%", "-0.5"),
        ("50%^2", "0.25"),
        ("4^50%", "2"),
        ("(1+2)%", "0.03"),
        ("(-3)%", "-0.03"),
        ("50%%", "0.005"),
        ("3!%", "0.06"),
        ("300%!", "6"),
        ("ln 50%", "-0.693147180559945309417232"),
        ("ln(50)%", "0.039120230054281460586188"),
    ]);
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
        (&format!("1{}", "!".repeat(count)), "1"),
        (&format!("0{}", "%".repeat(count)), "0"),
        (&format!("1{}", " MOD 2".repeat(count)), "1"),
        (&format!("1{}", "C1".repeat(count)), "1"),
        (&format!("1{}", "P1".repeat(count)), "1"),
        (&format!("{}1{}", "sqrt(".repeat(count), ")".repeat(count)), "1"),
        (&format!("{}1{}", "|".repeat(count), "|".repeat(count)), "1"),
    ]);
}

#[test]
fn tokenizer_errors() {
    check_error(&["1+1..2"], CalcError::Tokenizer(TokenizerError::InvalidNumber { pos: 2 }));
}

#[test]
fn syntax_errors() {
    check_error(&["", "1+"], CalcError::Syntax(SyntaxError::UnexpectedEnd));
    check_error(&["(1+2"], CalcError::Syntax(SyntaxError::UnclosedParen { pos: 0 }));
    check_error(&["1 2", "1 $ 2"], CalcError::Syntax(SyntaxError::UnexpectedToken { pos: 2 }));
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
fn error_closest_to_start_comes_first() {
    check_error(&["1 2+3..4"], CalcError::Syntax(SyntaxError::UnexpectedToken { pos: 2 }));
    check_error(&["1..2+3 4"], CalcError::Tokenizer(TokenizerError::InvalidNumber { pos: 0 }));
}

#[test]
fn error_messages() {
    let cases = [
        ("2^100", "result out of range"),
        ("1/0", "division by zero"),
        ("(-4)^0.5", "input outside the function's domain"),
        ("1..2", "invalid number at 0"),
        ("1 2", "unexpected token at 2"),
        ("1+", "unexpected end of expression"),
        ("(1", "unclosed parenthesis at 0"),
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

fn check_rate(cases: &[(Tvm, &str)]) {
    let calc = FinCalc::default();
    for (tvm, want) in cases {
        let got = calc.rate(tvm).map(|rate| rate.round(20, Rounding::HalfEven));
        assert_eq!(got, Ok(want.parse().unwrap()), "{tvm:?}");
    }
}

#[test]
fn rate_of_loans_and_savings() {
    check_rate(&[
        (tvm("0", "360", "300000000", "-1467051.52114057858716543", "0"), "0.0035"),
        (beginning(tvm("0", "360", "300000000", "-1461934.74951726814864517", "0")), "0.0035"),
        (tvm("0", "12", "1000", "-100", "0"), "0.02922854076913369453"),
        (beginning(tvm("0", "12", "1000", "-100", "0")), "0.03503153036227694271"),
        (tvm("0", "12", "-1000", "0", "2000"), "0.05946309435929526456"),
        (tvm("0", "12", "0", "-100", "1500"), "0.03970030215216243856"),
        (beginning(tvm("0", "12", "0", "-100", "1500")), "0.03387493073073942972"),
        (tvm("0", "60", "-1000", "-50", "5000"), "0.00584727351458603587"),
    ]);
}

#[test]
fn rate_below_zero() {
    check_rate(&[
        (tvm("0", "12", "1000", "-80", "0"), "-0.00622510674178657382"),
        (beginning(tvm("0", "12", "1000", "-80", "0")), "-0.00733640222258252311"),
        (tvm("0", "12", "-1000", "0", "600"), "-0.04167547137285203820"),
    ]);
}

#[test]
fn rate_with_fractional_and_negative_periods() {
    check_rate(&[
        (tvm("0", "0.5", "1000", "0", "-1100"), "0.21"),
        (tvm("0", "0.5", "1000", "-2050", "0"), "0.03342491118968988915"),
        (beginning(tvm("0", "0.5", "1000", "-2050", "0")), "-0.09297052154195011338"),
        (tvm("0", "2.5", "1000", "-500", "0"), "0.13838234716734383359"),
        (tvm("0", "-2", "1000", "0", "-640"), "0.25"),
        (tvm("0", "-3", "1000", "300", "0"), "0.10727512683215916596"),
        (beginning(tvm("0", "-3", "1000", "300", "0")), "0.05361359270077126213"),
    ]);
}

#[test]
fn rate_of_zero() {
    let cases = [
        ("12", "1200", "-100", "0"),
        ("12", "1000", "-100", "200"),
        ("0", "1000", "0", "-1000"),
        ("0", "0", "0", "0"),
        ("12", "0", "0", "0"),
    ];
    for (nper, pv, pmt, fv) in cases {
        check_rate(&[
            (tvm("0", nper, pv, pmt, fv), "0"),
            (beginning(tvm("0", nper, pv, pmt, fv)), "0"),
        ]);
    }
}

#[test]
fn rate_of_zero_survives_rounded_payment() {
    let calc = FinCalc::default();
    for timing in [PaymentTiming::End, PaymentTiming::Beginning] {
        let mut tvm = Tvm { timing, ..Tvm::default() };
        for (nper, pv, fv) in [("360", "1000", "700"), ("12", "1000", "-37.5"), ("120", "-1000", "-37.5"), ("60.5", "0", "700")] {
            tvm.nper = nper.parse().unwrap();
            tvm.pv = pv.parse().unwrap();
            tvm.fv = fv.parse().unwrap();
            tvm.pmt = calc.pmt(&tvm).unwrap();

            let rate = calc.rate(&tvm).map(|rate| rate.round(20, Rounding::HalfEven));
            assert_eq!(rate, Ok(ExactNum::ZERO), "{tvm:?}");
        }
    }
}

#[test]
fn rate_close_to_zero() {
    check_rate(&[
        (tvm("0", "10", "1000", "0", "-1000.00001"), "0.0000000009999999955"),
        (tvm("0", "10", "1000", "0", "-1000.0000001"), "0.00000000001"),
        (tvm("0", "10", "1000", "0", "-1000.000000001"), "0.0000000000001"),
        (tvm("0", "12", "1000", "-83.3333333334", "0"), "0.00000000000012307692"),
        (beginning(tvm("0", "12", "1000", "-83.3333333334", "0")), "0.00000000000014545455"),
        (tvm("0", "1000000", "900250017304.610957247381", "-1300000", "400000000000"), "-0.000000001"),
    ]);
}

#[test]
fn rate_closest_to_zero_is_chosen() {
    check_rate(&[
        (tvm("0", "10", "1000", "-500", "3000"), "-0.09028201420275968255"),
        (tvm("0", "8", "100", "-60", "500"), "0.13044597054301810649"),
        (beginning(tvm("0", "8", "100", "-60", "500")), "0.07762338545962082137"),
    ]);
}

#[test]
fn rate_without_answer_is_domain() {
    let calc = FinCalc::default();
    let cases = [
        ("12", "1000", "100", "0"),
        ("12", "-1000", "-100", "0"),
        ("12", "1000", "0", "500"),
        ("12", "1000", "0", "0"),
        ("0", "1000", "-10", "0"),
    ];
    for (nper, pv, pmt, fv) in cases {
        let tvm = tvm("0", nper, pv, pmt, fv);
        assert_eq!(calc.rate(&tvm), Err(CalcError::Domain), "{tvm:?}");
        let tvm = beginning(tvm);
        assert_eq!(calc.rate(&tvm), Err(CalcError::Domain), "{tvm:?}");
    }
}

#[test]
fn rate_agrees_with_other_functions() {
    let calc = FinCalc::default();
    let cases = [("48", "-250", "-5000"), ("48", "250", "5000"), ("48", "250", "0"), ("12.5", "0", "5000")];

    for rate in ["-0.03", "0.0001", "0.0125", "0.3"] {
        for (nper, pmt, fv) in cases {
            for timing in [PaymentTiming::End, PaymentTiming::Beginning] {
                let mut tvm = Tvm { timing, ..tvm(rate, nper, "0", pmt, fv) };
                tvm.pv = calc.pv(&tvm).unwrap();

                let got = calc.rate(&tvm).unwrap().round(15, Rounding::HalfEven);
                assert_eq!(got, tvm.rate, "{tvm:?}");
            }
        }
    }
}

#[test]
fn max_digits_applies_to_rate() {
    let calc = FinCalc::new(Config { max_digits: Some(6) });
    check_tvm(&[
        (calc.rate(&tvm("0", "12", "1000", "-100", "0")), "0.029229"),
        (calc.rate(&tvm("0", "10", "1000", "0", "-1000.00001")), "0"),
    ]);
}
