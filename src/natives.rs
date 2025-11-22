use crate::ast::{LoxCallable, LiteralValue};
use crate::interpreter::Interpreter;
use crate::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct ClockFn;
impl LoxCallable for ClockFn {
    fn arity(&self) -> usize {
        0
    }

    fn call(&self, _interpreter: &mut Interpreter, _args: Vec<LiteralValue>) -> Result<LiteralValue, ExitCode> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| ExitCode::RuntimeError)?;
        Ok(LiteralValue::Number(now.as_secs() as f64))
    }
}
