use crate::interpreter::{Environment, Interpreter};
use crate::tokenizer::Token;
use crate::ExitCode;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::ptr;
use std::rc::Rc;

/// ----------------------------------------------------------------
/// Callable trait and callable-related runtime types
/// ----------------------------------------------------------------

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum CallableType {
    Fun,
    Class,
    BoundMethod,
    Native,
}

/// A callable in Lox (user function, class constructor, bound method, native)
pub trait LoxCallable {
    fn name(&self) -> String;
    fn call_type(&self) -> CallableType;
    fn arity(&self) -> usize;

    /// Perform the call. Returns a runtime LiteralValue or a runtime error ExitCode
    fn call(
        &self,
        interpreter: &mut Interpreter,
        args: Vec<LiteralValue>,
    ) -> Result<LiteralValue, ExitCode>;
}

/// Helper: Make trait object fmt/debug friendly
impl fmt::Debug for dyn LoxCallable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<callable {} arity={}>", self.name(), self.arity())
    }
}

/// identity-based PartialEq for trait objects (pointer equality)
impl PartialEq for dyn LoxCallable {
    fn eq(&self, other: &Self) -> bool {
        ptr::eq(self, other)
    }
}

/// ----------------------------------------------------------------
/// Class / Instance / BoundMethod / Function runtime types
/// ----------------------------------------------------------------

pub struct LoxClass {
    pub name: String,
    /// optional superclass (Rc so shared)
    pub super_class: Option<Rc<LoxClass>>,
    /// methods stored as concrete LoxFunction objects
    pub methods: HashMap<String, Rc<LoxFunction>>,
}

// Debug for LoxClass: print the name and method names (not the whole method bodies)
impl fmt::Debug for LoxClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "class {{ name: \"{}\"", self.name)?;
        if let Some(ref sup) = self.super_class {
            write!(f, ", super: \"{}\"", sup.name)?;
        }
        // list method names only (avoids requiring LoxFunction: Debug)
        write!(f, ", methods: [")?;
        let mut first = true;
        for k in self.methods.keys() {
            if !first {
                write!(f, ", ")?;
            }
            write!(f, "{}", k)?;
            first = false;
        }
        write!(f, "]")?;
        write!(f, " }}")
    }
}

impl LoxClass {
    pub fn find_method(&self, name: &str) -> Option<Rc<LoxFunction>> {
        if let Some(m) = self.methods.get(name) {
            return Some(Rc::clone(m));
        }
        if let Some(ref sup) = self.super_class {
            return sup.find_method(name);
        }
        None
    }
}

impl LoxCallable for LoxClass {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn call_type(&self) -> CallableType {
        CallableType::Class
    }

    /// arity of a class is the arity of its initializer (init) if present
    fn arity(&self) -> usize {
        if let Some(init) = self.find_method("init") {
            init.arity()
        } else {
            0
        }
    }

    fn call(
        &self,
        interpreter: &mut Interpreter,
        args: Vec<LiteralValue>,
    ) -> Result<LiteralValue, ExitCode> {
        // Create instance
        let instance = Rc::new(Instance {
            class: Rc::new(self.clone_without_methods_ref()),
            fields: RefCell::new(HashMap::new()),
        });

        // If there's an init, bind it and call it
        if let Some(init) = self.find_method("init") {
            let bound = init.bind(Rc::clone(&instance));
            // call the bound initializer; we ignore its return value and return instance
            bound.call(interpreter, args)?;
        }

        Ok(LiteralValue::Instance(instance))
    }
}

// Because LoxClass contains Rc<LoxClass> for super_class and HashMap<Rc<LoxFunction>>,
// implementing Clone for LoxClass by shallow-copying fields:
impl LoxClass {
    fn clone_without_methods_ref(&self) -> LoxClass {
        LoxClass {
            name: self.name.clone(),
            super_class: self.super_class.clone(),
            methods: self.methods.clone(),
        }
    }
}

/// An instance of a class: holds class reference and fields (mutable)
pub struct Instance {
    pub class: Rc<LoxClass>,
    pub fields: RefCell<HashMap<String, LiteralValue>>,
}

impl Instance {
    pub fn get(&self, name: &str) -> Option<LiteralValue> {
        // First check instance fields
        if let Some(v) = self.fields.borrow().get(name) {
            return Some(v.clone());
        }
        // Then check class methods: bind method to this instance
        if let Some(method) = self.class.find_method(name) {
            return Some(LiteralValue::Callable(method.bind(Rc::new(self.clone_for_binding()))));
        }
        None
    }

    pub fn set(&self, name: String, val: LiteralValue) {
        self.fields.borrow_mut().insert(name, val);
    }

    // helper to get a Rc<Instance> from &self for binding.
    // Note: we can't turn &self into Rc<Instance> directly. The interpreter/creator
    // will normally create Rc<Instance> and pass it around. This helper clones
    // a new Instance around existing data which is safe for method binding in
    // this AST module only if the caller constructed the instance as Rc.
    fn clone_for_binding(&self) -> Instance {
        Instance {
            class: Rc::clone(&self.class),
            fields: RefCell::new(self.fields.borrow().clone()),
        }
    }
}

impl fmt::Debug for Instance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Instance<{}> {{ ", self.class.name)?;
        let fields = self.fields.borrow();
        let mut first = true;
        for (k, v) in fields.iter() {
            if !first {
                write!(f, ", ")?;
            }
            write!(f, "{}: {:?}", k, v)?;
            first = false;
        }
        write!(f, " }}")
    }
}

/// Bound method: wraps a LoxFunction with a receiver instance
pub struct BoundMethod {
    pub receiver: Rc<Instance>,
    pub method: Rc<LoxFunction>,
}

impl LoxCallable for BoundMethod {
    fn name(&self) -> String {
        self.method.name.clone()
    }

    fn call_type(&self) -> CallableType {
        CallableType::BoundMethod
    }

    fn arity(&self) -> usize {
        self.method.arity()
    }

    fn call(
        &self,
        interpreter: &mut Interpreter,
        args: Vec<LiteralValue>,
    ) -> Result<LiteralValue, ExitCode> {
        // Create an environment enclosed by the function's closure
        // (we keep the same pattern you used: Environment::enclosed(closure))
        let env = Environment::enclosed(self.method.closure.clone());

        // Bind 'this' into the environment
        env.borrow_mut().define(
            "this".to_string(),
            LiteralValue::Instance(Rc::clone(&self.receiver)),
        );

        // Bind parameters
        for (param, arg) in self.method.params.iter().zip(args.into_iter()) {
            env.borrow_mut().define(param, arg);
        }

        // Execute body in this environment
        match interpreter.execute_block(&self.method.body, env) {
            Ok(v) => Ok(v),
            Err(ExitCode::Success) => Ok(LiteralValue::Nil),
            Err(e) => Err(e),
        }
    }
}

/// A user-defined function (method or free function)
pub struct LoxFunction {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
    /// closure: environment where function was defined
    pub closure: Rc<RefCell<Environment>>,
}

impl LoxFunction {
    /// Helper: bind this function to an instance -> produce BoundMethod (Rc)
    pub fn bind(&self, receiver: Rc<Instance>) -> Rc<BoundMethod> {
        Rc::new(BoundMethod {
            receiver,
            method: Rc::new(self.clone_shallow()),
        })
    }

    fn clone_shallow(&self) -> LoxFunction {
        LoxFunction {
            name: self.name.clone(),
            params: self.params.clone(),
            body: self.body.clone(),
            closure: Rc::clone(&self.closure),
        }
    }
}

impl LoxCallable for LoxFunction {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn call_type(&self) -> CallableType {
        CallableType::Fun
    }

    fn arity(&self) -> usize {
        self.params.len()
    }

    fn call(
        &self,
        interpreter: &mut Interpreter,
        args: Vec<LiteralValue>,
    ) -> Result<LiteralValue, ExitCode> {
        // make a new env enclosed by closure
        let env = Environment::enclosed(self.closure.clone());

        // bind parameters
        for (param, arg) in self.params.iter().zip(args.into_iter()) {
            env.borrow_mut().define(param, arg);
        }

        // execute body
        match interpreter.execute_block(&self.body, env) {
            Ok(v) => Ok(v),
            Err(ExitCode::Success) => Ok(LiteralValue::Nil),
            Err(e) => Err(e),
        }
    }
}

/// ----------------------------------------------------------------
/// LiteralValue, Expr, Stmt
/// ----------------------------------------------------------------

#[derive(Clone, Debug)]
pub enum LiteralValue {
    Number(f64),
    String(String),
    Bool(bool),
    // Class(Rc<LoxClass>),
    Instance(Rc<Instance>),
    Callable(Rc<dyn LoxCallable>),
    Nil,
}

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
            // LiteralValue::Class(c) => write!(f, "<class {}>", c.name),
            LiteralValue::Instance(inst) => write!(f, "{} instance", inst.class.name),
            LiteralValue::Callable(c) => match c.call_type() {
                CallableType::Class => write!(f, "{}", c.name()),
                CallableType::Fun | CallableType::Native | CallableType::BoundMethod => {
                    write!(f, "<fn {}>", c.name())
                }
            },
            LiteralValue::Nil => write!(f, "nil"),
        }
    }
}

/// Manual PartialEq for LiteralValue (because of trait objects and Rc)
impl PartialEq for LiteralValue {
    fn eq(&self, other: &Self) -> bool {
        use LiteralValue::*;
        match (self, other) {
            (Number(a), Number(b)) => {
                if a.is_nan() || b.is_nan() {
                    false
                } else {
                    a == b
                }
            }
            (String(a), String(b)) => a == b,
            (Bool(a), Bool(b)) => a == b,
            (Nil, Nil) => true,
            // (Class(a), Class(b)) => Rc::ptr_eq(a, b),
            (Instance(a), Instance(b)) => Rc::ptr_eq(a, b),
            (Callable(a), Callable(b)) => {
                // pointer equality for trait objects stored inside Rc
                Rc::ptr_eq(a, b)
            }
            _ => false,
        }
    }
}

/// Expression and Statement AST types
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
    Get {
        object: Box<Expr>,
        property: String,
    },
    Set {
        object: Box<Expr>,
        property: String,
        value: Box<Expr>,
    },
    This,
    Super {
        method: String,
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
    Function {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    Class {
        name: String,
        super_class: Option<Box<Expr>>,
        methods: Vec<Stmt>, // each method is a Stmt::Function
    },
    Return(Option<Expr>),
}

/// Display impl for Expr (cover all variants)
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
            } => write!(f, "({} {} {})", operator.to_string(), left, right),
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
            Expr::Get { object, property } => write!(f, "(get {} {})", object, property),
            Expr::Set {
                object,
                property,
                value,
            } => {
                write!(f, "(set {} {} {})", object, property, value)
            }
            Expr::This => write!(f, "this"),
            Expr::Super { method } => write!(f, "(super {})", method),
        }
    }
}
