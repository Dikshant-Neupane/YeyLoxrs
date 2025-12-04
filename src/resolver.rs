use crate::debug_guard::DEBUG_MODE;
use std::collections::HashMap;

use crate::ast::{Expr, Stmt};
use crate::error::RuntimeError;
use crate::debug;

/// Resolver: minimal implementation that records lexical distance for variable exprs.
pub struct Resolver {
    scopes: Vec<HashMap<String, bool>>, // bool => defined?
    pub locals: HashMap<usize, usize>,  // expr_id -> distance
}

impl Resolver {
    pub fn new() -> Self {
        Self {
            scopes: Vec::new(),
            locals: HashMap::new(),
        }
    }

    pub fn resolve_statements(&mut self, statements: &[Stmt]) -> Result<(), RuntimeError> {
        self.begin_scope();
        for s in statements {
            self.resolve_stmt(s)?;
        }
        self.end_scope();
        Ok(())
    }

    fn resolve_stmt(&mut self, stmt: &Stmt) -> Result<(), RuntimeError> {
        match stmt {
            Stmt::Block(stmts) => {
                self.begin_scope();
                for s in stmts {
                    self.resolve_stmt(s)?;
                }
                self.end_scope();
                Ok(())
            }
            Stmt::Var { name, initializer } => {
                self.declare(name);
                if let Some(e) = initializer {
                    self.resolve_expr(e)?;
                }
                self.define(name);
                Ok(())
            }
            Stmt::Function { name, params, body } => {
                self.declare(name);
                self.define(name);
                self.begin_scope();
                for p in params {
                    self.declare(p);
                    self.define(p);
                }
                for s in body {
                    self.resolve_stmt(s)?;
                }
                self.end_scope();
                Ok(())
            }
            Stmt::Class {
                name: _,
                super_class: _,
                methods,
            } => {
                self.begin_scope();
                for m in methods {
                    if let Stmt::Function {
                        name: _,
                        params,
                        body,
                    } = m
                    {
                        self.begin_scope();
                        for p in params {
                            self.declare(p);
                            self.define(p);
                        }
                        for s in body {
                            self.resolve_stmt(s)?;
                        }
                        self.end_scope();
                    }
                }
                self.end_scope();
                Ok(())
            }
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.resolve_expr(condition)?;
                self.resolve_stmt(then_branch)?;
                if let Some(else_b) = else_branch {
                    self.resolve_stmt(else_b)?;
                }
                Ok(())
            }
            Stmt::Print(e) => {
                self.resolve_expr(e)?;
                Ok(())
            }
            Stmt::Expression(e) => {
                self.resolve_expr(e)?;
                Ok(())
            }
            Stmt::While { condition, body } => {
                self.resolve_expr(condition)?;
                self.resolve_stmt(body)?;
                Ok(())
            }
            Stmt::Return(expr_opt) => {
                if let Some(e) = expr_opt {
                    self.resolve_expr(e)?;
                }
                Ok(())
            }
        }
    }

    fn resolve_expr(&mut self, expr: &Expr) -> Result<(), RuntimeError> {
        match expr {
            Expr::Variable { id, name } => {
                if !self.scopes.is_empty() {
                    if let Some(map) = self.scopes.last() {
                        if let Some(false) = map.get(name) {
                            return Err(RuntimeError::syntax(format!(
                                "Can't read local variable '{}' in its own initializer.",
                                name
                            )));
                        }
                    }
                }
                self.resolve_local(*id, name);
                Ok(())
            }
            Expr::Assign { id, name, value } => {
                self.resolve_expr(value)?;
                self.resolve_local(*id, name);
                Ok(())
            }
            Expr::Literal(_) => Ok(()),
            Expr::Grouping(e) => self.resolve_expr(e),
            Expr::Unary { right, .. } => self.resolve_expr(right),
            Expr::Binary { left, right, .. } => {
                self.resolve_expr(left)?;
                self.resolve_expr(right)
            }
            Expr::Logical { left, right, .. } => {
                self.resolve_expr(left)?;
                self.resolve_expr(right)
            }
            Expr::Call { callee, arguments } => {
                self.resolve_expr(callee)?;
                for a in arguments {
                    self.resolve_expr(a)?;
                }
                Ok(())
            }
            Expr::Get { object, .. } => self.resolve_expr(object),
            Expr::Set { object, value, .. } => {
                self.resolve_expr(object)?;
                self.resolve_expr(value)
            }
            Expr::This => Ok(()),
            Expr::Super { .. } => Ok(()),
        }
    }

    fn resolve_local(&mut self, expr_id: usize, name: &str) {
        for (i, scope) in self.scopes.iter().rev().enumerate() {
            if scope.contains_key(name) {
                debug!(
                    "RESOLVE: expr_id={} name='{}' distance={}",
                    expr_id,
                    name,
                    i.clone()
                );
                self.locals.insert(expr_id, i);
                return;
            }
        }
    }

    fn begin_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }
    fn end_scope(&mut self) {
        self.scopes.pop();
    }
    fn declare(&mut self, name: &str) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), false);
        }
    }
    fn define(&mut self, name: &str) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), true);
        }
    }
}
