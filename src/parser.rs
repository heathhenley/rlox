use crate::ast::{Declaration, Expr, Literal, Stmt};
use crate::checker;
use crate::token::Token;
use crate::token_type::TokenType;

#[derive(Debug)]
pub struct ParseError {
    pub line: usize,
    pub msg: String,
}

/*#[derive(Debug, Clone, Copy, Default)]
struct Ctx {
    in_loop: bool,
}*/

type ParseResult<'a> = Result<(Expr, &'a [Token]), ParseError>;

fn at_eof(tokens: &[Token]) -> bool {
    match tokens {
        [first, ..] => first.token_type == TokenType::Eof,
        [] => unreachable!("should have eof (scanner adds)"),
    }
}

// todo use for eof? can use a bunch of places too
fn check(tokens: &[Token], token_type: TokenType) -> bool {
    match tokens {
        [first, ..] => first.token_type == token_type,
        [] => false,
    }
}

pub fn parse(tokens: &[Token]) -> Result<(Vec<Declaration>, &[Token]), Vec<ParseError>> {
    let mut statements = Vec::new();
    let mut rest = tokens;
    let mut errors = Vec::new();
    while !at_eof(rest) {
        let (stmt, r) = declaration(&rest);
        match stmt {
            Ok(s) => statements.push(s),
            Err(e) => errors.push(e),
        }
        rest = r;
    }

    // checking for things that were harder to check in line
    if let Some(e) = checker::check(&statements).err() {
        errors.push(e);
    }
    if errors.is_empty() {
        return Ok((statements, rest));
    }
    Err(errors)
}

fn declaration(tokens: &[Token]) -> (Result<Declaration, ParseError>, &[Token]) {
    let res = match tokens {
        [t, rest @ ..] if t.token_type == TokenType::Var => var_decl(rest),
        _ => statement(tokens).map(|(s, r)| (Declaration::Stmt(s), r)),
    };
    match res {
        Ok((decl, rest)) => (Ok(decl), rest),
        Err(e) => (Err(e), synchronize(tokens)),
    }
}

fn var_decl(tokens: &[Token]) -> Result<(Declaration, &[Token]), ParseError> {
    let mut rest;
    let first;
    let name;
    (name, rest) = consume(tokens, TokenType::Identifier, "Expected variable name")?;
    (first, rest) = rest.split_first().unwrap_or_else(|| {
        unreachable!("hopefully...");
    });
    let mut initializer = None;
    if first.token_type == TokenType::Equal {
        let init;
        (init, rest) = expression(&rest)?;
        initializer = Some(init);
    };
    let (_, rest) = consume(
        rest,
        TokenType::Semicolon,
        "Expected ';' after var declaration",
    )?;
    Ok((
        Declaration::VariableDecl {
            name,
            initializer: initializer,
        },
        rest,
    ))
}

fn statement(tokens: &[Token]) -> Result<(Stmt, &[Token]), ParseError> {
    use TokenType::*;
    match tokens {
        [
            Token {
                token_type: Print, ..
            },
            rest @ ..,
        ] => print_statement(rest),
        [
            Token {
                token_type: LeftBrace,
                ..
            },
            rest @ ..,
        ] => block(rest).map(|(d, r)| (Stmt::Block { declarations: d }, r)),
        [
            Token {
                token_type: While, ..
            },
            rest @ ..,
        ] => while_statement(rest),
        [Token { token_type: If, .. }, rest @ ..] => if_statement(rest),
        [
            Token {
                token_type: For, ..
            },
            rest @ ..,
        ] => for_statement(rest),
        [
            Token {
                token_type: Break, ..
            },
            ..,
        ] => break_statement(tokens),
        _ => expression_statement(tokens),
    }
}

fn break_statement(tokens: &[Token]) -> Result<(Stmt, &[Token]), ParseError> {
    let Some((t, tokens)) = tokens.split_first() else {
        unreachable!("statement already matched break and has an eof at least")
    };
    let (_, tokens) = consume(
        tokens,
        TokenType::Semicolon,
        "Expected semicolon after break",
    )?;
    Ok((Stmt::BreakStmt { token: t.clone() }, tokens))
}

fn print_statement(tokens: &[Token]) -> Result<(Stmt, &[Token]), ParseError> {
    let (expr, rest) = expression(tokens)?;
    let (_, rest) = consume(rest, TokenType::Semicolon, "Expected semicolon")?;
    Ok((Stmt::PrintStmt { expr: expr }, rest))
}

fn expression_statement(tokens: &[Token]) -> Result<(Stmt, &[Token]), ParseError> {
    let (expr, rest) = expression(tokens)?;
    let (_, rest) = consume(rest, TokenType::Semicolon, "Expected semicolon")?;
    Ok((Stmt::ExprStmt { expr: expr }, rest))
}

fn if_statement(tokens: &[Token]) -> Result<(Stmt, &[Token]), ParseError> {
    let (_, rest) = consume(tokens, TokenType::LeftParen, "Expected '(' after 'if'")?;
    let (condition, rest) = expression(rest)?;
    let (_, rest) = consume(
        rest,
        TokenType::RightParen,
        "Expected ')' after 'if' condition",
    )?;
    let (then_branch, rest) = statement(rest)?;

    let (else_branch, remaining) = if check(rest, TokenType::Else) {
        let (branch, after) = statement(&rest[1..])?;
        (Some(Box::new(branch)), after)
    } else {
        (None, rest)
    };
    Ok((
        Stmt::IfStmt {
            condition,
            then_branch: Box::new(then_branch),
            else_branch: else_branch,
        },
        remaining,
    ))
}

fn while_statement(tokens: &[Token]) -> Result<(Stmt, &[Token]), ParseError> {
    let (_, rest) = consume(tokens, TokenType::LeftParen, "Expected '(' after 'while'")?;
    let (condition, rest) = expression(rest)?;
    let (_, rest) = consume(
        rest,
        TokenType::RightParen,
        "Expected ')' after 'while' condition",
    )?;
    let (body, rest) = statement(rest)?;
    Ok((
        Stmt::WhileStmt {
            condition,
            body: Box::new(body),
        },
        rest,
    ))
}

fn for_statement(tokens: &[Token]) -> Result<(Stmt, &[Token]), ParseError> {
    let (_, tokens) = consume(tokens, TokenType::LeftParen, "Expected '(' after 'for'")?;

    let (init, tokens) = match tokens.first().map(|t| &t.token_type) {
        Some(TokenType::Semicolon) => (None, &tokens[1..]),
        Some(TokenType::Var) => {
            let (init, tokens) = var_decl(&tokens[1..])?;
            (Some(init), tokens)
        }
        _ => {
            let (stmt, tokens) = expression_statement(tokens)?;
            (Some(Declaration::Stmt(stmt)), tokens)
        }
    };

    let (condition, tokens) = if !check(tokens, TokenType::Semicolon) {
        let (condition, tokens) = expression(tokens)?;
        (Some(condition), tokens)
    } else {
        (None, tokens)
    };

    let (_, tokens) = consume(
        tokens,
        TokenType::Semicolon,
        "expected ';' after loop condition",
    )?;

    let (increment, tokens) = if !check(tokens, TokenType::RightParen) {
        let (increment, rest) = expression(tokens)?;
        (Some(increment), rest)
    } else {
        (None, tokens)
    };

    let (_, tokens) = consume(
        tokens,
        TokenType::RightParen,
        "expected ')' after 'for' clauses",
    )?;

    let (body, rest) = statement(tokens)?;

    let body = if let Some(increment) = increment {
        Stmt::Block {
            declarations: vec![
                Declaration::Stmt(body),
                Declaration::Stmt(Stmt::ExprStmt { expr: increment }),
            ],
        }
    } else {
        body
    };

    let condition = condition.unwrap_or(Expr::Literal(Literal::Bool(true)));

    let body = Stmt::WhileStmt {
        condition,
        body: Box::new(body),
    };

    let body = if let Some(init) = init {
        Stmt::Block {
            declarations: vec![init, Declaration::Stmt(body)],
        }
    } else {
        body
    };
    Ok((body, rest))
}

fn block(tokens: &[Token]) -> Result<(Vec<Declaration>, &[Token]), ParseError> {
    let mut declarations = Vec::new();
    let mut rest = tokens;
    while !check(rest, TokenType::Eof) && !check(rest, TokenType::RightBrace) {
        let decl;
        (decl, rest) = declaration(rest);
        declarations.push(decl?);
    }
    (_, rest) = consume(rest, TokenType::RightBrace, "Expect '}' after block.")?;
    Ok((declarations, rest))
}

pub fn synchronize(tokens: &[Token]) -> &[Token] {
    let Some((t, rest)) = tokens.split_first() else {
        return tokens;
    };
    if t.token_type == TokenType::Eof {
        return tokens;
    }
    if t.token_type == TokenType::Semicolon {
        return rest;
    };
    let end = rest
        .iter()
        .position(|t| {
            matches!(
                t.token_type,
                TokenType::Class
                    | TokenType::Fun
                    | TokenType::For
                    | TokenType::If
                    | TokenType::Print
                    | TokenType::While
                    | TokenType::Var
                    | TokenType::Eof
                    | TokenType::Return
            )
        })
        .unwrap_or(rest.len());
    &rest[end..]
}

fn expression(tokens: &[Token]) -> ParseResult<'_> {
    assignment(tokens)
}

fn or(tokens: &[Token]) -> ParseResult<'_> {
    let (mut expr, mut rest) = and(tokens)?;

    loop {
        let Some((op, after)) = rest.split_first() else {
            unreachable!("unexpected end of tokens")
        };
        if op.token_type != TokenType::Or {
            break;
        }
        let right;
        (right, rest) = and(after)?;
        expr = Expr::Logical {
            left: Box::new(expr),
            op: op.clone(),
            right: Box::new(right),
        }
    }
    Ok((expr, rest))
}

fn and(tokens: &[Token]) -> ParseResult<'_> {
    let (mut expr, mut rest) = equality(tokens)?;

    loop {
        let Some((op, after)) = rest.split_first() else {
            unreachable!("unexpected end of tokens")
        };
        if op.token_type != TokenType::And {
            break;
        }
        let right;
        (right, rest) = equality(after)?;
        expr = Expr::Logical {
            left: Box::new(expr),
            op: op.clone(),
            right: Box::new(right),
        }
    }
    Ok((expr, rest))
}

fn assignment(tokens: &[Token]) -> ParseResult<'_> {
    let (expr, rest) = or(tokens)?;

    let (first, after) = rest.split_first().unwrap_or_else(|| {
        unreachable!("hopefully...");
    });
    if first.token_type == TokenType::Equal {
        let (value, rest) = assignment(after)?;

        match expr {
            Expr::Variable { name } => {
                return Ok((
                    Expr::Assign {
                        name,
                        value: Box::new(value),
                    },
                    rest,
                ));
            }
            _ => {
                return Err(ParseError {
                    line: first.line,
                    msg: "invalid assignment target".to_string(),
                });
            }
        };
    }
    Ok((expr, rest))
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
        _ => call(tokens),
    }
}

fn call(tokens: &[Token]) -> ParseResult<'_> {
    let (mut expr, mut tokens) = primary(tokens)?;

    // note: loop is for later (properties on objects) according to book
    loop {
        match tokens {
            [
                Token {
                    token_type: TokenType::LeftParen,
                    ..
                },
                rest @ ..,
            ] => {
                // finish call
                (expr, tokens) = finish_call(expr, rest)?;
            }
            _ => break,
        }
    }
    Ok((expr, tokens))
}

fn finish_call(callee: Expr, tokens: &[Token]) -> ParseResult<'_> {
    let mut args = Vec::new();
    let mut tokens = tokens;
    let mut expr;
    if !check(tokens, TokenType::RightParen) {
        loop {
            (expr, tokens) = expression(tokens)?;
            args.push(expr);
            if check(tokens, TokenType::Comma) {
                tokens = &tokens[1..];
            } else {
                break;
            }
        }
    }
    let (paren, tokens) = consume(tokens, TokenType::RightParen, "Expect ')' after arguments.")?;
    Ok((
        Expr::Call {
            callee: Box::new(callee),
            paren,
            arguments: args,
        },
        tokens,
    ))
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
) -> Result<(Token, &'a [Token]), ParseError> {
    match tokens {
        [t, after @ ..] if t.token_type == expected => Ok((t.clone(), after)),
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
            let (_, rest) = consume(
                rest,
                TokenType::RightParen,
                "Expected ')' after expression.",
            )?;
            return Ok((Expr::Grouping(Box::new(expr)), rest));
        }
        TokenType::Identifier => Expr::Variable { name: t.clone() },
        _ => {
            return Err(error(t, "Expected expression"));
        }
    };
    Ok((expr, rest))
}
