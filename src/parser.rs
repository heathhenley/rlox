use crate::ast::{self, Expr, Literal};
use crate::token::Token;
use crate::token_type::TokenType::{self, False};

pub fn parse(tokens: &[Token]) -> ast::Expr {
    expression(tokens).0
}

fn expression(tokens: &[Token]) -> (ast::Expr, &[Token]) {
    equality(tokens)
}

fn bin_op(
    tokens: &[Token],
    match_f: impl Fn(&TokenType) -> bool,
    next_rule: impl Fn(&[Token]) -> (ast::Expr, &[Token]),
) -> (ast::Expr, &[Token]) {
    let (mut expr, mut rest) = next_rule(tokens);
    loop {
        match rest {
            [t, after @ ..] if match_f(&t.token_type) => {
                let (right, new_rest) = next_rule(after);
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
    (expr, rest)
}

fn equality(tokens: &[Token]) -> (ast::Expr, &[Token]) {
    bin_op(
        tokens,
        |t| matches!(t, TokenType::EqualEqual | TokenType::BangEqual),
        comparison,
    )
}

fn comparison(tokens: &[Token]) -> (ast::Expr, &[Token]) {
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

fn term(tokens: &[Token]) -> (ast::Expr, &[Token]) {
    bin_op(
        tokens,
        |t| matches!(t, TokenType::Plus | TokenType::Minus),
        factor,
    )
}

fn factor(tokens: &[Token]) -> (ast::Expr, &[Token]) {
    bin_op(
        tokens,
        |t| matches!(t, TokenType::Slash | TokenType::Star),
        unary,
    )
}

fn unary(tokens: &[Token]) -> (ast::Expr, &[Token]) {
    match tokens {
        [op, after @ ..] if matches!(op.token_type, TokenType::Bang | TokenType::Minus) => {
            let (right, rest) = unary(after);
            (
                Expr::Unary {
                    op: op.clone(),
                    right: Box::new(right),
                },
                rest,
            )
        }
        _ => primary(tokens),
    }
}

fn take_while(tokens: &[Token], pred: impl Fn(&Token) -> bool) -> (&[Token], &[Token]) {
    let end = tokens.iter().position(|t| !pred(t)).unwrap_or(tokens.len());
    (&tokens[..end], &tokens[end..])
}

fn primary(tokens: &[Token]) -> (ast::Expr, &[Token]) {
    match tokens {
        [
            Token {
                token_type: TokenType::False,
                ..
            },
            after @ ..,
        ] => (Expr::Literal(Literal::Bool(false)), after),
        [
            Token {
                token_type: TokenType::True,
                ..
            },
            after @ ..,
        ] => (Expr::Literal(Literal::Bool(true)), after),
        [
            Token {
                token_type: TokenType::Number(n),
                ..
            },
            after @ ..,
        ] => (Expr::Literal(Literal::Number(n.clone())), after),
        [
            Token {
                token_type: TokenType::String(s),
                ..
            },
            after @ ..,
        ] => (Expr::Literal(Literal::String(s.clone())), after),
        [
            Token {
                token_type: TokenType::Nil,
                ..
            },
            after @ ..,
        ] => (Expr::Literal(Literal::Nil), after),
        [
            Token {
                token_type: TokenType::LeftParen,
                ..
            },
            after @ ..,
        ] => {
            let (expr, rest) = expression(after);
            // take while not )
            let (_, rest) = take_while(rest, |t| t.token_type != TokenType::RightParen);
            (Expr::Grouping(Box::new(expr)), rest)
        }
        _ => panic!("Syntax error"),
    }
}
