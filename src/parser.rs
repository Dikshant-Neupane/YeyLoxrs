use crate::tokenizer::Token;
use std::fmt;

#[derive(Debug, Clone)]
pub enum LiteralValue {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
}

#[derive(Clone, Debug)]
pub enum Expr {
    Literal(LiteralValue),
    Grouping(Box<Expr>),
    Binary {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },
    Unary {
        operator: Token,
        right: Box<Expr>,
    },
}

impl Expr {}

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Parser {
        Parser { tokens, current: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.current)
    }

    fn previous(&self) -> Option<&Token> {
        if self.current == 0 {
            None
        } else {
            Some(&self.tokens[self.current - 1])
        }
    }

    fn advance(&mut self) -> Option<Token> {
        if self.current < self.tokens.len() {
            self.current += 1;
            Some(self.tokens[self.current - 1].clone())
        } else {
            None
        }
    }

    fn is_at_end(&self) -> bool {
        matches!(self.peek(), Some(Token::EOF))
    }

    pub fn parse(&mut self) -> Option<Expr> {
        self.parse_expr()
    }

    fn parse_expr(&mut self) -> Option<Expr> {
        match self.peek()?.clone() {
            // Primary
            Token::Boolean(b) => {
                self.advance();
                Some(Expr::Literal(LiteralValue::Bool(b)))
            }
            Token::Number(n) => {
                self.advance();
                Some(Expr::Literal(LiteralValue::Number(n)))
            }
            Token::String(s) => {
                self.advance();
                Some(Expr::Literal(LiteralValue::String(String::from(s))))
            }

            // Grouping
            Token::LeftParen => {
                self.advance();
                let expr = self.parse_expr()?; // recursively parse whatever comes next
                match self.peek()?.clone() {
                    Token::RightParen => {
                        self.advance();
                        Some(Expr::Grouping(Box::new(expr)))
                    }

                    _ => {
                        todo!("ERROR: Expected ')' to close parenthesis");
                    }
                }
            }

            // Unary
            Token::Minus | Token::Bang => {
                let operator = self.advance().unwrap();
                let right = self.parse_expr()?; // recursively parse whatever comes next
                Some(Expr::Unary {
                    operator,
                    right: Box::new(right),
                })
            }

            Token::Nil => {
                self.advance();
                Some(Expr::Literal(LiteralValue::Nil))
            }
            Token::EOF => None,

            _ => {
                todo!("Unimplemented token {:?}", self.peek()?.clone())
            }
        }
    }
}

impl fmt::Display for LiteralValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LiteralValue::Bool(b) => write!(f, "{}", b),
            LiteralValue::Number(n) => write!(f, "{:?}", n),
            LiteralValue::String(s) => write!(f, "{}", s),
            LiteralValue::Nil => write!(f, "nil"),
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Literal(val) => write!(f, "{}", val),
            Expr::Grouping(expr) => write!(f, "(group {})", expr),
            Expr::Unary { operator, right } => write!(f, "({} {})", operator.to_string(), right),
            _ => todo!("Unimplemented: {:?}", self),
        }
    }
}
