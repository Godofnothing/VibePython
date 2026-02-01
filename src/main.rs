mod lexer;
mod parser;
mod evaluator;

use std::io::{self, Write};
use lexer::Lexer;
use parser::Parser;
use evaluator::{eval, Environment, Object};

fn main() {
    println!("Hello! This is the Python Interpreter in Rust!");
    println!("Feel free to type in commands");

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut env = Environment::new();

    loop {
        print!(">> ");
        stdout.flush().unwrap();

        let mut input = String::new();
        match stdin.read_line(&mut input) {
            Ok(0) => return, // EOF
            Ok(_) => {
                let l = Lexer::new(input);
                let mut p = Parser::new(l);
                let program = p.parse_program();

                if !p.errors.is_empty() {
                    print_parser_errors(p.errors);
                    continue;
                }

                for stmt in program {
                    let evaluated = eval(&stmt, &mut env);
                    if let Object::ReturnValue(val) = evaluated {
                         println!("{}", val);
                    } else if let Object::Error(msg) = evaluated {
                        println!("{}", msg);
                    } else if evaluated != Object::Null {
                         println!("{}", evaluated);
                    }
                }
            }
            Err(error) => {
                println!("error: {}", error);
                return;
            }
        }
    }
}

fn print_parser_errors(errors: Vec<String>) {
    println!("Whoops! We ran into some monkey business here!");
    println!(" parser errors:");
    for msg in errors {
        println!("\t{}", msg);
    }
}
