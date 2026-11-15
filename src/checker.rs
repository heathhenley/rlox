use crate::{
    ast::{Declaration, Stmt},
    parser::ParseError,
};

#[derive(Debug, Clone, Copy)]
struct Ctx {
    in_loop: bool,
}

pub fn check(decl: &[Declaration]) -> Result<(), ParseError> {
    check_decls(decl, Ctx { in_loop: false })
}

fn check_decls(decl: &[Declaration], ctx: Ctx) -> Result<(), ParseError> {
    decl.iter().try_for_each(|d| match d {
        Declaration::Stmt(s) => check_stmt(s, ctx),
        Declaration::VariableDecl { .. } => Ok(()),
    })
}

fn check_stmt(stmt: &Stmt, ctx: Ctx) -> Result<(), ParseError> {
    match stmt {
        Stmt::ExprStmt { .. } | Stmt::PrintStmt { .. } => Ok(()),
        Stmt::BreakStmt { token } => {
            if !ctx.in_loop {
                return Err(ParseError {
                    line: token.line,
                    msg: "break outside of loop".to_string(),
                });
            }
            Ok(())
        }
        Stmt::Block { declarations } => check_decls(declarations, ctx),
        Stmt::IfStmt {
            then_branch,
            else_branch,
            ..
        } => {
            check_stmt(then_branch, ctx)?;
            else_branch
                .as_deref()
                .map_or(Ok(()), |els| check_stmt(els, ctx))
        }
        Stmt::WhileStmt { body, .. } => check_stmt(
            body,
            Ctx {
                in_loop: true,
                ..ctx
            },
        ),
    }
}
