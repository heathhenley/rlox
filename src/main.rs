use std::{
    env, fs,
    io::{self, BufRead, Write},
    process,
};

mod ast;
mod checker;
mod environment;
mod errors;
mod interpreter;
mod parser;
mod token;
mod token_type;
mod tokenizer;
use tokenizer::tokenize;

use crate::environment::Environment;

//use crate::ast::print;

const SYS_USAGE_ERROR: i32 = 64;
const SYS_IO_ERROR: i32 = 74;
const SYS_RUNTIME_ERROR: i32 = 70;

struct Lox {
    had_error: bool,
    had_runtime_error: bool,
    environment: Environment,
}

impl Lox {
    fn new() -> Self {
        Lox {
            had_error: false,
            had_runtime_error: false,
            environment: Environment::new(None),
        }
    }

    fn run(&mut self, source: &str) {
        let (tokens, errs) = tokenize(source);
        self.had_error = !errs.is_empty();
        errs.into_iter().for_each(|e| eprintln!("[tokenizer] {e}"));
        tokens.iter().for_each(|t| println!("{t}"));

        let program = match parser::parse(&tokens) {
            Ok((s, _)) => {
                s.iter().for_each(|s| println!("[parser] {s:?}"));
                s
            }
            Err(errors) => {
                self.had_error = true;
                errors.iter().for_each(|e| {
                    eprintln!("[parser] {}, on line {}", e.msg, e.line);
                });
                return;
            }
        };
        interpreter::interpret(&program, &mut self.environment)
            .map_err(|e| {
                eprintln!("[interp] {}, on line {}", e.msg, e.line);
                self.had_runtime_error = true;
            })
            .ok();
    }

    fn run_file(&mut self, path: &str) {
        let source = fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("could not read {path}: {e}");
            process::exit(SYS_IO_ERROR);
        });
        self.run(&source);
        if self.had_runtime_error {
            eprintln!("runtime error");
            process::exit(SYS_RUNTIME_ERROR);
        }
    }

    fn run_prompt(&mut self) {
        let stdin = io::stdin();
        let mut line = String::new();

        loop {
            print!("> ");
            io::stdout().flush().unwrap();
            line.clear();
            match stdin.lock().read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => self.run(&line),
                Err(e) => {
                    eprintln!("Error reading input: {e}");
                    break;
                }
            }
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut lox = Lox::new();

    match args.len() {
        n if n > 2 => {
            println!("Usage: rlox [script]");
            process::exit(SYS_USAGE_ERROR);
        }
        2 => lox.run_file(&args[1]),
        _ => lox.run_prompt(),
    }
}
