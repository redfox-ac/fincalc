use super::*;
use crate::expression::tokenizer::tokenize;

fn show_with_parentheses(steps: &[Step]) -> String {
    let mut stack: Vec<String> = Vec::new();
    for step in steps {
        let shown = match step {
            Number(num) => num.to_string(),
            Unary(op) => {
                let sym = match op {
                    UnaryOp::Neg => "-",
                    UnaryOp::Ln => "ln ",
                    UnaryOp::Sqrt => "sqrt ",
                };
                format!("({sym}{})", stack.pop().unwrap())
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
    ]);
}

#[test]
fn power_binds_before_function_without_parentheses() {
    check(&[("ln 2^2", "(ln (2 ^ 2))"), ("sqrt ln 2^2", "(sqrt (ln (2 ^ 2)))")]);
}

#[test]
fn function_with_parentheses_binds_before_power() {
    check(&[
        ("ln(2)^2", "((ln 2) ^ 2)"),
        ("-ln(2)^2", "(-((ln 2) ^ 2))"),
        ("ln(ln(2))^2", "((ln (ln 2)) ^ 2)"),
        ("sqrt ln(2)^2", "(sqrt ((ln 2) ^ 2))"),
        ("2^ln(3)^2", "(2 ^ ((ln 3) ^ 2))"),
    ]);
}

#[test]
fn negative_sign_before_parentheses_binds_after_power() {
    check(&[("-(2)^2", "(-(2 ^ 2))"), ("2-(3)^2", "(2 - (3 ^ 2))")]);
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
    for src in ["", "1+", "-", "(", "(1+", "ln", "ln("] {
        assert_eq!(parsed(src), Err(SyntaxError::UnexpectedEnd), "input: {src:?}");
    }
}

#[test]
fn unclosed_paren() {
    let cases = [("(1", 0), ("(1+2", 0), ("((1)", 0), ("(1+(2)", 0), ("((1", 1), ("2*(3+4", 2), ("ln(2", 2), ("(1)+(2", 4)];
    for (src, pos) in cases {
        assert_eq!(parsed(src), Err(SyntaxError::UnclosedParen { pos }), "input: {src:?}");
    }
}

#[test]
fn unexpected_token_at_start_of_value() {
    check_unexpected_token(&[("*3", 0), ("1+*2", 2), ("()", 1), (")", 0), ("ln()", 3), ("ln*2", 2)]);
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
    ]);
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
    ]);
}

#[test]
fn pos_counts_bytes_not_chars() {
    check_unexpected_token(&[("1\u{3000}2", 4), ("\u{3000}×", 3)]);
    assert_eq!(parsed("\u{3000}(1"), Err(SyntaxError::UnclosedParen { pos: 3 }));
}
