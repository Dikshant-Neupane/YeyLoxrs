mod tokenizer;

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
    let exit_code;

    match command.as_str() {
        "tokenize" => {
            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                eprintln!("Failed to read file {}", filename);
                String::new()
            });

            if file_contents.is_empty() {
                println!("EOF  null");
                exit(ExitCode::Success as i32);
            }

            let tokens;
            (tokens, exit_code) = tokenizer::tokenize(file_contents);

            for token in tokens {
                println!("{}", token);
            }
            println!("EOF  null");
        }
        _ => {
            exit_code = ExitCode::UnknownCommand;
            eprintln!("Unknown command: {}", command);
        }
    }

    exit(exit_code as i32);
}
