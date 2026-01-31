mod lexer;
mod parser;
mod evaluator;

use std::env;
use std::fs;
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 {
        // Run from file
        let filename = &args[1];
        match fs::read_to_string(filename) {
            Ok(source) => run_source(&source),
            Err(e) => eprintln!("Error reading file '{}': {}", filename, e),
        }
    } else {
        // REPL mode
        repl();
    }
}

fn run_source(source: &str) {
    let tokens = match lexer::tokenize(source) {
        Ok(tokens) => tokens,
        Err(e) => {
            eprintln!("Lexer error: {}", e);
            return;
        }
    };

    let ast = match parser::parse(tokens) {
        Ok(ast) => ast,
        Err(e) => {
            eprintln!("Parser error: {}", e);
            return;
        }
    };

    let mut env = evaluator::Environment::new();
    match evaluator::eval_program(&ast, &mut env) {
        Ok(_) => {},
        Err(e) => eprintln!("Runtime error: {}", e),
    }
}

fn repl() {
    println!("Python Interpreter in Rust");
    println!("Type 'exit()' or 'quit()' to exit\n");

    let mut env = evaluator::Environment::new();
    
    loop {
        print!(">>> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                let input = input.trim();
                
                if input.is_empty() {
                    continue;
                }
                
                if input == "exit()" || input == "quit()" {
                    break;
                }

                let tokens = match lexer::tokenize(input) {
                    Ok(tokens) => tokens,
                    Err(e) => {
                        eprintln!("Lexer error: {}", e);
                        continue;
                    }
                };

                let ast = match parser::parse(tokens) {
                    Ok(ast) => ast,
                    Err(e) => {
                        eprintln!("Parser error: {}", e);
                        continue;
                    }
                };

                match evaluator::eval_program(&ast, &mut env) {
                    Ok(value) => {
                        if let Some(v) = value {
                            println!("{}", v);
                        }
                    },
                    Err(e) => eprintln!("Runtime error: {}", e),
                }
            }
            Err(e) => {
                eprintln!("Error reading input: {}", e);
                break;
            }
        }
    }
}
