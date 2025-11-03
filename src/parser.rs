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

    // fn check(&self, token: &Token) -> bool {
    //     matches!(self.peek(), Some(t) if matches!(t, token))
    // }

    fn match_any(&mut self, types: &[Token]) -> bool {
        for t in types {
            if matches!(self.peek(), Some(p) if std::mem::discriminant(p) == std::mem::discriminant(t))
            {
                self.advance();
                return true;
            }
        }
        false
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
        self.parse_factor()
    }

    fn parse_factor(&mut self) -> Option<Expr> {
        let mut expr = self.parse_term()?;

        while self.match_any(&[Token::Plus, Token::Minus]) {
            let operator = self.previous()?.clone();
            let right = self.parse_term()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Some(expr)
    }

    fn parse_term(&mut self) -> Option<Expr> {
        let mut expr = self.parse_unary()?;

        while self.match_any(&[Token::Star, Token::Slash]) {
            let operator = self.previous()?.clone();
            let right = self.parse_unary()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Some(expr)
    }

    fn parse_unary(&mut self) -> Option<Expr> {
        if self.match_any(&[Token::Bang, Token::Minus]) {
            let operator = self.previous()?.clone();
            let right = self.parse_unary()?;
            return Some(Expr::Unary {
                operator,
                right: Box::new(right),
            });
        }

        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Option<Expr> {
        match self.peek()?.clone() {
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
            Token::LeftParen => {
                self.advance();
                let expr = self.parse_expr()?;
                if matches!(self.peek(), Some(Token::RightParen)) {
                    self.advance();
                    Some(Expr::Grouping(Box::new(expr)))
                } else {
                    eprintln!("Expected ')'");
                    None
                }
            }
            Token::Nil => {
                self.advance();
                Some(Expr::Literal(LiteralValue::Nil))
            }
            _ => None,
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
            Expr::Binary {
                left,
                operator,
                right,
            } => write!(f, "({} {} {})", operator.to_string(), left, right),
        }
    }
}
