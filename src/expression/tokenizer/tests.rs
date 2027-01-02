use super::*;

fn num(s: &str) -> Token<'static> {
    Token::Num(s.parse().unwrap())
}

fn tokens(src: &str) -> Result<Vec<Token<'_>>, TokenizerError> {
    tokenize(src).map(|item| item.map(|(_, token)| token)).collect()
}

#[test]
fn single_tokens() {
    let cases = [
        ("+", Token::Sym("+")),
        ("-", Token::Sym("-")),
        ("*", Token::Sym("*")),
        ("/", Token::Sym("/")),
        ("^", Token::Sym("^")),
        ("!", Token::Sym("!")),
        ("%", Token::Sym("%")),
        ("pi", Token::Sym("pi")),
        ("(", Token::LParen),
        (")", Token::RParen),
        ("|", Token::AbsParen),
    ];
    for (src, want) in cases {
        assert_eq!(tokens(src), Ok(vec![want]), "input: {src:?}");
    }
}

#[test]
fn numbers() {
    for src in ["0", "42", "3.14", "007", "0.10"] {
        assert_eq!(tokens(src), Ok(vec![num(src)]), "input: {src:?}");
    }
}

#[test]
fn number_with_missing_side_of_point() {
    assert_eq!(tokens(".5"), Ok(vec![num("0.5")]));
    assert_eq!(tokens("5."), Ok(vec![num("5")]));
}

#[test]
fn expression_keeps_order() {
    assert_eq!(
        tokens("1.5*(2+3)^2"),
        Ok(vec![
            num("1.5"),
            Token::Sym("*"),
            Token::LParen,
            num("2"),
            Token::Sym("+"),
            num("3"),
            Token::RParen,
            Token::Sym("^"),
            num("2"),
        ])
    );
}

#[test]
fn symbols_are_split_one_by_one() {
    assert_eq!(tokens("-3"), Ok(vec![Token::Sym("-"), num("3")]));
    assert_eq!(
        tokens("2*-3"),
        Ok(vec![num("2"), Token::Sym("*"), Token::Sym("-"), num("3")])
    );
    assert_eq!(
        tokens("2--3"),
        Ok(vec![num("2"), Token::Sym("-"), Token::Sym("-"), num("3")])
    );
}

#[test]
fn postfix_symbols_are_split_one_by_one() {
    assert_eq!(tokens("3!!"), Ok(vec![num("3"), Token::Sym("!"), Token::Sym("!")]));
    assert_eq!(tokens("5%%"), Ok(vec![num("5"), Token::Sym("%"), Token::Sym("%")]));
    assert_eq!(tokens("pi!%"), Ok(vec![Token::Sym("pi"), Token::Sym("!"), Token::Sym("%")]));
}

#[test]
fn modulo_and_remainder_symbols() {
    assert_eq!(tokens("7MOD3"), Ok(vec![num("7"), Token::Sym("MOD"), num("3")]));
    assert_eq!(tokens("7 REM -3"), Ok(vec![num("7"), Token::Sym("REM"), Token::Sym("-"), num("3")]));
}

#[test]
fn combination_and_permutation_symbols() {
    assert_eq!(tokens("5C2"), Ok(vec![num("5"), Token::Sym("C"), num("2")]));
    assert_eq!(tokens("5 P 2"), Ok(vec![num("5"), Token::Sym("P"), num("2")]));
}

#[test]
fn bars_are_split_one_by_one() {
    assert_eq!(tokens("||"), Ok(vec![Token::AbsParen, Token::AbsParen]));
    assert_eq!(
        tokens("log|-3|"),
        Ok(vec![Token::Sym("log"), Token::AbsParen, Token::Sym("-"), num("3"), Token::AbsParen])
    );
}

#[test]
fn letters_are_grouped() {
    assert_eq!(
        tokens("2*ln(3)"),
        Ok(vec![
            num("2"),
            Token::Sym("*"),
            Token::Sym("ln"),
            Token::LParen,
            num("3"),
            Token::RParen,
        ])
    );
}

#[test]
fn letters_stop_at_symbols_and_digits() {
    assert_eq!(tokens("e*2"), Ok(vec![Token::Sym("e"), Token::Sym("*"), num("2")]));
    assert_eq!(tokens("ln+1"), Ok(vec![Token::Sym("ln"), Token::Sym("+"), num("1")]));
    assert_eq!(tokens("ln2"), Ok(vec![Token::Sym("ln"), num("2")]));
    assert_eq!(tokens("a×"), Ok(vec![Token::Sym("a"), Token::Sym("×")]));
}

#[test]
fn unknown_symbols_are_left_to_parser() {
    assert_eq!(tokens("1 $ 2"), Ok(vec![num("1"), Token::Sym("$"), num("2")]));
    assert_eq!(tokens("1,000"), Ok(vec![num("1"), Token::Sym(","), num("000")]));
}

#[test]
fn multibyte_symbol_is_one_token() {
    assert_eq!(tokens("2×3"), Ok(vec![num("2"), Token::Sym("×"), num("3")]));
}

#[test]
fn whitespace_is_ignored() {
    assert_eq!(tokens(" 1 +\t2\n"), tokens("1+2"));
}

#[test]
fn whitespace_splits_numbers() {
    assert_eq!(tokens("1 2"), Ok(vec![num("1"), num("2")]));
}

#[test]
fn empty_input_has_no_tokens() {
    for src in ["", "   "] {
        assert_eq!(tokens(src), Ok(vec![]), "input: {src:?}");
    }
}

#[test]
fn invalid_number_reports_start_pos() {
    for (src, pos) in [("1..2", 0), ("1.2.3", 0), (".", 0), ("10 + 1..2", 5)] {
        assert_eq!(tokens(src), Err(TokenizerError::InvalidNumber { pos }), "input: {src:?}");
    }
}

#[test]
fn too_large_number_is_invalid() {
    let src = "9".repeat(30);
    assert_eq!(tokens(&src), Err(TokenizerError::InvalidNumber { pos: 0 }));
}

#[test]
fn pos_counts_bytes_not_chars() {
    assert_eq!(tokens("×1..2"), Err(TokenizerError::InvalidNumber { pos: 2 }));
}

#[test]
fn tokens_carry_start_pos() {
    let cases: [(&str, &[usize]); 4] = [
        ("1.5*(2+3)", &[0, 3, 4, 5, 6, 7, 8]),
        (" 12  + ln 3", &[1, 5, 7, 10]),
        ("2×3", &[0, 1, 3]),
        ("1\u{3000}+", &[0, 4]),
    ];
    for (src, want) in cases {
        let got: Vec<usize> = tokenize(src).map(|item| item.unwrap().0).collect();
        assert_eq!(got, want, "input: {src:?}");
    }
}

#[test]
fn tokens_before_invalid_number_are_returned() {
    let mut items = tokenize("1+2..3");
    assert_eq!(items.next(), Some(Ok((0, num("1")))));
    assert_eq!(items.next(), Some(Ok((1, Token::Sym("+")))));
    assert_eq!(items.next(), Some(Err(TokenizerError::InvalidNumber { pos: 2 })));
}
