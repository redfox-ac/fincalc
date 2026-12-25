use super::*;
use crate::tokenizer::tokenize;

fn show_with_parentheses(steps: &[Step]) -> String {
    let mut stack: Vec<String> = Vec::new();
    for step in steps {
        let shown = match step {
            Number(num) => num.to_string(),
            Unary(UnaryOp::Neg) => format!("(-{})", stack.pop().unwrap()),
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
    let tokens = tokenize(src).unwrap();
    parse(&tokens).map(|steps| show_with_parentheses(&steps))
}

fn check(cases: &[(&str, &str)]) {
    for (src, want) in cases {
        assert_eq!(parsed(src), Ok(want.to_string()), "input: {src:?}");
    }
}

fn check_error(sources: &[&str], want: SyntaxError) {
    for src in sources {
        assert_eq!(parsed(src), Err(want), "input: {src:?}");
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
    check_error(&["", "1+", "-", "(", "(1+"], SyntaxError::UnexpectedEnd);
}

#[test]
fn unclosed_paren() {
    check_error(&["(1", "(1+2", "((1)", "2*(3+4"], SyntaxError::UnclosedParen);
}

#[test]
fn unexpected_token_at_start_of_value() {
    check_error(&["*3", "1+*2", "()", ")"], SyntaxError::UnexpectedToken);
}

#[test]
fn leftover_tokens() {
    check_error(&["1 2", "1)", "(1)2", "(1 2)", "2(3)"], SyntaxError::UnexpectedToken);
}

#[test]
fn unknown_symbols_and_names() {
    check_error(&["1 $ 2", "(1 $ 2)", "$", "ln(3)"], SyntaxError::UnexpectedToken);
}
