use crate::{
    ast::{Declaration, Expr, Literal, Stmt},
    token::Token,
    token_type::TokenType,
};

//TODO should this live here?
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
}

#[derive(Debug)]
pub struct RuntimeError {
    pub line: usize,
    pub msg: String,
}

pub fn interpret(program: &[Declaration]) -> Result<(), RuntimeError> {
    match program {
        [Declaration::Stmt(s), rest @ ..] => {
            match s {
                Stmt::PrintStmt { expr } => {
                    let v = evaluate(&expr)?;
                    // TODO: Need display overloads
                    println!("{v:?}");
                    interpret(rest)
                }
                Stmt::ExprStmt { expr } => {
                    evaluate(&expr)?;
                    interpret(rest)
                }
            }
        }
        [Declaration::VariableDecl { name, initializer }, rest @ ..] => {
            // TODO
            // if init is set evaluate, get value
            // store somewhere
            interpret(rest)
        }
        [] => Ok(()),
    }
}

fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Number(_) => true,
        Value::String(_) => true,
        Value::Bool(b) => *b,
        Value::Nil => false,
    }
}

fn is_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => {
            // trying to match lox impl - will probably switch later (IEEE)
            a.is_nan() && b.is_nan() || a.to_bits() == b.to_bits()
        }
        (a, b) => a == b,
    }
}

fn numbers(left: &Value, right: &Value, op: &Token) -> Result<(f64, f64), RuntimeError> {
    match (left, right) {
        (Value::Number(l), Value::Number(r)) => Ok((*l, *r)),
        _ => Err(RuntimeError {
            line: op.line,
            msg: format!("Operands to '{:?}' must be numbers", op.token_type),
        }),
    }
}

fn evaluate(expr: &Expr) -> Result<Value, RuntimeError> {
    match expr {
        Expr::Literal(l) => match l {
            Literal::Nil => Ok(Value::Nil),
            Literal::Bool(b) => Ok(Value::Bool(*b)),
            Literal::Number(n) => Ok(Value::Number(*n)),
            Literal::String(s) => Ok(Value::String(s.clone())),
        },
        Expr::Grouping(g) => evaluate(g),
        Expr::Unary { op, right } => {
            let next = evaluate(right)?;
            match (&op.token_type, next) {
                (TokenType::Bang, val) => Ok(Value::Bool(!is_truthy(&val))),
                (TokenType::Minus, Value::Number(num)) => Ok(Value::Number(-num)),
                (TokenType::Minus, v) => Err(RuntimeError {
                    line: op.line,
                    msg: format!("Must be a number, v: {:?}", v),
                }),
                _ => unreachable!("Something is wrong - unexpected unary op."),
            }
        }
        Expr::Binary {
            left: left_e,
            op,
            right: right_e,
        } => {
            let left = evaluate(left_e)?;
            let right = evaluate(right_e)?;
            let res = match &op.token_type {
                TokenType::BangEqual => Value::Bool(!is_equal(&left, &right)),
                TokenType::EqualEqual => Value::Bool(is_equal(&left, &right)),
                TokenType::Plus => match (&left, &right) {
                    (Value::String(a), Value::String(b)) => Value::String(format!("{a}{b}")),
                    (Value::Number(a), Value::Number(b)) => Value::Number(a + b),
                    (a, b) => {
                        return Err(RuntimeError {
                            line: op.line,
                            msg: format!(
                                "Operands to '+' must be numbers or strings, got: {a:?}, {b:?}"
                            ),
                        });
                    }
                },
                other => {
                    let (a, b) = numbers(&left, &right, &op)?;
                    match &other {
                        TokenType::Minus => Value::Number(a - b),
                        TokenType::Slash => Value::Number(a / b),
                        TokenType::Star => Value::Number(a * b),
                        TokenType::Greater => Value::Bool(a > b),
                        TokenType::GreaterEqual => Value::Bool(a >= b),
                        TokenType::Less => Value::Bool(a < b),
                        TokenType::LessEqual => Value::Bool(a <= b),
                        _ => unreachable!("Something is wrong, unsupported binop?"),
                    }
                }
            };
            Ok(res)
        }
    }
}
