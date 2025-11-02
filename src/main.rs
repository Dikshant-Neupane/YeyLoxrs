use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::exit;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        writeln!(io::stderr(), "Usage: {} tokenize <filename>", args[0]).unwrap();
        return;
    }

    let command = &args[1];
    let filename = &args[2];

    match command.as_str() {
        "tokenize" => {
            // You can use print statements as follows for debugging, they'll be visible when running tests.
            writeln!(io::stderr(), "Logs from your program will appear here!").unwrap();

            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                writeln!(io::stderr(), "Failed to read file {}", filename).unwrap();
                String::new()
            });

            let mut exit_code = 0;
            if !file_contents.is_empty() {
                let chars = file_contents.chars();

                let mut line = 1;
                let mut last_char = '~';
                let mut skip_next = false;
                chars.for_each(|c: char| {
                    if last_char == '=' && !skip_next {
                        if (c != '=') {
                            println!("EQUAL = null");
                        } else {
                            println!("EQUAL_EQUAL == null");
                            skip_next = true;
                        }
                    } else {
                        skip_next = false;
                    }

                    match c {
                        '(' => println!("LEFT_PAREN ( null"),
                        ')' => println!("RIGHT_PAREN ) null"),
                        '{' => println!("LEFT_BRACE {{ null"),
                        '}' => println!("RIGHT_BRACE }} null"),
                        ',' => println!("COMMA , null"),
                        '.' => println!("DOT . null"),
                        '-' => println!("MINUS - null"),
                        '+' => println!("PLUS + null"),
                        ';' => println!("SEMICOLON ; null"),
                        '*' => println!("STAR * null"),
                        '=' => {}
                        '\n' => {
                            line += 1;
                        }
                        _ => {
                            eprintln!("[line {}] Error: Unexpected character: {}", line, c);
                            exit_code = 65; // lexical error
                        }
                    }

                    last_char = c;
                });
                println!("EOF  null");
            } else {
                println!("EOF  null"); // Placeholder, replace this line when implementing the scanner
            }
            exit(exit_code);
        }
        _ => {
            writeln!(io::stderr(), "Unknown command: {}", command).unwrap();
            return;
        }
    }
}
