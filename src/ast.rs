use crate::interpreter::Interpreter;
use crate::tokenizer::Token;
use crate::ExitCode;
use std::rc::Rc;
use std::{fmt, ptr};

pub trait Callable {
    fn arity(&self) -> usize;
    fn call(
        &self,
        interpreter: &mut Interpreter,
        args: Vec<LiteralValue>,
    ) -> Result<LiteralValue, ExitCode>;
}

#[derive(Debug, Clone, PartialEq)]
pub enum LiteralValue {
    Number(f64),
    String(String),
    Bool(bool),
    Callable(Rc<dyn Callable>),
    Nil,
}

#[derive(Clone, Debug)]
pub enum Expr {
    Literal(LiteralValue),
    Variable(String),
    Assign(String, Box<Expr>),
    Logical {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },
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
    Call {
        callee: Box<Expr>,
        arguments: Vec<Expr>,
    },
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Print(Expr),
    Expression(Expr),
    Var {
        name: String,
        initializer: Option<Expr>,
    },
    Block(Vec<Stmt>),
    If {
        condition: Box<Expr>,
        then_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },
    While {
        condition: Box<Expr>,
        body: Box<Stmt>,
    },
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
            LiteralValue::Callable(callable) => write!(f, "func ({})", callable.arity()),
            LiteralValue::Nil => write!(f, "nil"),
        }
    }
}

impl fmt::Debug for dyn Callable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "func ({})", self.arity())
    }
}

impl PartialEq for dyn Callable {
    fn eq(&self, other: &Self) -> bool {
        // functions are never equal - false
        // pointing to same object
        ptr::eq(self, other)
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
            }
            | Expr::Logical {
                left,
                operator,
                right,
            } => {
                write!(f, "({} {} {})", operator.to_string(), left, right)
            }
            Expr::Call { callee, arguments } => {
                write!(
                    f,
                    "(call {} ({}))",
                    callee.to_string(),
                    arguments
                        .iter()
                        .map(|it| it.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
        }
    }
}
