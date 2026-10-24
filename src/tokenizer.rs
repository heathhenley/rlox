use std::fmt;

use crate::token::Token;
use crate::token_type::TokenType;

#[derive(Debug)]
pub struct ScanError {
    pub line: usize,
    pub msg: String,
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "line: {}, error: {}", self.line, self.msg)
    }
}

fn one_or_two(
    rest: &str,
    expected: char,
    one: TokenType,
    two: TokenType,
) -> (Result<TokenType, String>, &str) {
    match rest.chars().next() {
        Some(c) if c == expected => (Ok(two), &rest[1..]),
        _ => (Ok(one), rest),
    }
}

fn next(source: &str, line: usize) -> Option<(Result<Token, ScanError>, &str, usize)> {
    let mut chars = source.chars();
    let c = chars.next()?;
    let rest = chars.as_str();
    let (kind, remaining) = match c {
        '(' => (Ok(TokenType::LeftParen), rest),
        ')' => (Ok(TokenType::RightParen), rest),
        '{' => (Ok(TokenType::LeftBrace), rest),
        '}' => (Ok(TokenType::RightBrace), rest),
        ',' => (Ok(TokenType::Comma), rest),
        '.' => (Ok(TokenType::Dot), rest),
        '-' => (Ok(TokenType::Minus), rest),
        '+' => (Ok(TokenType::Plus), rest),
        ';' => (Ok(TokenType::Semicolon), rest),
        '*' => (Ok(TokenType::Star), rest),
        '>' => one_or_two(rest, '=', TokenType::Greater, TokenType::GreaterEqual),
        '<' => one_or_two(rest, '=', TokenType::Less, TokenType::LessEqual),
        '!' => one_or_two(rest, '=', TokenType::Bang, TokenType::BangEqual),
        '=' => one_or_two(rest, '=', TokenType::Equal, TokenType::EqualEqual),
        '/' if rest.starts_with('/') => {
            let after = rest.find('\n').map_or("", |i| &rest[i..]);
            return next(after, line);
        }
        '/' => (Ok(TokenType::Slash), rest),
        ' ' | '\r' | '\t' => return next(rest, line),
        '\n' => return next(rest, line + 1),
        _ => (Err(format!("Unexpected char {c}")), rest),
    };

    let lexeme = &source[..source.len() - remaining.len()];
    let new_line = line + lexeme.matches('\n').count();

    let res = kind
        .map(|token_type| Token {
            token_type,
            lexeme: lexeme.to_string(),
            line,
        })
        .map_err(|msg| ScanError { line, msg });

    Some((res, remaining, new_line))
}

pub fn tokenize(source: &str) -> (Vec<Token>, Vec<ScanError>) {
    let mut line = 1;
    let mut rest = source;
    let mut tokens = Vec::new();
    let mut errors = Vec::new();

    while let Some((result, remaining, new_line)) = next(&rest, line) {
        match result {
            Ok(token) => {
                tokens.push(token);
            }
            Err(e) => errors.push(e),
        }
        line = new_line;
        rest = remaining;
    }
    tokens.push(Token {
        token_type: TokenType::Eof,
        lexeme: String::new(),
        line: line,
    });
    (tokens, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_paren() {
        let tokens = tokenize("(").0;
        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[0].token_type, TokenType::LeftParen);
    }
    #[test]
    fn new_line() {
        let tokens = tokenize("(\n(").0;
        assert_eq!(tokens.len(), 3);
        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[0].token_type, TokenType::LeftParen);
        assert_eq!(tokens[1].line, 2);
        assert_eq!(tokens[1].token_type, TokenType::LeftParen);
    }
}
