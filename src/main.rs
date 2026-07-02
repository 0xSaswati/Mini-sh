mod ast;
mod lexer;
mod parser;
mod builtins;
mod executor;

use std::io::{self, Write};

use lexer::lex;
use parser::parse;
use executor::execute_pipeline;

fn main() {

    loop {

        print!("mini-shell> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        let tokens = match lex(input) {
            Ok(t) => t,
            Err(e) => {
                println!("{}", e);
                continue;
            }
        };

        let pipeline = match parse(tokens) {
            Ok(p) => p,
            Err(e) => {
                println!("{}", e);
                continue;
            }
        };

        execute_pipeline(&pipeline);
    }
}