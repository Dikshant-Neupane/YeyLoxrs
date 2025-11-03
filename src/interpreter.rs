use crate::parser::{Expr, LiteralValue};
use crate::tokenizer::Token;
use crate::ExitCode;

pub struct Interpreter;
impl Interpreter {
    pub fn new() -> Self {
        Interpreter
    }

    pub fn evaluate(&self, expr: &Expr) -> (LiteralValue, ExitCode) {
        match expr {
            Expr::Literal(val) => (val.clone(), ExitCode::Success),
            Expr::Grouping(expr) => self.evaluate(expr),
            Expr::Unary { operator, right } => {
                let right_val = self.evaluate(right).0;
                match operator {
                    Token::Minus => {
                        if let LiteralValue::Number(n) = right_val {
                            (LiteralValue::Number(-n), ExitCode::Success)
                        } else {
                            eprintln!("Operand must be a number.");
                            (LiteralValue::Nope, ExitCode::RuntimeError)
                        }
                    }
                    Token::Bang => {
                        let is_truthy = !Self::is_truthy(&right_val);
                        (LiteralValue::Bool(is_truthy), ExitCode::Success)
                    }
                    _ => unreachable!(),
                }
            }
            Expr::Binary {
                left,
                operator,
                right,
            } => {
                let left_val = self.evaluate(left).0;
                let right_val = self.evaluate(right).0;

                (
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
                            LiteralValue::Bool(Self::is_equal(&left_val, &right_val))
                        }
                        Token::BangEqual => {
                            LiteralValue::Bool(!Self::is_equal(&left_val, &right_val))
                        }

                        _ => panic!("Unsupported binary operator {:?}", operator),
                    },
                    ExitCode::Success,
                )
            }
        }
    }

    fn is_truthy(value: &LiteralValue) -> bool {
        !matches!(value, &LiteralValue::Nil | &LiteralValue::Bool(false))
    }

    fn is_equal(a: &LiteralValue, b: &LiteralValue) -> bool {
        a == b
    }

    fn numeric_op<F>(a: LiteralValue, b: LiteralValue, f: F) -> LiteralValue
    where
        F: Fn(f64, f64) -> f64,
    {
        if let (LiteralValue::Number(x), LiteralValue::Number(y)) = (a, b) {
            LiteralValue::Number(f(x, y))
        } else {
            panic!("Operands must be numbers")
        }
    }

    fn compare_op<F>(a: LiteralValue, b: LiteralValue, f: F) -> LiteralValue
    where
        F: Fn(f64, f64) -> bool,
    {
        if let (LiteralValue::Number(x), LiteralValue::Number(y)) = (a, b) {
            LiteralValue::Bool(f(x, y))
        } else {
            panic!("Operands must be numbers for comparison")
        }
    }

    fn add(a: LiteralValue, b: LiteralValue) -> LiteralValue {
        match (a, b) {
            (LiteralValue::Number(x), LiteralValue::Number(y)) => LiteralValue::Number(x + y),
            (LiteralValue::String(x), LiteralValue::String(y)) => LiteralValue::String(x + &y),
            _ => panic!("Operands must be two numbers or two strings"),
        }
    }
}
