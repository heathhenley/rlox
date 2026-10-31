use std::{
    env, fs,
    io::{self, BufRead, Write},
    process,
};

mod ast;
mod interpret;
mod parser;
mod token;
mod token_type;
mod tokenizer;
use tokenizer::tokenize;

use crate::ast::print;

const SYS_USAGE_ERROR: i32 = 64;
const SYS_IO_ERROR: i32 = 74;

struct Lox {
    had_error: bool,
}

impl Lox {
    fn new() -> Self {
        Lox { had_error: false }
    }

    fn run(&mut self, source: &str) {
        let (tokens, errs) = tokenize(source);
        self.had_error = !errs.is_empty();
        errs.into_iter().for_each(|e| eprintln!("[tokenizer] {e}"));
        //tokens.iter().for_each(|t| println!("{t}"));

        let ast = match parser::parse(&tokens) {
            Ok((ast, _)) => {
                let s = print(&ast);
                println!("[ast] {s}");
                ast
            }
            Err(e) => {
                eprintln!("[parser] {}, on line {}", e.msg, e.line);
                self.had_error = true;
                return;
            }
        };
        match interpret::evaluate(&ast) {
            Ok(v) => println!("Result: {v:?}"),
            Err(e) => {
                eprintln!("[interp] {}, on line {}", e.msg, e.line);
                self.had_error = true;
            }
        }
    }

    fn run_file(&mut self, path: &str) {
        let source = fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("could not read {path}: {e}");
            process::exit(SYS_IO_ERROR);
        });
        self.run(&source);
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
