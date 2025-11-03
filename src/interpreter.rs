use crate::parser::{Expr, LiteralValue};
use crate::ExitCode;
use crate::tokenizer::Token;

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
                            panic!("Unary '-' applied to non-number");
                        }
                    }
                    Token::Bang => {
                        let is_truthy = !Self::is_truthy(&right_val);
                        (LiteralValue::Bool(is_truthy), ExitCode::Success)
                    }
                    _ => unreachable!(),
                }
            }
            Expr::Binary { .. } => {
                todo!()
            }
        }
    }

    fn is_truthy(value: &LiteralValue) -> bool {
        !matches!(value, &LiteralValue::Nil |  &LiteralValue::Bool(false))
    }
}
