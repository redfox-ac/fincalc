use super::*;
use crate::expression::tokenizer::tokenize;

fn show_with_parentheses(steps: &[Step]) -> String {
    let mut stack: Vec<String> = Vec::new();
    for step in steps {
        let shown = match step {
            Number(num) => num.to_string(),
            Unary(op) => {
                let operand = stack.pop().unwrap();
                match op {
                    UnaryOp::Neg => format!("(-{operand})"),
                    UnaryOp::Abs => format!("(abs {operand})"),
                    UnaryOp::Ln => format!("(ln {operand})"),
                    UnaryOp::Log => format!("(log {operand})"),
                    UnaryOp::Sqrt => format!("(sqrt {operand})"),
                    UnaryOp::Factorial => format!("({operand}!)"),
                    UnaryOp::Percent => format!("({operand}%)"),
                }
            }
            Binary(op) => {
                let sym = match op {
                    Op::Add => "+",
                    Op::Sub => "-",
                    Op::Mul => "*",
                    Op::Div => "/",
                    Op::Pow => "^",
                };
                let right = stack.pop().unwrap();
                let left = stack.pop().unwrap();
                format!("({left} {sym} {right})")
            }
        };
        stack.push(shown);
    }
    assert_eq!(stack.len(), 1, "exactly one value must remain");
    stack.remove(0)
}

fn parsed(src: &str) -> Result<String, SyntaxError> {
    let tokens = tokenize(src).map(|item| Ok(item.unwrap()));
    parse(tokens).map(|steps| show_with_parentheses(&steps))
}

fn check(cases: &[(&str, &str)]) {
    for (src, want) in cases {
        assert_eq!(parsed(src), Ok(want.to_string()), "input: {src:?}");
    }
}

fn check_unexpected_token(cases: &[(&str, usize)]) {
    for &(src, pos) in cases {
        assert_eq!(parsed(src), Err(SyntaxError::UnexpectedToken { pos }), "input: {src:?}");
    }
}

#[test]
fn single_number() {
    check(&[("1", "1"), ("1.5", "1.5")]);
}

#[test]
fn constants() {
    let (pi, e) = (ExactNum::PI, ExactNum::E);
    check(&[
        ("pi", &format!("{pi}")),
        ("PI", &format!("{pi}")),
        ("e", &format!("{e}")),
        ("E", &format!("{e}")),
        ("(e)", &format!("{e}")),
        ("-e", &format!("(-{e})")),
        ("ln e", &format!("(ln {e})")),
        ("ln(e)", &format!("(ln {e})")),
        ("2^pi", &format!("(2 ^ {pi})")),
        ("e^-1", &format!("({e} ^ (-1))")),
        ("pi-1", &format!("({pi} - 1)")),
        ("pi-5+1", &format!("(({pi} - 5) + 1)")),
    ]);
}

#[test]
fn every_operator() {
    check(&[
        ("1+2", "(1 + 2)"),
        ("1-2", "(1 - 2)"),
        ("1*2", "(1 * 2)"),
        ("1/2", "(1 / 2)"),
        ("1^2", "(1 ^ 2)"),
    ]);
}

#[test]
fn higher_precedence_binds_first() {
    check(&[
        ("1+2*3", "(1 + (2 * 3))"),
        ("1*2+3", "((1 * 2) + 3)"),
        ("2*3^2", "(2 * (3 ^ 2))"),
        ("1+2*3^2-4", "((1 + (2 * (3 ^ 2))) - 4)"),
    ]);
}

#[test]
fn same_precedence_binds_left() {
    check(&[
        ("1-2-3", "((1 - 2) - 3)"),
        ("1-2+3", "((1 - 2) + 3)"),
        ("8/4/2", "((8 / 4) / 2)"),
        ("8/4*2", "((8 / 4) * 2)"),
    ]);
}

#[test]
fn power_binds_right() {
    check(&[("2^3^2", "(2 ^ (3 ^ 2))")]);
}

#[test]
fn negative_sign() {
    check(&[
        ("-3", "(-3)"),
        ("--3", "(-(-3))"),
        ("1--2", "(1 - (-2))"),
        ("2*-3", "(2 * (-3))"),
        ("-2*3", "((-2) * 3)"),
        ("2^-3", "(2 ^ (-3))"),
    ]);
}

#[test]
fn power_binds_before_negative_sign() {
    check(&[("-2^2", "(-(2 ^ 2))")]);
}

#[test]
fn functions() {
    check(&[
        ("ln 2", "(ln 2)"),
        ("ln(2)", "(ln 2)"),
        ("sqrt(1+2)", "(sqrt (1 + 2))"),
        ("ln(ln(2))", "(ln (ln 2))"),
        ("sqrt ln 2", "(sqrt (ln 2))"),
        ("ln(2)+1", "((ln 2) + 1)"),
        ("sqrt 9*4", "((sqrt 9) * 4)"),
        ("2^ln(3)", "(2 ^ (ln 3))"),
        ("ln -2", "(ln (-2))"),
        ("-ln 2", "(-(ln 2))"),
        ("log 2", "(log 2)"),
        ("log(2)", "(log 2)"),
        ("abs -2", "(abs (-2))"),
        ("abs(1-2)", "(abs (1 - 2))"),
        ("log abs -2", "(log (abs (-2)))"),
    ]);
}

#[test]
fn power_binds_before_function_without_parentheses() {
    check(&[
        ("ln 2^2", "(ln (2 ^ 2))"),
        ("sqrt ln 2^2", "(sqrt (ln (2 ^ 2)))"),
        ("log 2^2", "(log (2 ^ 2))"),
        ("abs -2^3", "(abs (-(2 ^ 3)))"),
    ]);
}

#[test]
fn function_with_parentheses_binds_before_power() {
    check(&[
        ("ln(2)^2", "((ln 2) ^ 2)"),
        ("-ln(2)^2", "(-((ln 2) ^ 2))"),
        ("ln(ln(2))^2", "((ln (ln 2)) ^ 2)"),
        ("sqrt ln(2)^2", "(sqrt ((ln 2) ^ 2))"),
        ("2^ln(3)^2", "(2 ^ ((ln 3) ^ 2))"),
        ("log(2)^2", "((log 2) ^ 2)"),
        ("abs(2)^2", "((abs 2) ^ 2)"),
    ]);
}

#[test]
fn negative_sign_before_parentheses_binds_after_power() {
    check(&[("-(2)^2", "(-(2 ^ 2))"), ("2-(3)^2", "(2 - (3 ^ 2))")]);
}

#[test]
fn postfix_operators() {
    check(&[
        ("3!", "(3!)"),
        ("5%", "(5%)"),
        ("(1+2)!", "((1 + 2)!)"),
        ("(1+2)%", "((1 + 2)%)"),
        ("3!!", "((3!)!)"),
        ("3!%", "((3!)%)"),
        ("3%!", "((3%)!)"),
        ("5%%", "((5%)%)"),
        ("5%+3%", "((5%) + (3%))"),
        ("200+10%", "(200 + (10%))"),
        ("3!-1", "((3!) - 1)"),
        ("5%*-2", "((5%) * (-2))"),
        ("(3!)", "(3!)"),
    ]);
}

#[test]
fn postfix_operator_binds_first() {
    check(&[
        ("-3!", "(-(3!))"),
        ("2*3!", "(2 * (3!))"),
        ("2^3!", "(2 ^ (3!))"),
        ("3!^2", "((3!) ^ 2)"),
        ("50%^2", "((50%) ^ 2)"),
        ("ln 3!", "(ln (3!))"),
        ("ln 50%", "(ln (50%))"),
        ("2^-3!", "(2 ^ (-(3!)))"),
        ("2^3!^2", "(2 ^ ((3!) ^ 2))"),
        ("-(3)!", "(-(3!))"),
    ]);
}

#[test]
fn function_with_parentheses_binds_before_postfix_operator() {
    check(&[
        ("ln(3)!", "((ln 3)!)"),
        ("ln(50)%", "((ln 50)%)"),
        ("-sqrt(9)!", "(-((sqrt 9)!))"),
        ("2*sqrt(9)!", "(2 * ((sqrt 9)!))"),
        ("log(3)!", "((log 3)!)"),
        ("log(3)%", "((log 3)%)"),
        ("abs(-3)!", "((abs (-3))!)"),
        ("abs(-3)%", "((abs (-3))%)"),
    ]);
}

#[test]
fn bars() {
    check(&[
        ("|3|", "(abs 3)"),
        ("|-3|", "(abs (-3))"),
        ("|1-2|", "(abs (1 - 2))"),
        ("2*|3|", "(2 * (abs 3))"),
        ("|3|*2", "((abs 3) * 2)"),
        ("-|3|", "(-(abs 3))"),
        ("|1|-|2|", "((abs 1) - (abs 2))"),
    ]);
}

#[test]
fn nested_bars_and_parentheses() {
    check(&[
        ("||1||", "(abs (abs 1))"),
        ("||1|-2|", "(abs ((abs 1) - 2))"),
        ("|1-|2||", "(abs (1 - (abs 2)))"),
        ("|2*|3||", "(abs (2 * (abs 3)))"),
        ("|(1-2)|", "(abs (1 - 2))"),
        ("(|1-2|)", "(abs (1 - 2))"),
        ("|(1-2)*3|", "(abs ((1 - 2) * 3))"),
    ]);
}

#[test]
fn bars_bind_before_power_and_postfix_operators() {
    check(&[
        ("|2|^3", "((abs 2) ^ 3)"),
        ("2^|3|", "(2 ^ (abs 3))"),
        ("-|2|^3", "(-((abs 2) ^ 3))"),
        ("|3|!", "((abs 3)!)"),
        ("|3|%", "((abs 3)%)"),
        ("|3!|", "(abs (3!))"),
    ]);
}

#[test]
fn bars_bind_before_function() {
    check(&[
        ("ln|2|", "(ln (abs 2))"),
        ("log|2|", "(log (abs 2))"),
        ("sqrt|2|", "(sqrt (abs 2))"),
        ("abs|2|", "(abs (abs 2))"),
        ("ln|2|^3", "((ln (abs 2)) ^ 3)"),
        ("ln(|2|)", "(ln (abs 2))"),
        ("sqrt ln|2|", "(sqrt (ln (abs 2)))"),
    ]);
}

#[test]
fn postfix_operators_after_constants() {
    let (pi, e) = (ExactNum::PI, ExactNum::E);
    check(&[("pi!", &format!("({pi}!)")), ("e%", &format!("({e}%)")), ("-pi%", &format!("(-({pi}%))"))]);
}

#[test]
fn parentheses() {
    check(&[
        ("((1))", "1"),
        ("(1+2)*3", "((1 + 2) * 3)"),
        ("2*(3+4)", "(2 * (3 + 4))"),
        ("1-(2-3)", "(1 - (2 - 3))"),
        ("(1+2)-3-4", "(((1 + 2) - 3) - 4)"),
        ("(-2)^2", "((-2) ^ 2)"),
        ("-(1+2)", "(-(1 + 2))"),
    ]);
}

#[test]
fn unexpected_end() {
    for src in ["", "1+", "-", "(", "(1+", "ln", "ln(", "pi-", "3!+", "5%*", "log", "abs(", "|", "||", "|1-", "abs||"] {
        assert_eq!(parsed(src), Err(SyntaxError::UnexpectedEnd), "input: {src:?}");
    }
}

#[test]
fn unclosed_paren() {
    let cases = [("(1", 0), ("(1+2", 0), ("((1)", 0), ("(1+(2)", 0), ("((1", 1), ("2*(3+4", 2), ("ln(2", 2), ("(1)+(2", 4), ("(pi", 0), ("(3!", 0), ("2*(5%", 2), ("|1", 0), ("||1", 1), ("||1|", 0), ("(|1|", 0), ("|(1)", 0), ("2*|3", 2)];
    for (src, pos) in cases {
        assert_eq!(parsed(src), Err(SyntaxError::UnclosedParen { pos }), "input: {src:?}");
    }
}

#[test]
fn unexpected_token_at_start_of_value() {
    check_unexpected_token(&[("*3", 0), ("1+*2", 2), ("()", 1), (")", 0), ("ln()", 3), ("ln*2", 2), ("!3", 0), ("%5", 0), ("1+%", 2), ("(!", 1), ("-!", 1), ("ln %", 3), ("|)", 1), ("|*2|", 1), ("abs()", 4)]);
}

#[test]
fn leftover_tokens() {
    check_unexpected_token(&[
        ("1 2", 2),
        ("1)", 1),
        ("(1)2", 3),
        ("(1 2)", 3),
        ("2(3)", 1),
        ("2ln(3)", 1),
        ("(2)ln 3", 3),
        ("ln 2)", 4),
        ("pi 5", 3),
        ("pi(2)", 2),
        ("5%3", 2),
        ("3!2", 2),
        ("5%(3)", 2),
        ("5%pi", 2),
        ("3!ln 2", 2),
        ("2pi", 1),
        ("pi e", 3),
        ("3!)", 2),
        ("1|", 1),
        ("2|3|", 1),
        ("|2|3", 3),
        ("|2||3|", 3),
        ("2log(3)", 1),
        ("2abs(3)", 1),
    ]);
}

#[test]
fn mismatched_pairs() {
    check_unexpected_token(&[("(1|", 2), ("|1)", 2), ("|(1|)", 3), ("(|1)|", 3), ("(1+|2)", 5), ("ln(2|", 4)]);
}

#[test]
fn unknown_symbols_and_names() {
    check_unexpected_token(&[
        ("1 $ 2", 2),
        ("(1 $ 2)", 3),
        ("$", 0),
        ("abc(3)", 0),
        ("1+abc(3)", 2),
        ("LN(3)", 0),
        ("lnsqrt 4", 0),
        ("Pi", 0),
        ("pie", 0),
        ("lne", 0),
        ("LOG(3)", 0),
        ("Abs(3)", 0),
        ("{1}", 0),
        ("[1]", 0),
        ("(1]", 2),
    ]);
}

#[test]
fn pos_counts_bytes_not_chars() {
    check_unexpected_token(&[("1\u{3000}2", 4), ("\u{3000}×", 3)]);
    assert_eq!(parsed("\u{3000}(1"), Err(SyntaxError::UnclosedParen { pos: 3 }));
}
