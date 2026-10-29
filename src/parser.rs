use crate::ast::{Expr, Literal};
use crate::token::Token;
use crate::token_type::TokenType;

#[derive(Debug)]
pub struct ParseError {
    pub line: usize,
    pub msg: String,
}

type ParseResult<'a> = Result<(Expr, &'a [Token]), ParseError>;

pub fn parse(tokens: &[Token]) -> ParseResult<'_> {
    expression(tokens)
}

fn expression(tokens: &[Token]) -> ParseResult<'_> {
    equality(tokens)
}

fn bin_op(
    tokens: &[Token],
    match_f: impl Fn(&TokenType) -> bool,
    next_rule: impl Fn(&[Token]) -> ParseResult,
) -> ParseResult<'_> {
    let (mut expr, mut rest) = next_rule(tokens)?;
    loop {
        match rest {
            [t, after @ ..] if match_f(&t.token_type) => {
                let (right, new_rest) = next_rule(after)?;
                rest = new_rest;
                expr = Expr::Binary {
                    left: Box::new(expr),
                    op: t.clone(),
                    right: Box::new(right),
                }
            }
            _ => break,
        }
    }
    Ok((expr, rest))
}

fn equality(tokens: &[Token]) -> ParseResult<'_> {
    bin_op(
        tokens,
        |t| matches!(t, TokenType::EqualEqual | TokenType::BangEqual),
        comparison,
    )
}

fn comparison(tokens: &[Token]) -> ParseResult<'_> {
    bin_op(
        tokens,
        |t| {
            matches!(
                t,
                TokenType::Greater
                    | TokenType::GreaterEqual
                    | TokenType::Less
                    | TokenType::LessEqual
            )
        },
        term,
    )
}

fn term(tokens: &[Token]) -> ParseResult<'_> {
    bin_op(
        tokens,
        |t| matches!(t, TokenType::Plus | TokenType::Minus),
        factor,
    )
}

fn factor(tokens: &[Token]) -> ParseResult<'_> {
    bin_op(
        tokens,
        |t| matches!(t, TokenType::Slash | TokenType::Star),
        unary,
    )
}

fn unary(tokens: &[Token]) -> ParseResult<'_> {
    match tokens {
        [op, after @ ..] if matches!(op.token_type, TokenType::Bang | TokenType::Minus) => {
            let (right, rest) = unary(after)?;
            Ok((
                Expr::Unary {
                    op: op.clone(),
                    right: Box::new(right),
                },
                rest,
            ))
        }
        _ => primary(tokens),
    }
}

fn error(token: &Token, msg: &str) -> ParseError {
    ParseError {
        line: token.line,
        msg: msg.to_string(),
    }
}

fn consume<'a>(
    tokens: &'a [Token],
    expected: TokenType,
    _msg: &str,
) -> Result<&'a [Token], ParseError> {
    match tokens {
        [t, after @ ..] if t.token_type == expected => Ok(after),
        [t, ..] => Err(error(t, "Parse error")),
        _ => unreachable!("Ends with EOF"),
    }
}

fn primary(tokens: &[Token]) -> ParseResult<'_> {
    let Some((t, rest)) = tokens.split_first() else {
        return Err(ParseError {
            line: 0,
            msg: "Something is wrong".to_string(),
        });
    };

    let expr = match &t.token_type {
        TokenType::False => Expr::Literal(Literal::Bool(false)),
        TokenType::True => Expr::Literal(Literal::Bool(true)),
        TokenType::Nil => Expr::Literal(Literal::Nil),
        TokenType::Number(n) => Expr::Literal(Literal::Number(*n)),
        TokenType::String(s) => Expr::Literal(Literal::String(s.clone())),
        TokenType::LeftParen => {
            let (expr, rest) = expression(rest)?;
            let rest = consume(
                rest,
                TokenType::RightParen,
                "Expected ')' after expression.",
            )?;
            return Ok((Expr::Grouping(Box::new(expr)), rest));
        }
        _ => {
            return Err(error(t, "Expected expression"));
        }
    };
    Ok((expr, rest))
}
