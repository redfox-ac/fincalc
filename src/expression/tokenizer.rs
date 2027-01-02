use std::iter::{from_fn, Peekable};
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
    AbsParen,
}

pub(crate) fn tokenize(src: &str) -> impl Iterator<Item=Result<(usize, Token<'_>), TokenizerError>> {
    let mut chars = src.char_indices().peekable();

    from_fn(move || {
        while chars.next_if(|(_, c)| c.is_whitespace()).is_some() {}
        let &(pos, chr) = chars.peek()?;

        let num_checker = |c: char| c.is_ascii_digit() || c == '.';
        let sym_checker = |c: char| c.is_ascii_alphabetic();

        if num_checker(chr) {
            let range = split(&mut chars, pos, num_checker);
            let num = src[range].parse()
                .map_err(|_| TokenizerError::InvalidNumber { pos }).map(|num| (pos, Token::Num(num)));
            Some(num)
        }
        else if sym_checker(chr) {
            let range = split(&mut chars, pos, sym_checker);
            let sym = &src[range];
            Some(Ok((pos, Token::Sym(sym))))
        }
        else {
            chars.next();
            Some(Ok((pos,
                match chr {
                    '(' => Token::LParen,
                    ')' => Token::RParen,
                    '|' => Token::AbsParen,
                    _ => Token::Sym(&src[pos..pos + chr.len_utf8()]),
                }
            )))
        }
    })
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