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

fn take_while(s: &str, pred: impl Fn(char) -> bool) -> (&str, &str) {
    let end = s.find(|c: char| !pred(c)).unwrap_or(s.len());
    s.split_at(end)
}

fn uncons(s: &str) -> Option<(char, &str)> {
    let c = s.chars().next()?;
    Some((c, &s[c.len_utf8()..]))
}

fn is_digit(c: char) -> bool {
    c >= '0' && c <= '9'
}

fn is_alpha(c: char) -> bool {
    c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c == '_'
}

fn number(s: &str) -> (f64, &str) {
    // before single . (if dot exists)
    let (int_part, after) = take_while(s, is_digit);

    // how long is the rest
    let remaining_len = match after.strip_prefix('.') {
        Some(f) if f.starts_with(is_digit) => 1 + take_while(f, is_digit).0.len(),
        _ => 0,
    };
    let (s_number, rest) = s.split_at(int_part.len() + remaining_len);
    // fix unwrap?
    (s_number.parse().unwrap(), rest)
}

fn keyword(word: &str) -> Option<TokenType> {
    match word {
        "and" => Some(TokenType::And),
        "class" => Some(TokenType::Class),
        "else" => Some(TokenType::Else),
        "false" => Some(TokenType::False),
        "fun" => Some(TokenType::Fun),
        "for" => Some(TokenType::For),
        "if" => Some(TokenType::If),
        "nil" => Some(TokenType::Nil),
        "or" => Some(TokenType::Or),
        "print" => Some(TokenType::Print),
        "return" => Some(TokenType::Return),
        "super" => Some(TokenType::Super),
        "this" => Some(TokenType::This),
        "true" => Some(TokenType::True),
        "var" => Some(TokenType::Var),
        "while" => Some(TokenType::While),
        "break" => Some(TokenType::While),
        _ => None,
    }
}

fn next(source: &str, line: usize) -> Option<(Result<Token, ScanError>, &str, usize)> {
    let (c, rest) = uncons(source)?;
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
        '/' if rest.starts_with('/') => return next(take_while(rest, |x| x != '\n').1, line),
        '/' => (Ok(TokenType::Slash), rest),
        ' ' | '\r' | '\t' => return next(rest, line),
        '\n' => return next(rest, line + 1),
        '"' => {
            let (matched, rest) = take_while(rest, |x| x != '"');
            match rest.strip_prefix('"') {
                Some(rest) => (Ok(TokenType::String(matched.to_string())), rest),
                None => (Err("Unterminated string".to_string()), rest),
            }
        }
        x if is_digit(x) => {
            let (num, rest) = number(source);
            (Ok(TokenType::Number(num)), rest)
        }
        x if is_alpha(x) => {
            let (word, rest) = take_while(source, |y| is_alpha(y) || is_digit(y));
            let id_type = keyword(word).unwrap_or(TokenType::Identifier);
            (Ok(id_type), rest)
        }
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
    fn take_while_stops_before_non_matching() {
        let (word, rest) = take_while("print 2;", |c| is_alpha(c) || is_digit(c));
        assert_eq!(word, "print");
        assert_eq!(rest, " 2;");
    }
    /* #[test]
    fn string_semicolon_bug() {
        let tokens = tokenize("asdf;").0;
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].token_type, TokenType::Identifier);
        assert_eq!(tokens[1].token_type, TokenType::Semicolon);
    }*/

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
