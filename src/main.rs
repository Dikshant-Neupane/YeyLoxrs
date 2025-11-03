mod parser;
mod tokenizer;

use crate::parser::Parser;
use crate::tokenizer::{tokenize, Token};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::exit;

enum ExitCode {
    Success = 0,
    SyntaxError = 65,
    // RuntimeError = 70,
    UnknownCommand = 127,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        writeln!(io::stderr(), "Usage: {} tokenize <filename>", args[0]).unwrap();
        return;
    }

    let command = &args[1];
    let filename = &args[2];
    let debug = if args.len() > 3 && args[3] == "--debug" {
        true
    } else {
        false
    };
    let mut exit_code;

    let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
        eprintln!("Failed to read file {}", filename);
        String::new()
    });

    match command.as_str() {
        "tokenize" => {
            if file_contents.is_empty() {
                println!("{}", Token::EOF);
                exit(ExitCode::Success as i32);
            }

            let tokens;
            (tokens, exit_code) = tokenize(file_contents, debug);

            if debug {
                for token in tokens {
                    println!("{}", token);
                }
            } else {
                println!("Tokens: {:?}", tokens);
            }
        }

        "parse" => {
            let tokens;
            (tokens, exit_code) = tokenize(file_contents, false);

            let mut parser = Parser::new(tokens);

            print!("{}", parser.parse().unwrap());
        }

        _ => {
            exit_code = ExitCode::UnknownCommand;
            eprintln!("Unknown command: {}", command);
        }
    }

    exit(exit_code as i32);
}
