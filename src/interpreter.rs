use crate::parser::{Expr, LiteralValue};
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
            Expr::Binary { .. } => {
                todo!()
            }
            Expr::Unary { .. } => {
                todo!()
            }
        }
    }
}
