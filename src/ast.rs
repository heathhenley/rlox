use crate::token::Token;

#[derive(Clone, Debug)]
pub enum Expr {
    Literal(Literal),
    Grouping(Box<Expr>),
    Unary {
        op: Token,
        right: Box<Expr>,
    },
    Binary {
        left: Box<Expr>,
        op: Token,
        right: Box<Expr>,
    },
    Logical {
        left: Box<Expr>,
        op: Token,
        right: Box<Expr>,
    },
    Variable {
        name: Token,
    },
    Assign {
        name: Token,
        value: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        paren: Token,
        arguments: Vec<Expr>,
    },
}

#[derive(Debug, Clone)]
pub enum Literal {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
}

#[derive(Clone, Debug)]
pub enum Declaration {
    VariableDecl {
        name: Token,
        initializer: Option<Expr>,
    },
    Stmt(Stmt),
}

#[derive(Clone, Debug)]
pub enum Stmt {
    ExprStmt {
        expr: Expr,
    },
    PrintStmt {
        expr: Expr,
    },
    Block {
        declarations: Vec<Declaration>,
    },
    IfStmt {
        condition: Expr,
        then_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },
    WhileStmt {
        condition: Expr,
        body: Box<Stmt>,
    },
    BreakStmt {
        token: Token,
    },
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::token_type::TokenType;

    fn print(expr: &Expr) -> String {
        match expr {
            Expr::Literal(x) => format!("{x:?}"),
            Expr::Unary { op, right } => format!("({} {})", op.lexeme, print(right)),
            Expr::Grouping(x) => format!("(group {})", print(x)),
            Expr::Binary { left, op, right } | Expr::Logical { left, op, right } => {
                format!("({} {} {})", op.lexeme, print(left), print(right))
            }
            Expr::Variable { name } => format!("{name:?}"),
            Expr::Assign { name, value } => format!("(= {} {})", name, print(value)),
        }
    }

    fn tok(t: TokenType) -> Token {
        // just to test a couple for now
        match t {
            TokenType::Plus => Token {
                token_type: t,
                lexeme: String::from("+"),
                line: 1,
            },
            TokenType::Minus => Token {
                token_type: t,
                lexeme: String::from("-"),
                line: 1,
            },
            TokenType::Bang => Token {
                token_type: t,
                lexeme: String::from("!"),
                line: 1,
            },
            _ => panic!("Not impl"),
        }
    }

    #[test]
    fn print_test() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Literal(Literal::Number(1.0))),
            op: tok(TokenType::Plus),
            right: Box::new(Expr::Literal(Literal::Number(2.0))),
        };
        assert_eq!(print(&expr), "(+ Number(1.0) Number(2.0))");

        let expr2 = Expr::Binary {
            left: Box::new(expr.clone()),
            op: tok(TokenType::Minus),
            right: Box::new(Expr::Literal(Literal::Number(3.0))),
        };
        assert_eq!(print(&expr2), "(- (+ Number(1.0) Number(2.0)) Number(3.0))");

        let expr3 = Expr::Grouping(Box::new(expr));
        let expr4 = Expr::Unary {
            op: tok(TokenType::Bang),
            right: Box::new(expr3),
        };
        assert_eq!(print(&expr4), "(! (group (+ Number(1.0) Number(2.0))))");
    }
}
