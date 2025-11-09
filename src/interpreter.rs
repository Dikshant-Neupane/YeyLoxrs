use crate::parser::{Expr, LiteralValue};
use crate::stmt::Stmt;
use crate::tokenizer::Token;
use crate::ExitCode;
use std::collections::HashMap;

#[derive(Clone)]
pub struct Environment {
    values: HashMap<String, LiteralValue>,
    enclosing: Option<Box<Environment>>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            values: HashMap::new(),
            enclosing: None,
        }
    }

    /// Create a new nested environment (child scope)
    pub fn new_enclosed(enclosing: Environment) -> Self {
        Self {
            values: HashMap::new(),
            enclosing: Some(Box::new(enclosing)),
        }
    }

    /// Define or redeclare a variable in the *current* scope
    pub fn define(&mut self, name: String, value: LiteralValue) {
        self.values.insert(name, value);
    }

    /// Look up a variable (search up the chain)
    pub fn get(&self, name: String) -> Result<LiteralValue, ExitCode> {
        if let Some(val) = self.values.get(&name) {
            return Ok(val.clone());
        }

        if let Some(ref parent) = self.enclosing {
            return parent.get(name);
        }

        eprintln!("Undefined variable '{}'.", name);
        Err(ExitCode::RuntimeError)
    }

    /// Assign a variable, searching outward
    pub fn assign(&mut self, name: String, value: LiteralValue) -> Result<LiteralValue, ExitCode> {
        if self.values.contains_key(&name) {
            self.values.insert(name.to_string(), value.clone());
            return Ok(value);
        }

        if let Some(ref mut parent) = self.enclosing {
            return parent.assign(name, value);
        }

        eprintln!("Undefined variable '{}'.", name);
        Err(ExitCode::RuntimeError)
    }
}

pub struct Interpreter {
    env: Environment,
}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter {
            env: Environment::new(),
        }
    }

    fn execute_block(&mut self, statements: &Vec<Stmt>, new_env: Environment) -> ExitCode {
        let previous = std::mem::replace(&mut self.env, new_env);
        for stmt in statements {
            if let ExitCode::RuntimeError = self.execute(stmt) {
                self.env = previous;
                return ExitCode::RuntimeError;
            }
        }
        self.env = previous;
        ExitCode::Success
    }

    pub fn execute(&mut self, stmt: &Stmt) -> ExitCode {
        match stmt {
            Stmt::Print(expr) => match self.evaluate(expr) {
                Ok(val) => println!("{:#}", val),
                Err(code) => return code,
            },
            Stmt::Expression(expr) => {
                if let Err(code) = self.evaluate(expr) {
                    return code;
                }
            }
            Stmt::Var { name, initializer } => {
                let value = match initializer {
                    Some(expr) => match self.evaluate(expr) {
                        Ok(v) => v,
                        Err(code) => return code,
                    },
                    None => LiteralValue::Nil,
                };

                self.env.define(name.to_string(), value);
            }

            Stmt::Block(stmts) => {
                let new_env = Environment::new_enclosed(self.env.clone());
                return self.execute_block(stmts, new_env);
            }
        }
        ExitCode::Success
    }

    pub fn evaluate(&mut self, expr: &Expr) -> Result<LiteralValue, ExitCode> {
        match expr {
            Expr::Literal(val) => Ok(val.clone()),

            Expr::Variable(name) => self.env.get(name.clone()),

            Expr::Assign(name, expr) => {
                let value = self.evaluate(expr)?;
                self.env.assign(name.clone(), value.clone())
            }

            Expr::Grouping(expr) => self.evaluate(expr),

            Expr::Unary { operator, right } => {
                let right_val = self.evaluate(right)?;
                match operator {
                    Token::Minus => match right_val {
                        LiteralValue::Number(n) => Ok(LiteralValue::Number(-n)),
                        _ => {
                            eprintln!("Operand must be a number.");
                            Err(ExitCode::RuntimeError)
                        }
                    },
                    Token::Bang => {
                        let is_truthy = !Self::is_truthy(&right_val);
                        Ok(LiteralValue::Bool(is_truthy))
                    }
                    _ => unreachable!("Unexpected unary operator: {:?}", operator),
                }
            }

            Expr::Binary {
                left,
                operator,
                right,
            } => {
                let left_val = self.evaluate(left)?;
                let right_val = self.evaluate(right)?;

                match operator {
                    Token::Plus => Self::add(left_val, right_val),
                    Token::Minus => Self::numeric_op(left_val, right_val, |a, b| a - b),
                    Token::Star => Self::numeric_op(left_val, right_val, |a, b| a * b),
                    Token::Slash => Self::numeric_op(left_val, right_val, |a, b| a / b),

                    Token::Greater => Self::compare_op(left_val, right_val, |a, b| a > b),
                    Token::GreaterEqual => Self::compare_op(left_val, right_val, |a, b| a >= b),
                    Token::Less => Self::compare_op(left_val, right_val, |a, b| a < b),
                    Token::LessEqual => Self::compare_op(left_val, right_val, |a, b| a <= b),

                    Token::EqualEqual => {
                        Ok(LiteralValue::Bool(Self::is_equal(&left_val, &right_val)))
                    }
                    Token::BangEqual => {
                        Ok(LiteralValue::Bool(!Self::is_equal(&left_val, &right_val)))
                    }

                    _ => panic!("Unsupported binary operator {:?}", operator),
                }
            }
        }
    }

    fn is_truthy(value: &LiteralValue) -> bool {
        !matches!(value, LiteralValue::Nil | LiteralValue::Bool(false))
    }

    fn is_equal(a: &LiteralValue, b: &LiteralValue) -> bool {
        a == b
    }

    fn numeric_op<F>(a: LiteralValue, b: LiteralValue, f: F) -> Result<LiteralValue, ExitCode>
    where
        F: Fn(f64, f64) -> f64,
    {
        if let (LiteralValue::Number(x), LiteralValue::Number(y)) = (a, b) {
            Ok(LiteralValue::Number(f(x, y)))
        } else {
            eprintln!("Operands must be numbers");
            Err(ExitCode::RuntimeError)
        }
    }

    fn compare_op<F>(a: LiteralValue, b: LiteralValue, f: F) -> Result<LiteralValue, ExitCode>
    where
        F: Fn(f64, f64) -> bool,
    {
        if let (LiteralValue::Number(x), LiteralValue::Number(y)) = (a, b) {
            Ok(LiteralValue::Bool(f(x, y)))
        } else {
            eprintln!("Operands must be numbers for comparison");
            Err(ExitCode::RuntimeError)
        }
    }

    fn add(a: LiteralValue, b: LiteralValue) -> Result<LiteralValue, ExitCode> {
        match (a, b) {
            (LiteralValue::Number(x), LiteralValue::Number(y)) => Ok(LiteralValue::Number(x + y)),
            (LiteralValue::String(x), LiteralValue::String(y)) => Ok(LiteralValue::String(x + &y)),
            _ => {
                eprintln!("Operands must be two numbers or two strings");
                Err(ExitCode::RuntimeError)
            }
        }
    }
}
