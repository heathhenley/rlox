use crate::token::Token;
use crate::token_type::TokenType;

fn next(source: &str, line: usize) -> Option<(Token, &str, usize)> {
    let mut chars = source.chars();
    let c = chars.next()?;
    let rest = chars.as_str();
    let token_type = match c {
        '(' => TokenType::LeftParen,
        ')' => TokenType::RightParen,
        '{' => TokenType::LeftBrace,
        '}' => TokenType::RightBrace,
        ',' => TokenType::Comma,
        '.' => TokenType::Dot,
        '-' => TokenType::Minus,
        '+' => TokenType::Plus,
        ';' => TokenType::Semicolon,
        '*' => TokenType::Star,
        ' ' | '\r' | '\t' => return next(rest, line),
        '\n' => return next(rest, line + 1),
        _ => return None,
    };
    Some((
        Token {
            token_type,
            lexeme: c.to_string(),
            line,
        },
        rest,
        line,
    ))
}

pub fn tokenize(source: &str) -> Vec<Token> {
    let mut line = 1;
    let mut rest = source;
    let mut tokens = Vec::new();

    while let Some((token, remaining, new_line)) = next(&rest, line) {
        tokens.push(token);
        line = new_line;
        rest = remaining;
    }
    tokens.push(Token {
        token_type: TokenType::Eof,
        lexeme: String::new(),
        line: line,
    });
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_paren() {
        let tokens = tokenize("(");
        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[0].token_type, TokenType::LeftParen);
    }
    #[test]
    fn new_line() {
        let tokens = tokenize("(\n(");
        assert_eq!(tokens.len(), 3);
        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[0].token_type, TokenType::LeftParen);
        assert_eq!(tokens[1].line, 2);
        assert_eq!(tokens[1].token_type, TokenType::LeftParen);
    }
}
