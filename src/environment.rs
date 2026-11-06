use std::collections::HashMap;

use crate::{errors::RuntimeError, interpreter::Value, token::Token};

#[derive(Default)]
pub struct Environment {
    values: HashMap<String, Value>,
    pub enclosing: Option<Box<Environment>>,
}

impl Environment {
    pub fn new(enclosing: Option<Box<Environment>>) -> Self {
        Environment {
            values: HashMap::new(),
            enclosing: enclosing,
        }
    }
    pub fn get(&self, token: &Token) -> Result<Value, RuntimeError> {
        match self.values.get(&token.lexeme) {
            Some(v) => Ok(v.clone()),
            None => match &self.enclosing {
                Some(encl) => encl.get(token),
                None => Err(RuntimeError {
                    line: token.line,
                    msg: format!("Undefined variable {}", token.lexeme),
                }),
            },
        }
    }
    pub fn put(&mut self, token: &Token, value: Value) {
        let name = token.lexeme.clone();
        self.values.insert(name, value);
    }

    pub fn assign(&mut self, token: &Token, value: Value) -> Result<(), RuntimeError> {
        if self.values.contains_key(&token.lexeme) {
            self.put(token, value);
            return Ok(());
        }
        if let Some(enc) = &mut self.enclosing {
            return enc.assign(token, value);
        }
        Err(RuntimeError {
            line: token.line,
            msg: format!("Undefined variable '{}'", token.lexeme),
        })
    }
}
