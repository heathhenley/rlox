use crate::{
    ast::{Expr, Literal},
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

fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Number(_) => true,
        Value::String(_) => true,
        Value::Bool(b) => *b,
        Value::Nil => false,
    }
}

fn negate(value: &Value) -> Option<Value> {
    match value {
        Value::Number(n) => Some(Value::Number(-(*n))),
        _ => None,
    }
}

fn is_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a == b,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::String(a), Value::String(b)) => a == b,
        (a, b) => match (a, b) {
            (Value::Nil, Value::Nil) => true,
            (Value::Nil, _) => false,
            _ => false,
        },
    }
}

pub fn evaluate(expr: &Expr) -> Result<Value, RuntimeError> {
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
            match op.token_type {
                TokenType::Bang => Ok(Value::Bool(!is_truthy(&next))),
                TokenType::Minus => match negate(&next) {
                    Some(next_) => Ok(next_),
                    None => Err(RuntimeError {
                        line: op.line,
                        msg: "Could not negate".to_string(),
                    }),
                },
                _ => Err(RuntimeError {
                    line: op.line,
                    msg: "Unexpected unary op".to_string(),
                }),
            }
        }
        Expr::Binary {
            left: left_e,
            op,
            right: right_e,
        } => {
            let left = evaluate(left_e)?;
            let right = evaluate(right_e)?;
            let res = match (left, &op.token_type, right) {
                (Value::Number(a), TokenType::Minus, Value::Number(b)) => Value::Number(a - b),
                (Value::Number(a), TokenType::Plus, Value::Number(b)) => Value::Number(a + b),
                (Value::Number(a), TokenType::Slash, Value::Number(b)) => {
                    if b == 0.0 {
                        return Err(RuntimeError {
                            line: op.line,
                            msg: "Divide by zero".to_string(),
                        });
                    }
                    Value::Number(a / b)
                }
                (Value::Number(a), TokenType::Star, Value::Number(b)) => Value::Number(a * b),
                (Value::Number(a), TokenType::Greater, Value::Number(b)) => Value::Bool(a > b),
                (Value::Number(a), TokenType::GreaterEqual, Value::Number(b)) => {
                    Value::Bool(a >= b)
                }
                (Value::Number(a), TokenType::Less, Value::Number(b)) => Value::Bool(a < b),
                (Value::Number(a), TokenType::LessEqual, Value::Number(b)) => Value::Bool(a <= b),
                (Value::String(a), TokenType::Plus, Value::String(b)) => {
                    Value::String(format!("{a}{b}"))
                }
                (a, TokenType::BangEqual, b) => Value::Bool(!is_equal(&a, &b)),
                (a, TokenType::EqualEqual, b) => Value::Bool(is_equal(&a, &b)),
                (a, _, b) => {
                    return Err(RuntimeError {
                        line: op.line,
                        msg: format!(
                            "Binary op '{:?}' not implemented for {a:?} and {b:?}",
                            op.token_type
                        ),
                    });
                }
            };
            Ok(res)
        }
    }
}
