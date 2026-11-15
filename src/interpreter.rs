use crate::{
    ast::{Declaration, Expr, Literal, Stmt},
    environment::Environment,
    errors::RuntimeError,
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

pub fn interpret(program: &[Declaration], env: &mut Environment) -> Result<(), RuntimeError> {
    for decl in program {
        execute_decl(decl, env)?;
    }
    Ok(())
}

fn execute_decl(decl: &Declaration, env: &mut Environment) -> Result<(), RuntimeError> {
    match decl {
        Declaration::VariableDecl { name, initializer } => {
            // TODO
            // if init is set evaluate, get value
            let value = match initializer {
                Some(expr) => evaluate(expr, env)?,
                None => Value::Nil,
            };
            env.put(name, value);
            Ok(())
        }
        Declaration::Stmt(s) => {
            execute(s, env)?;
            Ok(())
        }
    }
}

fn execute(stmt: &Stmt, env: &mut Environment) -> Result<(), RuntimeError> {
    match stmt {
        Stmt::PrintStmt { expr } => {
            let v = evaluate(&expr, env)?;
            // TODO: Need display overloads
            println!("{v:?}");
            Ok(())
        }
        Stmt::ExprStmt { expr } => {
            evaluate(&expr, env)?;
            Ok(())
        }
        Stmt::Block { declarations } => {
            // TODO find a better / more rust fitting approach for environments/scope
            let outer = std::mem::take(env);
            let mut inner = Environment::new(Some(Box::new(outer)));
            let res = interpret(declarations, &mut inner);
            // put it back
            *env = *inner
                .enclosing
                .take()
                .expect("should always have an outer env");

            res?;
            Ok(())
        }
        Stmt::IfStmt {
            condition,
            then_branch,
            else_branch,
        } => {
            let mut res = Ok(());
            if is_truthy(&evaluate(condition, env)?) {
                res = interpret(&[Declaration::Stmt(then_branch.as_ref().clone())], env);
            } else if let Some(else_branch) = else_branch {
                res = interpret(&[Declaration::Stmt(else_branch.as_ref().clone())], env);
            };
            res?;
            Ok(())
        }
        Stmt::WhileStmt { condition, body } => {
            while is_truthy(&evaluate(condition, env)?) {
                execute(body, env)?;
            }
            Ok(())
        }
        Stmt::BreakStmt { .. } => todo!("not done yet"),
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

fn evaluate(expr: &Expr, env: &mut Environment) -> Result<Value, RuntimeError> {
    match expr {
        Expr::Variable { name } => env.get(name),
        Expr::Assign {
            name,
            value: value_expr,
        } => {
            let value = evaluate(value_expr, env)?;
            env.assign(name, value.clone())?;
            Ok(value)
        }
        Expr::Literal(l) => match l {
            Literal::Nil => Ok(Value::Nil),
            Literal::Bool(b) => Ok(Value::Bool(*b)),
            Literal::Number(n) => Ok(Value::Number(*n)),
            Literal::String(s) => Ok(Value::String(s.clone())),
        },
        Expr::Grouping(g) => evaluate(g, env),
        Expr::Unary { op, right } => {
            let next = evaluate(right, env)?;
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
            let left = evaluate(left_e, env)?;
            let right = evaluate(right_e, env)?;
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
        Expr::Logical { left, op, right } => {
            let left = evaluate(left, env)?;
            if op.token_type == TokenType::Or {
                if is_truthy(&left) {
                    return Ok(left);
                }
            } else {
                // and
                if !is_truthy(&left) {
                    return Ok(left);
                }
            }
            evaluate(right, env)
        }
    }
}
