use crate::stmt::Stmt;
use crate::tokenizer::Token;
use crate::ExitCode;
use std::fmt;

#[derive(Debug, Clone)]
pub enum LiteralValue {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
}

impl PartialEq for LiteralValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (LiteralValue::Number(a), LiteralValue::Number(b)) => {
                if a.is_nan() || b.is_nan() {
                    false
                } else {
                    a == b
                }
            }
            (LiteralValue::String(a), LiteralValue::String(b)) => a == b,
            (LiteralValue::Bool(a), LiteralValue::Bool(b)) => a == b,
            (LiteralValue::Nil, LiteralValue::Nil) => true,
            _ => false,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Expr {
    Literal(LiteralValue),
    Variable(String),
    Assign(String, Box<Expr>),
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

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Result<Vec<Stmt>, ExitCode> {
        let mut statements = Vec::new();
        while !self.is_at_end() {
            statements.push(self.parse_declaration()?);
        }
        Ok(statements)
    }

    fn parse_declaration(&mut self) -> Result<Stmt, ExitCode> {
        if self.match_any(&[Token::Var]) {
            self.var_declaration()
        } else {
            self.statement()
        }
    }

    fn statement(&mut self) -> Result<Stmt, ExitCode> {
        if self.match_any(&[Token::Print]) {
            return self.print_statement();
        }
        let expr = self.parse_expr()?;
        self.consume(Token::Semicolon, "Expect ';' after expression.")?;
        Ok(Stmt::Expression(expr))
    }

    fn print_statement(&mut self) -> Result<Stmt, ExitCode> {
        // Enforce: something must follow `print`
        if matches!(self.peek(), Some(Token::Semicolon)) {
            eprintln!("Error: Expected expression after 'print'.");
            return Err(ExitCode::SyntaxError);
        }
        let expr = self.parse_expr()?;
        self.consume(Token::Semicolon, "Expect ';' after value.")?;
        Ok(Stmt::Print(expr))
    }

    fn var_declaration(&mut self) -> Result<Stmt, ExitCode> {
        let identifier = self.advance().ok_or_else(|| {
            eprintln!("Expect variable name after 'var'.");
            ExitCode::SyntaxError
        })?;

        if !matches!(identifier, Token::Identifier(_)) {
            eprintln!("Expect variable name after 'var'.");
            return Err(ExitCode::SyntaxError);
        }

        let initializer = if self.match_any(&[Token::Equal]) {
            Some(self.parse_expr()?)
        } else {
            None
        };

        self.consume(Token::Semicolon, "Expect ';' after variable declaration.")?;
        if let Token::Identifier(name) = identifier {
            Ok(Stmt::Var { name, initializer })
        } else {
            eprintln!("Expect variable name after 'var'.");
            Err(ExitCode::SyntaxError)
        }
    }

    // ────────────────────────────────────────────────
    // Parsing hierarchy (precedence)
    // expression → assignment ;
    // assignment → IDENTIFIER "=" assignment | equality ;
    // equality → comparison ( ( "==" | "!=" ) comparison )* ;
    // comparison → term ( ( ">" | ">=" | "<" | "<=" ) term )* ;
    // term     → factor ( ( "+" | "-" ) factor )*
    // factor       → unary ( ( "*" | "/" ) unary )*
    // unary      → ( "!" | "-" ) unary | primary
    // primary    → literals | "(" expression ")"
    // ────────────────────────────────────────────────

    pub fn parse_expr(&mut self) -> Result<Expr, ExitCode> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<Expr, ExitCode> {
        let expr = self.parse_equality()?;
        
        if self.match_any(&[Token::Equal]) {
            let value = self.parse_assignment()?; // recursive -> right-associative

            // ensure left side is a variable/identifier
            return if let Expr::Variable(name) = expr {
                Ok(Expr::Assign(name, Box::new(value)))
            } else {
                eprintln!("Invalid assignment target.");
                Err(ExitCode::SyntaxError)
            }
        }

        Ok(expr)
    }

    fn parse_equality(&mut self) -> Result<Expr, ExitCode> {
        self.fold_left(
            Self::parse_comparison,
            &[Token::EqualEqual, Token::BangEqual],
        )
    }

    fn parse_comparison(&mut self) -> Result<Expr, ExitCode> {
        self.fold_left(
            Self::parse_term,
            &[
                Token::Greater,
                Token::GreaterEqual,
                Token::Less,
                Token::LessEqual,
            ],
        )
    }

    fn parse_term(&mut self) -> Result<Expr, ExitCode> {
        self.fold_left(Self::parse_factor, &[Token::Plus, Token::Minus])
    }

    fn parse_factor(&mut self) -> Result<Expr, ExitCode> {
        self.fold_left(Self::parse_unary, &[Token::Star, Token::Slash])
    }

    fn parse_unary(&mut self) -> Result<Expr, ExitCode> {
        if self.match_any(&[Token::Bang, Token::Minus]) {
            let operator = self.previous().cloned().unwrap();
            let right = self.parse_unary()?;
            return Ok(Expr::Unary {
                operator,
                right: Box::new(right),
            });
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, ExitCode> {
        match self.advance() {
            Some(Token::Boolean(b)) => Ok(Expr::Literal(LiteralValue::Bool(b))),
            Some(Token::Number(n)) => Ok(Expr::Literal(LiteralValue::Number(n))),
            Some(Token::String(s)) => Ok(Expr::Literal(LiteralValue::String(s))),
            Some(Token::Nil) => Ok(Expr::Literal(LiteralValue::Nil)),
            Some(Token::LeftParen) => {
                let expr = self.parse_expr()?;
                self.consume(Token::RightParen, "Expect ')' after expression.")?;
                Ok(Expr::Grouping(Box::new(expr)))
            }
            Some(Token::Identifier(id)) => Ok(Expr::Variable(id)),
            _ => {
                eprintln!("Token not implemented for {:?}", self.peek());
                Err(ExitCode::SyntaxError)
            }
        }
    }

    // ────────────────
    // Helpers
    // ────────────────

    /// Fold left-associative binary operators of the same precedence
    fn fold_left<F>(&mut self, sub_parser: F, ops: &[Token]) -> Result<Expr, ExitCode>
    where
        F: Fn(&mut Parser) -> Result<Expr, ExitCode>,
    {
        let mut expr = sub_parser(self)?;
        while self.match_any(ops) {
            let operator = self.previous().cloned().unwrap();
            let right = sub_parser(self)?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    fn match_any(&mut self, types: &[Token]) -> bool {
        if let Some(p) = self.peek() {
            for t in types {
                if std::mem::discriminant(p) == std::mem::discriminant(t) {
                    self.advance();
                    return true;
                }
            }
        }
        false
    }

    fn consume(&mut self, expected: Token, msg: &str) -> Result<Token, ExitCode> {
        if self.match_any(&[expected.clone()]) {
            return Ok(self.previous().cloned().unwrap());
        }
        eprintln!("{}", msg);
        Err(ExitCode::SyntaxError)
    }

    fn advance(&mut self) -> Option<Token> {
        if !self.is_at_end() {
            let tok = self.tokens[self.current].clone();
            self.current += 1;
            Some(tok)
        } else {
            None
        }
    }

    fn previous(&self) -> Option<&Token> {
        (self.current > 0).then(|| &self.tokens[self.current - 1])
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.current)
    }

    fn is_at_end(&self) -> bool {
        matches!(self.peek(), Some(Token::EOF))
    }
}

// ────────────────
// Display impls
// ────────────────

impl fmt::Display for LiteralValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LiteralValue::Bool(b) => write!(f, "{}", b),
            LiteralValue::Number(n) => {
                if f.alternate() {
                    write!(f, "{}", n)
                } else {
                    write!(f, "{:?}", n)
                }
            }
            LiteralValue::String(s) => write!(f, "{}", s),
            LiteralValue::Nil => write!(f, "nil"),
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Literal(val) => write!(f, "{}", val),
            Expr::Variable(name) => write!(f, "(var {})", name),
            Expr::Assign(name, value) => write!(f, "(assign {} {})", name, value),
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