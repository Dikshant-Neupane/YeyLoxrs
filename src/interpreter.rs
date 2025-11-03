use crate::parser::{Expr, LiteralValue};
use crate::ExitCode;

pub struct Interpreter;
impl Interpreter {
    pub fn new() -> Self {
        Interpreter
    }

    pub fn evaluate(&self, expr: &Expr) -> (LiteralValue, ExitCode) {
        (
            match expr {
                Expr::Literal(l) => l.clone(),
                Expr::Grouping(_) => {
                    todo!()
                }
                Expr::Binary { .. } => {
                    todo!()
                }
                Expr::Unary { .. } => {
                    todo!()
                }
            },
            ExitCode::Success,
        )
    }
}
