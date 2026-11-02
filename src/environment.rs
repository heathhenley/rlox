use std::collections::HashMap;

use crate::{errors::RuntimeError, interpreter::Value, token::Token};

pub struct Environment {
    values: HashMap<String, Value>,
}

impl Environment {
    pub fn new() -> Self {
        Environment {
            values: HashMap::new(),
        }
    }
    pub fn get(&self, token: &Token) -> Result<Value, RuntimeError> {
        match self.values.get(&token.lexeme) {
            Some(v) => Ok(v.clone()),
            None => Err(RuntimeError {
                line: token.line,
                msg: format!("Undefined variable {}", token.lexeme),
            }),
        }
    }
    pub fn put(&mut self, token: &Token, value: Value) {
        let name = token.lexeme.clone();
        self.values.insert(name, value);
    }
}
