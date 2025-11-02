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
                let mut chars = file_contents.chars().into_iter().peekable();
                let mut line = 1;

                while let Some(c) = chars.next() {
                    // Identifiers and Reserved Words
                    if c.is_alphabetic() || c == '_' {
                        let mut iden = String::new();
                        iden.push(c);
                        while !chars.peek().is_none()
                            && (chars.peek().unwrap().is_alphanumeric()
                                || chars.peek().unwrap() == &'_')
                        {
                            iden.push(chars.next().unwrap());
                        }

                        let keywords = vec![
                            "and", "class", "else", "false", "for", "fun", "if", "nil", "or",
                            "print", "return", "super", "this", "true", "var", "while",
                        ];
                        if keywords.contains(&iden.as_str()) {
                            println!("{} {} null", &iden.to_uppercase(), &iden);
                        } else {
                            println!("IDENTIFIER {} null", iden);
                        }
                        continue;
                    }

                    // Numbers
                    if c.is_numeric() {
                        let mut n = String::new();
                        let mut no_n_after_dot = false;
                        n.push(c);
                        while !chars.peek().is_none()
                            && (chars.peek().unwrap().is_numeric() || chars.peek() == Some(&'.'))
                        {
                            if (chars.peek() == Some(&'.')) {
                                chars.next();
                                if (chars.peek().is_none() || !chars.peek().unwrap().is_numeric()) {
                                    no_n_after_dot = true;
                                    continue;
                                }
                                n.push('.');
                            }
                            n.push(chars.next().unwrap());
                        }
                        let num: f64 = n.parse().unwrap();
                        println!("NUMBER {} {:?}", n, num);
                        if no_n_after_dot {
                            println!("DOT . null");
                        }
                        continue;
                    }

                    // Others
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

                        // Division Op and Comments
                        '/' => {
                            if chars.peek() == Some(&'/') {
                                while chars.peek() != Some(&'\n') && !chars.peek().is_none() {
                                    chars.next();
                                }
                            } else {
                                println!("SLASH / null");
                            }
                        }

                        // Relational op and Assignment op
                        '!' | '<' | '>' | '=' => {
                            if chars.peek() == Some(&'=') {
                                match c {
                                    '=' => println!("EQUAL_EQUAL == null"),
                                    '!' => println!("BANG_EQUAL != null"),
                                    '<' => println!("LESS_EQUAL <= null"),
                                    '>' => println!("GREATER_EQUAL >= null"),
                                    _ => {}
                                }
                                chars.next();
                            } else {
                                match c {
                                    '=' => println!("EQUAL = null"),
                                    '!' => println!("BANG ! null"),
                                    '<' => println!("LESS < null"),
                                    '>' => println!("GREATER > null"),
                                    _ => {}
                                }
                            }
                        }

                        // Whitespaces
                        '\n' | '\t' | ' ' => {
                            if c == '\n' {
                                line += 1;
                            }
                            // ignore others
                        }

                        // Strings
                        '"' => {
                            let mut s = String::new();
                            let mut complete = true;
                            while chars.peek() != Some(&'"') {
                                let sc = chars.next();
                                if sc.is_none() {
                                    eprintln!("[line 1] Error: Unterminated string.");
                                    complete = false;
                                    exit_code = 65;
                                    break;
                                }
                                s.push(sc.unwrap());
                            }
                            if complete {
                                chars.next();
                                println!("STRING \"{}\" {}", s, s);
                            }
                        }
                        _ => {
                            eprintln!("[line {}] Error: Unexpected character: {}", line, c);
                            exit_code = 65; // lexical error
                        }
                    }
                }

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
