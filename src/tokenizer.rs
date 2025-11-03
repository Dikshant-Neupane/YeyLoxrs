use crate::ExitCode;

pub enum Token {
    Identifier(String),

    // Datatypes
    True,
    False,
    Number(f64),
    TestNumber(String, f64),
    String(String),
    Nil,

    // Arithmetic
    Minus,
    Plus,
    Star,
    Slash,

    // Relational
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    EqualEqual,
    BangEqual,

    // Logical
    Bang,
    And,
    Or,

    // Parentheses
    LeftParen,
    RightParen,

    // Statements
    Equal,
    Print,
    Semicolon,
    Var,

    // Braces
    LeftBrace,
    RightBrace,

    // Control Flow
    If,
    Else,
    While,
    For,

    // Functions
    Fun,
    Return,
    Comma,
    Dot,

    // OOP
    Class,
    This,
    Super,
}

impl Token {
    pub fn from_keyword(s: &str) -> Option<Self> {
        match s {
            "true" => Some(Token::True),
            "false" => Some(Token::False),
            "nil" => Some(Token::Nil),

            "print" => Some(Token::Print),
            "var" => Some(Token::Var),

            "if" => Some(Token::If),
            "else" => Some(Token::Else),
            "while" => Some(Token::While),
            "for" => Some(Token::For),

            "fun" => Some(Token::Fun),
            "return" => Some(Token::Return),

            "class" => Some(Token::Class),
            "this" => Some(Token::This),
            "super" => Some(Token::Super),

            "and" => Some(Token::And),
            "or" => Some(Token::Or),
            _ => None,
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            // Boolean & Nil
            Token::True => "true".to_string(),
            Token::False => "false".to_string(),
            Token::Nil => "nil".to_string(),

            // Number literals
            Token::TestNumber(_s, _n) => {
                panic!("Test Number used outside tokenize: Use Token::Number.")
            }
            Token::Number(n) => format!("{:?}", n),
            
            // String literals
            Token::String(s) => s.to_string(),

            _ => {
                // TODO:
                panic!("Not Implemented");
            }
        }
    }
}

/// s is non-empty
pub fn tokenize(file_content: String, test: bool) -> (Vec<Token>, ExitCode) {
    let mut tokens: Vec<Token> = Vec::new();
    let mut line = 1;
    let mut exit_code = ExitCode::Success;

    let mut chars = file_content.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            // Identifiers and Reserved Words
            'a'..='z' | 'A'..='Z' | '_' => {
                let mut iden = String::new();
                iden.push(c);
                while let Some(&ic) = chars.peek() {
                    if ic.is_ascii_alphanumeric() || ic == '_' {
                        iden.push(ic);
                        chars.next();
                        continue;
                    }
                    break;
                }

                tokens.push(
                    Token::from_keyword(iden.as_str()).unwrap_or_else(|| Token::Identifier(iden)),
                );
            }

            // Numbers
            '0'..='9' => {
                let mut num = String::new();
                let mut dot = false;
                num.push(c);

                while let Some(&d) = chars.peek() {
                    if d.is_ascii_digit() {
                        num.push(d);
                        chars.next();
                    } else if d == '.' && !num.contains('.') {
                        chars.next();
                        let next = chars.peek();
                        if next.is_none() || !next.unwrap().is_ascii_digit() {
                            dot = true;
                            break;
                        }
                        num.push('.');
                    } else {
                        break;
                    }
                }

                let num_clone = num.clone();
                let n = num.parse().unwrap();
                tokens.push(if test {
                    Token::TestNumber(num_clone, n)
                } else {
                    Token::Number(n)
                });
                if dot {
                    tokens.push(Token::Dot);
                }
            }

            // Strings
            '"' => {
                let mut s = String::new();
                let mut complete = false;
                while let Some(&ch) = chars.peek() {
                    if ch == '"' {
                        chars.next();
                        complete = true;
                        break;
                    }

                    s.push(ch);
                    chars.next();
                }

                if complete {
                    tokens.push(Token::String(s));
                } else {
                    eprintln!("[line {}] Error: Unterminated string.", line);
                    exit_code = ExitCode::SyntaxError;
                }
            }

            // Whitespaces
            '\n' => line += 1,
            ' ' | '\t' | '\r' => {}

            // Brackets
            '(' => tokens.push(Token::LeftParen),
            ')' => tokens.push(Token::RightParen),
            '{' => tokens.push(Token::LeftBrace),
            '}' => tokens.push(Token::RightBrace),

            // Puncs
            ',' => tokens.push(Token::Comma),
            '.' => tokens.push(Token::Dot),
            ';' => tokens.push(Token::Semicolon),

            // Relational op and Assignment Op
            // Relational and Assignment operators
            '!' | '<' | '>' | '=' => {
                let is_equal = chars.peek() == Some(&'=');

                if is_equal {
                    chars.next(); // consume '='
                }

                tokens.push(match (c, is_equal) {
                    ('=', true) => Token::EqualEqual,
                    ('=', false) => Token::Equal,

                    ('!', true) => Token::BangEqual,
                    ('!', false) => Token::Bang,

                    ('<', true) => Token::LessEqual,
                    ('<', false) => Token::Less,

                    ('>', true) => Token::GreaterEqual,
                    ('>', false) => Token::Greater,

                    _ => unreachable!(),
                });
            }

            // Arithmetic and Comments
            '+' => tokens.push(Token::Plus),
            '-' => tokens.push(Token::Minus),
            '*' => tokens.push(Token::Star),
            '/' => match chars.peek() {
                Some(&'/') => {
                    // Line comment
                    chars.next();
                    chars.by_ref().take_while(|&ch| ch != '\n').for_each(drop);
                    line += 1;
                }
                Some(&'*') => {
                    // Block comment
                    chars.next();
                    let mut prev = ' ';
                    while let Some(ch) = chars.next() {
                        if prev == '*' && ch == '/' {
                            break;
                        }
                        if ch == '\n' {
                            line += 1;
                        }
                        prev = ch;
                    }
                }
                _ => tokens.push(Token::Slash),
            },

            _ => {
                eprintln!("[line {}] Error: Unexpected character: {}", line, c);
                exit_code = ExitCode::SyntaxError; // lexical error
            }
        }
    }

    (tokens, exit_code)
}

use std::fmt;

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // let token_name = pascal_to_screaming_snake(self.to_string());

        match self {
            Token::Identifier(s) => write!(f, "IDENTIFIER {} null", s),
            Token::String(s) => write!(f, "STRING \"{}\" {}", s, s),
            Token::Number(n) => write!(f, "NUMBER {} {:?}", n, n),
            Token::TestNumber(s, n) => write!(f, "NUMBER {} {:?}", s, n),
            Token::True => write!(f, "TRUE true null"),
            Token::False => write!(f, "FALSE false null"),
            Token::Nil => write!(f, "NIL nil null"),

            // arithmetic
            Token::Plus => write!(f, "PLUS + null"),
            Token::Minus => write!(f, "MINUS - null"),
            Token::Star => write!(f, "STAR * null"),
            Token::Slash => write!(f, "SLASH / null"),

            // relational
            Token::EqualEqual => write!(f, "EQUAL_EQUAL == null"),
            Token::BangEqual => write!(f, "BANG_EQUAL != null"),
            Token::Less => write!(f, "LESS < null"),
            Token::LessEqual => write!(f, "LESS_EQUAL <= null"),
            Token::Greater => write!(f, "GREATER > null"),
            Token::GreaterEqual => write!(f, "GREATER_EQUAL >= null"),
            Token::Equal => write!(f, "EQUAL = null"),
            Token::Bang => write!(f, "BANG ! null"),

            // punctuation
            Token::LeftParen => write!(f, "LEFT_PAREN ( null"),
            Token::RightParen => write!(f, "RIGHT_PAREN ) null"),
            Token::LeftBrace => write!(f, "LEFT_BRACE {{ null"),
            Token::RightBrace => write!(f, "RIGHT_BRACE }} null"),
            Token::Semicolon => write!(f, "SEMICOLON ; null"),
            Token::Comma => write!(f, "COMMA , null"),
            Token::Dot => write!(f, "DOT . null"),

            // keywords
            Token::Print => write!(f, "PRINT print null"),
            Token::Var => write!(f, "VAR var null"),
            Token::If => write!(f, "IF if null"),
            Token::Else => write!(f, "ELSE else null"),
            Token::While => write!(f, "WHILE while null"),
            Token::For => write!(f, "FOR for null"),
            Token::Fun => write!(f, "FUN fun null"),
            Token::Return => write!(f, "RETURN return null"),
            Token::Class => write!(f, "CLASS class null"),
            Token::This => write!(f, "THIS this null"),
            Token::Super => write!(f, "SUPER super null"),
            Token::And => write!(f, "AND and null"),
            Token::Or => write!(f, "OR or null"),
        }
    }
}
