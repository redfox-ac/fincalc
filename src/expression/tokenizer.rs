use std::iter::Peekable;
use std::range::Range;
use std::str::CharIndices;
use crate::errors::TokenizerError;
use crate::number::ExactNum;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Token<'a> {
    Num(ExactNum),
    Sym(&'a str),
    LParen,
    RParen,
}

pub(crate) fn tokenize(src: &str) -> Result<Vec<Token<'_>>, TokenizerError> {
    let mut tokens = Vec::new();
    let mut chars = src.char_indices().peekable();

    while let Some(&(pos, chr)) = chars.peek() {
        let num_checker = |c: char| c.is_ascii_digit() || c == '.';
        let sym_checker = |c: char| c.is_ascii_alphabetic();

        if num_checker(chr) {
            let range = split(&mut chars, pos, num_checker);
            let num = src[range].parse().map_err(|_| TokenizerError::InvalidNumber { pos })?;
            tokens.push(Token::Num(num));
        }
        else if sym_checker(chr) {
            let range = split(&mut chars, pos, sym_checker);
            let sym = &src[range];
            tokens.push(Token::Sym(sym));
        }
        else {
            chars.next();
            tokens.push(
                match chr {
                    c if c.is_whitespace() => continue,
                    '(' => Token::LParen,
                    ')' => Token::RParen,
                    _ => Token::Sym(&src[pos..pos + chr.len_utf8()]),
                }
            );
        }
    }

    Ok(tokens)
}

fn split<F: Fn(char) -> bool>(chars: &mut Peekable<CharIndices>, begin: usize, f: F) -> Range<usize> {
    let mut end = begin;
    while let Some(&(i, c)) = chars.peek() {
        if !f(c) { break; }

        end = i + c.len_utf8();
        chars.next();
    }
    Range::from(begin..end)
}

#[cfg(test)]
mod tests;