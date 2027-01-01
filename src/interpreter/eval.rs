use crate::error::{at, fail, Error, Pos};
use crate::parser::ast::{BinaryOp, Expr, ExprKind, FnDef, Items, Program, Stmt, UnaryOp};
use std::cell::{RefCell, RefMut};
use std::collections::HashMap;
use std::fmt;
use std::io::{self, Write};
use std::rc::Rc;

// A Rynix value: an integer, boolean, string, or function. This is the type
// `eval` produces.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Bool(bool),
    Str(String),
    // A function that can be stored, passed and returned.
    Function(Rc<Function>),
    // An array: an ordered list of values. May hold a mix of types, and may
    // nest (its elements are themselves Values).
    Array(Vec<Value>),
}

// One block's variables. Rc lets several owners share the scope: the block that
// is running, and every function created inside it. It is freed when the last
// owner is gone. RefCell lets any of them change a variable in it.
type Scope = Rc<RefCell<HashMap<String, Value>>>;

// A closure: the code of a function, plus the scopes that were around it when
// it was created. That is how it can still use them after their block has ended.
pub struct Function {
    name: Option<String>, // None for a lambda
    def: Rc<FnDef>,
    scopes: Vec<Scope>,
}

// Two function values are equal only if they are the very same function.
impl PartialEq for Function {
    fn eq(&self, other: &Function) -> bool {
        std::ptr::eq(self, other)
    }
}

// Written by hand: a function's scopes often contain the function itself, so a
// derived version would print forever.
impl fmt::Debug for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Function({:?})", self.name)
    }
}

// How a value prints to the user (e.g. the program's final result).
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(n) => write!(f, "{}", n),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Str(s) => write!(f, "{}", s),
            Value::Function(func) => match &func.name {
                Some(name) => write!(f, "<function {}>", name),
                None => write!(f, "<function>"),
            },
            Value::Array(items) => {
                write!(f, "[")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    // Quote strings INSIDE an array so [1, "hi"] is
                    // unambiguous, though a top-level string prints bare.
                    match item {
                        Value::Str(s) => write!(f, "\"{}\"", s)?,
                        other => write!(f, "{}", other)?,
                    }
                }
                write!(f, "]")
            }
        }
    }
}

// Pull an integer out of a value, or report a type error. Arithmetic and
// comparisons need integers; a boolean here is a mistake — we are strict,
// so booleans never act as numbers.
fn as_int(value: Value) -> Result<i64, String> {
    match value {
        Value::Int(n) => Ok(n),
        Value::Bool(_) => Err("expected a number, found a boolean".to_string()),
        Value::Str(_) => Err("expected a number, found a string".to_string()),
        Value::Array(_) => Err("expected a number, found an array".to_string()),
        Value::Function(_) => Err("expected a number, found a function".to_string()),
    }
}

// Pull a boolean out of a value, or report a type error. An `if` condition
// must be a boolean; `if 5 { }` is a type error.
fn as_bool(value: Value) -> Result<bool, String> {
    match value {
        Value::Bool(b) => Ok(b),
        Value::Int(_) => Err("expected a boolean, found a number".to_string()),
        Value::Str(_) => Err("expected a boolean, found a string".to_string()),
        Value::Array(_) => Err("expected a boolean, found an array".to_string()),
        Value::Function(_) => Err("expected a boolean, found a function".to_string()),
    }
}

// Rust's checked_* operations return None when the answer does not fit in an
// i64. Turn that into a normal Rynix error instead of crashing.
fn int_result(result: Option<i64>) -> Result<Value, String> {
    match result {
        Some(n) => Ok(Value::Int(n)),
        None => Err("integer overflow".to_string()),
    }
}

// Turn an index into a position inside an array of this length.
fn check_index(index: Value, len: usize) -> Result<usize, String> {
    let i = as_int(index)?;
    if i < 0 || i as usize >= len {
        return Err(format!("index {} out of bounds for array of length {}", i, len));
    }
    Ok(i as usize)
}

// A human-readable name for a value's type, used in operator error messages.
fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Int(_) => "number",
        Value::Bool(_) => "boolean",
        Value::Str(_) => "string",
        Value::Array(_) => "array",
        Value::Function(_) => "function",
    }
}

// The source symbol for a binary operator, for error messages.
fn op_symbol(op: &BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Modulo => "%",
        BinaryOp::Less => "<",
        BinaryOp::LessEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterEqual => ">=",
        BinaryOp::Equal => "==",
        BinaryOp::NotEqual => "!=",
    }
}

// Each Rynix call uses real Rust stack, so runaway recursion would crash the
// whole process. We stop at MAX_CALL_DEPTH with a normal error instead, and
// main runs the interpreter on a thread whose stack is big enough to get there.
pub const MAX_CALL_DEPTH: usize = 2000;
pub const STACK_SIZE: usize = 512 * 1024 * 1024;

// The interpreter state: a STACK of scopes, and the input and output. Blocks
// push/pop a scope; `let` and `fn` define in the innermost one. Lookup and
// assignment search innermost -> outermost.
pub struct Env {
    scopes: Vec<Scope>,
    // Printed lines go to the screen and input comes from the keyboard. Tests
    // set `capture`: then printed lines collect in `output`, and input takes
    // its lines from `typed`.
    capture: bool,
    output: Vec<String>,
    typed: Vec<String>,
    call_depth: usize, // how many function calls are currently active
}

impl Env {
    pub fn new() -> Env {
        Env {
            scopes: vec![Scope::default()], // one global scope to start
            capture: false,
            output: Vec::new(),
            typed: Vec::new(),
            call_depth: 0,
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(Scope::default());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    // `let`: define in the innermost scope (shadows an outer variable with
    // the same name, but only inside this scope).
    fn define(&mut self, name: &str, value: Value) {
        self.scopes
            .last_mut()
            .expect("there is always at least one scope")
            .borrow_mut()
            .insert(name.to_string(), value);
    }

    // The innermost scope that has this variable.
    fn find(&self, name: &str) -> Option<&Scope> {
        self.scopes.iter().rev().find(|scope| scope.borrow().contains_key(name))
    }

    fn get(&self, name: &str) -> Option<Value> {
        self.find(name)?.borrow().get(name).cloned()
    }

    // Like get, but gives access to the stored value itself, so an array can be
    // changed in place. While the result is alive its scope is locked, so never
    // call eval before letting go of it.
    fn get_mut(&self, name: &str) -> Option<RefMut<'_, Value>> {
        let vars = self.find(name)?.borrow_mut();
        RefMut::filter_map(vars, |vars| vars.get_mut(name)).ok()
    }

    // `=`: update an existing variable wherever it lives; error if nowhere.
    fn assign(&mut self, name: &str, value: Value) -> Result<(), String> {
        match self.get_mut(name) {
            Some(mut variable) => {
                *variable = value;
                Ok(())
            }
            None => Err(format!("cannot assign to undefined variable: {}", name)),
        }
    }

    // Make a function value that remembers the current scopes. Only the Rc
    // pointers are copied, so it shares the variables instead of copying them.
    fn make_function(&self, name: Option<String>, def: &Rc<FnDef>) -> Value {
        Value::Function(Rc::new(Function {
            name,
            def: Rc::clone(def),
            scopes: self.scopes.clone(),
        }))
    }

    fn define_function(&mut self, name: &str, def: &Rc<FnDef>) -> Result<(), String> {
        // `len(x)` should always mean the builtin to someone reading the code.
        if BUILTINS.contains(&name) {
            return Err(format!("cannot define '{}': it is a builtin function", name));
        }
        let func = self.make_function(Some(name.to_string()), def);
        self.define(name, func);
        Ok(())
    }

    // Enter a function call. The body sees the scopes the function was CREATED
    // in, plus a fresh one for its parameters, and never the caller's locals.
    // The caller's scopes are returned, to be put back afterwards.
    fn enter_call(&mut self, func: &Function) -> Vec<Scope> {
        self.call_depth += 1;
        let caller_scopes = std::mem::replace(&mut self.scopes, func.scopes.clone());
        self.push_scope();
        caller_scopes
    }

    fn leave_call(&mut self, caller_scopes: Vec<Scope>) {
        self.call_depth -= 1;
        self.scopes = caller_scopes;
    }

    fn print(&mut self, line: String) {
        if self.capture {
            self.output.push(line);
        } else {
            println!("{}", line);
        }
    }

    // Show a prompt and read one line, without its line ending.
    fn read_line(&mut self, prompt: &str) -> Result<String, String> {
        let no_more = "input: there is no more input to read".to_string();
        if self.capture {
            self.output.push(prompt.to_string());
            if self.typed.is_empty() {
                return Err(no_more);
            }
            return Ok(self.typed.remove(0));
        }

        print!("{}", prompt);
        io::stdout().flush().ok(); // no newline yet, so push the prompt out

        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) => Err(no_more),
            Ok(_) => Ok(line.trim_end_matches(['\r', '\n']).to_string()),
            Err(err) => Err(format!("input: {}", err)),
        }
    }
}

// Control-flow signal from running a statement: either it falls through
// normally (optionally producing an expression value), or something fired that
// has to unwind out of the enclosing blocks. `return` goes up to the call,
// `break` and `continue` only up to the nearest loop.
enum Flow {
    Normal(Option<Value>),
    Return(Value),
    Break,
    Continue,
}

// Runs programs in one Env that stays alive between them. A file is a single
// run; the REPL calls run once per line, so an earlier `let` or `fn` is still
// there later.
pub struct Session {
    env: Env,
}

impl Session {
    pub fn new() -> Session {
        Session { env: Env::new() }
    }

    // Run a program and return the value of its last expression, if any.
    pub fn run(&mut self, program: &Program) -> Result<Option<Value>, Error> {
        match exec_block(program, &mut self.env)? {
            Flow::Normal(value) => Ok(value),
            Flow::Return(value) => Ok(Some(value)),
            Flow::Break | Flow::Continue => unreachable!("the parser needs a loop"),
        }
    }
}

// Execute a list of statements. If one triggers a `return`, stop and
// propagate it; otherwise return the value of the last expression statement.
fn exec_block(statements: &[Stmt], env: &mut Env) -> Result<Flow, Error> {
    // Hoist: define the block's functions first, so a call may appear before
    // the definition and functions can call each other.
    for stmt in statements {
        if let Stmt::Function { name, def, pos } = stmt {
            at(*pos, env.define_function(name, def))?;
        }
    }

    let mut last_value = None;
    for stmt in statements {
        match exec(stmt, env)? {
            Flow::Normal(v) => last_value = v,
            unwinding => return Ok(unwinding),
        }
    }
    Ok(Flow::Normal(last_value))
}

// Run a block in its own fresh scope, popping it even on error or return.
fn exec_scoped_block(statements: &[Stmt], env: &mut Env) -> Result<Flow, Error> {
    env.push_scope();
    let result = exec_block(statements, env);
    env.pop_scope();
    result
}

fn exec(stmt: &Stmt, env: &mut Env) -> Result<Flow, Error> {
    match stmt {
        Stmt::Let { name, value } => {
            let v = eval(value, env)?;
            env.define(name, v);
            Ok(Flow::Normal(None))
        }

        Stmt::Assign { name, value, pos } => {
            let v = eval(value, env)?;
            at(*pos, env.assign(name, v))?;
            Ok(Flow::Normal(None))
        }

        Stmt::IndexAssign { name, index, value, pos } => {
            // Evaluate the index and the new value BEFORE borrowing the array
            // mutably: eval may need the same scope.
            let i = eval(index, env)?;
            let v = eval(value, env)?;
            let Some(mut variable) = env.get_mut(name) else {
                return fail(*pos, format!("cannot assign to undefined variable: {}", name));
            };
            match &mut *variable {
                Value::Array(items) => {
                    let i = at(index.start(), check_index(i, items.len()))?;
                    items[i] = v;
                    Ok(Flow::Normal(None))
                }
                other => fail(*pos, format!("cannot index a {}", type_name(other))),
            }
        }

        Stmt::If {
            condition,
            then_block,
            else_block,
        } => {
            let flow = if check_condition(condition, env)? {
                exec_scoped_block(then_block, env)?
            } else if let Some(else_statements) = else_block {
                exec_scoped_block(else_statements, env)?
            } else {
                Flow::Normal(None)
            };
            // A `return`, `break` or `continue` inside the branch must escape;
            // otherwise no value.
            match flow {
                Flow::Normal(_) => Ok(Flow::Normal(None)),
                unwinding => Ok(unwinding),
            }
        }

        // What to loop over is worked out once, before the first round. So an
        // array is a copy, and changing the original does not affect the loop.
        Stmt::For { name, items, body } => match items {
            Items::Range(start, end) => {
                let first = eval_int_at(start, env)?;
                let last = eval_int_at(end, env)?;
                exec_for(name, (first..last).map(Value::Int), body, env)
            }
            Items::Each(expr) => match eval(expr, env)? {
                Value::Array(values) => exec_for(name, values.into_iter(), body, env),
                other => {
                    let message = format!(
                        "for needs a range or an array, found a {}",
                        type_name(&other)
                    );
                    fail(expr.start(), message)
                }
            },
        },

        Stmt::Break => Ok(Flow::Break),
        Stmt::Continue => Ok(Flow::Continue),

        Stmt::While { condition, body } => {
            while check_condition(condition, env)? {
                match exec_scoped_block(body, env)? {
                    Flow::Return(v) => return Ok(Flow::Return(v)),
                    Flow::Break => break,
                    Flow::Normal(_) | Flow::Continue => {}
                }
            }
            Ok(Flow::Normal(None))
        }

        Stmt::Print(expr) => {
            let v = eval(expr, env)?;
            env.print(format!("{}", v));
            Ok(Flow::Normal(None))
        }

        // Functions are hoisted in `run`; defining here too lets a definition
        // reached at runtime work (and harmlessly re-registers a hoisted one).
        Stmt::Function { name, def, pos } => {
            at(*pos, env.define_function(name, def))?;
            Ok(Flow::Normal(None))
        }

        // return: stop and carry this value up to the enclosing call.
        Stmt::Return(expr) => {
            let v = eval(expr, env)?;
            Ok(Flow::Return(v))
        }

        Stmt::Expression(expr) => {
            let v = eval(expr, env)?;
            Ok(Flow::Normal(Some(v)))
        }
    }
}

// Run a loop body once per value. Each round gets its own scope holding the
// loop variable, so the variable is gone when the loop ends.
fn exec_for(
    name: &str,
    values: impl Iterator<Item = Value>,
    body: &[Stmt],
    env: &mut Env,
) -> Result<Flow, Error> {
    for value in values {
        env.push_scope();
        env.define(name, value);
        let result = exec_block(body, env);
        env.pop_scope();
        match result? {
            Flow::Return(v) => return Ok(Flow::Return(v)),
            Flow::Break => break,
            Flow::Normal(_) | Flow::Continue => {}
        }
    }
    Ok(Flow::Normal(None))
}

fn eval_int_at(expr: &Expr, env: &mut Env) -> Result<i64, Error> {
    let value = eval(expr, env)?;
    at(expr.start(), as_int(value))
}

fn check_condition(condition: &Expr, env: &mut Env) -> Result<bool, Error> {
    let value = eval(condition, env)?;
    at(condition.start(), as_bool(value))
}

// Evaluate an expression to a value. Takes &mut Env because a function call
// needs to push a scope and may print.
pub fn eval(expr: &Expr, env: &mut Env) -> Result<Value, Error> {
    match &expr.kind {
        // The lexer only lets digits through, so the one way to fail is size.
        ExprKind::Number(text) => match text.parse::<i64>() {
            Ok(n) => Ok(Value::Int(n)),
            Err(_) => fail(expr.pos, format!("number too large: {}", text)),
        },

        ExprKind::Bool(b) => Ok(Value::Bool(*b)),

        ExprKind::Str(s) => Ok(Value::Str(s.clone())),

        ExprKind::Array(elements) => {
            let mut values = Vec::new();
            for e in elements {
                values.push(eval(e, env)?);
            }
            Ok(Value::Array(values))
        }

        ExprKind::Index { target, index } => {
            let target_val = eval(target, env)?;
            let index_val = eval(index, env)?;
            match target_val {
                Value::Array(items) => {
                    let i = at(index.start(), check_index(index_val, items.len()))?;
                    Ok(items[i].clone())
                }
                other => fail(target.start(), format!("cannot index a {}", type_name(&other))),
            }
        }

        ExprKind::Identifier(name) => match env.get(name) {
            Some(value) => Ok(value),
            None => fail(expr.pos, format!("undefined variable: {}", name)),
        },

        ExprKind::Lambda(def) => Ok(env.make_function(None, def)),

        ExprKind::Unary { op, operand } => {
            let value = eval(operand, env)?;
            at(expr.pos, apply_unary(op, value))
        }

        ExprKind::Binary { left, op, right } => {
            let l = eval(left, env)?;
            let r = eval(right, env)?;
            at(expr.pos, apply_binary(op, l, r))
        }

        ExprKind::Call { callee, args } => call(callee, args, expr.pos, env),
    }
}

// Run callee(args). The arguments are evaluated in the CALLER's scopes, then the
// body runs in the function's own. A `return` gives the call's value; falling
// off the end yields 0.
fn call(callee: &Expr, args: &[Expr], pos: Pos, env: &mut Env) -> Result<Value, Error> {
    let func = match &callee.kind {
        ExprKind::Identifier(name) => match env.get(name) {
            Some(Value::Function(func)) => func,
            // Builtins are not variables, so they are looked up last. They parse
            // like any other call; only the evaluator knows about them.
            _ if BUILTINS.contains(&name.as_str()) => return call_builtin(name, args, pos, env),
            Some(_) => return fail(pos, format!("'{}' is not a function", name)),
            None => return fail(pos, format!("undefined function: {}", name)),
        },
        _ => match eval(callee, env)? {
            Value::Function(func) => func,
            other => return fail(pos, format!("cannot call a {}", type_name(&other))),
        },
    };

    let params = &func.def.params;
    if args.len() != params.len() {
        let message = format!(
            "{} expects {} argument(s), got {}",
            describe(callee, &func),
            params.len(),
            args.len()
        );
        return fail(pos, message);
    }
    let mut arg_values = Vec::new();
    for a in args {
        arg_values.push(eval(a, env)?);
    }
    if env.call_depth >= MAX_CALL_DEPTH {
        let message = format!(
            "too much recursion: {} went past {} nested calls",
            describe(callee, &func),
            MAX_CALL_DEPTH
        );
        return fail(pos, message);
    }

    let caller_scopes = env.enter_call(&func);
    for (param, value) in params.iter().zip(arg_values) {
        env.define(param, value);
    }
    let outcome = exec_block(&func.def.body, env);
    env.leave_call(caller_scopes);
    match outcome? {
        Flow::Return(v) => Ok(v),
        Flow::Normal(_) => Ok(Value::Int(0)),
        Flow::Break | Flow::Continue => unreachable!("the parser needs a loop"),
    }
}

// What to call a function in an error: the name used in the call if there is
// one, otherwise its own name.
fn describe(callee: &Expr, func: &Function) -> String {
    match (&callee.kind, &func.name) {
        (ExprKind::Identifier(name), _) | (_, Some(name)) => format!("function '{}'", name),
        _ => "this function".to_string(),
    }
}

fn apply_unary(op: &UnaryOp, value: Value) -> Result<Value, String> {
    match op {
        UnaryOp::Negate => int_result(as_int(value)?.checked_neg()),
    }
}

// Choose what to do from the operator TOGETHER WITH the operand types. That is
// what lets `+` mean "add numbers" or "join strings" depending on what it gets.
fn apply_binary(op: &BinaryOp, l: Value, r: Value) -> Result<Value, String> {
    match (op, l, r) {
        // Arithmetic: numbers only.
        (BinaryOp::Add, Value::Int(a), Value::Int(b)) => int_result(a.checked_add(b)),
        (BinaryOp::Subtract, Value::Int(a), Value::Int(b)) => int_result(a.checked_sub(b)),
        (BinaryOp::Multiply, Value::Int(a), Value::Int(b)) => int_result(a.checked_mul(b)),
        (BinaryOp::Divide, Value::Int(a), Value::Int(b)) => {
            if b == 0 {
                Err("division by zero".to_string())
            } else {
                int_result(a.checked_div(b))
            }
        }
        (BinaryOp::Modulo, Value::Int(a), Value::Int(b)) => {
            if b == 0 {
                Err("modulo by zero".to_string())
            } else {
                int_result(a.checked_rem(b))
            }
        }

        // String concatenation: + joins two strings.
        (BinaryOp::Add, Value::Str(a), Value::Str(b)) => Ok(Value::Str(a + &b)),

        // Ordering: numbers compared numerically.
        (BinaryOp::Less, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a < b)),
        (BinaryOp::LessEqual, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a <= b)),
        (BinaryOp::Greater, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a > b)),
        (BinaryOp::GreaterEqual, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a >= b)),

        // Ordering: strings compared lexicographically (by char code),
        // so "Apple" < "banana" because 'A' (65) comes before 'b' (98).
        (BinaryOp::Less, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a < b)),
        (BinaryOp::LessEqual, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a <= b)),
        (BinaryOp::Greater, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a > b)),
        (BinaryOp::GreaterEqual, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a >= b)),

        // Equality: both sides must be the same type.
        (BinaryOp::Equal, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a == b)),
        (BinaryOp::Equal, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a == b)),
        (BinaryOp::Equal, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a == b)),
        (BinaryOp::Equal, Value::Array(a), Value::Array(b)) => Ok(Value::Bool(a == b)),
        (BinaryOp::NotEqual, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a != b)),
        (BinaryOp::NotEqual, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a != b)),
        (BinaryOp::NotEqual, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a != b)),
        (BinaryOp::NotEqual, Value::Array(a), Value::Array(b)) => Ok(Value::Bool(a != b)),

        // Anything else is a type error: the operator was given
        // operand types it does not support (e.g. string + number).
        (bad_op, a, b) => Err(format!(
            "operator {} cannot be applied to {} and {}",
            op_symbol(bad_op),
            type_name(&a),
            type_name(&b)
        )),
    }
}

const BUILTINS: [&str; 5] = ["str", "int", "len", "push", "input"];

// Run a builtin function: one the language provides, written in Rust.
// `pos` is where the call is; a wrong argument is reported at that argument.
fn call_builtin(name: &str, args: &[Expr], pos: Pos, env: &mut Env) -> Result<Value, Error> {
    let start = |i: usize| args[i].start();
    match name {
        // str(x): any value as text.
        "str" => {
            at(pos, expect_args(name, args, 1))?;
            let value = eval(&args[0], env)?;
            Ok(Value::Str(format!("{}", value)))
        }

        // int(x): text to a number. Spaces around the number are fine.
        "int" => {
            at(pos, expect_args(name, args, 1))?;
            match eval(&args[0], env)? {
                Value::Int(n) => Ok(Value::Int(n)),
                Value::Str(s) => match s.trim().parse() {
                    Ok(n) => Ok(Value::Int(n)),
                    Err(_) => fail(start(0), format!("int cannot turn \"{}\" into a number", s)),
                },
                other => fail(
                    start(0),
                    format!("int expects a string or number, found a {}", type_name(&other)),
                ),
            }
        }

        // len(x): characters in a string (not bytes), or elements in an array.
        "len" => {
            at(pos, expect_args(name, args, 1))?;
            match eval(&args[0], env)? {
                Value::Str(s) => Ok(Value::Int(s.chars().count() as i64)),
                Value::Array(items) => Ok(Value::Int(items.len() as i64)),
                other => fail(
                    start(0),
                    format!("len expects a string or array, found a {}", type_name(&other)),
                ),
            }
        }

        // push(a, x): append in place and return the new length. It changes its
        // first argument, so that must be a variable, not a temporary value.
        "push" => {
            at(pos, expect_args(name, args, 2))?;
            let target = match &args[0].kind {
                ExprKind::Identifier(n) => n,
                _ => {
                    let message = "push's first argument must be an array variable";
                    return fail(start(0), message.to_string());
                }
            };
            let value = eval(&args[1], env)?;
            let Some(mut variable) = env.get_mut(target) else {
                return fail(start(0), format!("undefined variable: {}", target));
            };
            match &mut *variable {
                Value::Array(items) => {
                    items.push(value);
                    Ok(Value::Int(items.len() as i64))
                }
                other => {
                    fail(start(0), format!("push expects an array, found a {}", type_name(other)))
                }
            }
        }

        // input() or input(prompt): read a line. Always a string; use int().
        "input" => {
            if args.len() > 1 {
                return fail(pos, format!("input expects 0 or 1 arguments, got {}", args.len()));
            }
            let prompt = match args.first() {
                Some(arg) => format!("{}", eval(arg, env)?),
                None => String::new(),
            };
            Ok(Value::Str(at(pos, env.read_line(&prompt))?))
        }

        _ => unreachable!("'{}' is in BUILTINS but not handled", name),
    }
}

fn expect_args(name: &str, args: &[Expr], count: usize) -> Result<(), String> {
    if args.len() == count {
        return Ok(());
    }
    let word = if count == 1 { "argument" } else { "arguments" };
    Err(format!("{} expects {} {}, got {}", name, count, word, args.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lexer::Lexer;
    use crate::parser::parser::Parser;

    struct Output {
        printed: Vec<String>,
        value: Option<Value>,
    }

    // A session whose printed lines are collected instead of shown.
    fn capturing_session() -> Session {
        let mut s = Session::new();
        s.env.capture = true;
        s
    }

    fn run_str(source: &str) -> Result<Output, Error> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        let program = parser.parse()?;
        let mut s = capturing_session();
        let value = s.run(&program)?;
        Ok(Output { printed: s.env.output, value })
    }

    // Run a program expected to yield an integer value.
    fn eval_int(source: &str) -> Result<i64, Error> {
        match run_str(source)?.value.expect("expected a value") {
            Value::Int(n) => Ok(n),
            Value::Bool(b) => panic!("expected an integer, got boolean {}", b),
            Value::Str(s) => panic!("expected an integer, got string {:?}", s),
            Value::Function(s) => panic!("expected an integer, got function {:?}", s),
            Value::Array(a) => panic!("expected an integer, got array {:?}", a),
        }
    }

    // Run a program expected to yield a boolean value.
    fn eval_bool(source: &str) -> bool {
        match run_str(source).unwrap().value.expect("expected a value") {
            Value::Bool(b) => b,
            Value::Int(n) => panic!("expected a boolean, got integer {}", n),
            Value::Str(s) => panic!("expected a boolean, got string {:?}", s),
            Value::Function(s) => panic!("expected a boolean, got function {:?}", s),
            Value::Array(a) => panic!("expected a boolean, got array {:?}", a),
        }
    }

    // Run a program and return its printed output as one string.
    fn output_of(source: &str) -> String {
        run_str(source).unwrap().printed.join("\n")
    }

    #[test]
    fn single_number() {
        assert_eq!(eval_int("42").unwrap(), 42);
    }

    #[test]
    fn precedence_is_obeyed() {
        assert_eq!(eval_int("1 + 2 * 3").unwrap(), 7);
    }

    #[test]
    fn division_by_zero_errors() {
        assert!(eval_int("10 / 0").is_err());
    }

    #[test]
    fn simple_negation() {
        assert_eq!(eval_int("-5").unwrap(), -5);
    }

    #[test]
    fn double_negation_cancels() {
        assert_eq!(eval_int("--5").unwrap(), 5);
    }

    #[test]
    fn negation_precedence() {
        assert_eq!(eval_int("-2 + 3").unwrap(), 1);
    }

    #[test]
    fn variable_depends_on_earlier_variable() {
        assert_eq!(eval_int("let x = 5\nlet y = x + 2\ny * 10").unwrap(), 70);
    }

    #[test]
    fn redefining_with_let_overwrites() {
        assert_eq!(eval_int("let x = 5\nlet x = 10\nx").unwrap(), 10);
    }

    #[test]
    fn undefined_variable_errors() {
        assert!(eval_int("x + 1").is_err());
    }

    #[test]
    fn assignment_changes_value() {
        assert_eq!(eval_int("let x = 5\nx = 10\nx").unwrap(), 10);
    }

    #[test]
    fn assignment_uses_current_values() {
        assert_eq!(eval_int("let x = 5\nx = x + 1\nx").unwrap(), 6);
    }

    #[test]
    fn assignment_affects_later_expression() {
        assert_eq!(eval_int("let x = 5\nx = 20\nx * 2").unwrap(), 40);
    }

    #[test]
    fn assign_to_undefined_variable_errors() {
        assert!(eval_int("x = 10").is_err());
    }

    #[test]
    fn assign_uses_another_variable() {
        assert_eq!(eval_int("let x = 5\nlet y = 3\nx = y + 1\nx").unwrap(), 4);
    }

    // --- Booleans and strict type checking (B1) ---

    #[test]
    fn true_evaluates_to_bool() {
        assert_eq!(eval_bool("true"), true);
    }

    #[test]
    fn false_evaluates_to_bool() {
        assert_eq!(eval_bool("false"), false);
    }

    #[test]
    fn boolean_can_be_stored_in_a_variable() {
        assert_eq!(eval_bool("let b = true\nb"), true);
    }

    #[test]
    fn boolean_can_be_reassigned() {
        assert_eq!(eval_bool("let b = true\nb = false\nb"), false);
    }

    #[test]
    fn adding_a_boolean_is_a_type_error() {
        assert!(run_str("1 + true").is_err());
    }

    #[test]
    fn negating_a_boolean_is_a_type_error() {
        assert!(run_str("-true").is_err());
    }

    #[test]
    fn boolean_times_number_is_a_type_error() {
        assert!(run_str("true * 3").is_err());
    }

    // --- Comparisons (B2) ---

    #[test]
    fn less_than_true() {
        assert_eq!(eval_bool("3 < 5"), true);
    }

    #[test]
    fn less_than_false() {
        assert_eq!(eval_bool("5 < 3"), false);
    }

    #[test]
    fn greater_or_equal() {
        assert_eq!(eval_bool("5 >= 5"), true);
        assert_eq!(eval_bool("4 >= 5"), false);
    }

    #[test]
    fn equality() {
        assert_eq!(eval_bool("7 == 7"), true);
        assert_eq!(eval_bool("7 == 8"), false);
    }

    #[test]
    fn inequality() {
        assert_eq!(eval_bool("3 != 4"), true);
        assert_eq!(eval_bool("4 != 4"), false);
    }

    #[test]
    fn comparison_runs_after_arithmetic() {
        // (1 + 2) < 3  ->  3 < 3  ->  false
        assert_eq!(eval_bool("1 + 2 < 3"), false);
        assert_eq!(eval_bool("1 + 2 <= 3"), true);
    }

    #[test]
    fn comparison_result_can_be_stored() {
        assert_eq!(eval_bool("let big = 10 > 3\nbig"), true);
    }

    #[test]
    fn comparing_a_boolean_is_a_type_error() {
        // strict: < needs integers; true < 5 is a type error
        assert!(run_str("true < 5").is_err());
    }

    #[test]
    fn chained_comparison_is_a_type_error() {
        // 1 < 2 < 3 parses as (1 < 2) < 3 = true < 3 -> type error
        assert!(run_str("1 < 2 < 3").is_err());
    }
    // --- Control flow: if / else ---

    #[test]
    fn if_true_runs_then_block() {
        assert_eq!(eval_int("let r = 0\nif 1 < 2 { r = 10 }\nr").unwrap(), 10);
    }

    #[test]
    fn if_false_skips_then_block() {
        assert_eq!(eval_int("let r = 0\nif 2 < 1 { r = 10 }\nr").unwrap(), 0);
    }

    #[test]
    fn if_else_takes_else_branch() {
        assert_eq!(
            eval_int("let r = 0\nif 2 < 1 { r = 10 } else { r = 20 }\nr").unwrap(),
            20
        );
    }

    #[test]
    fn else_if_chain_picks_the_right_branch() {
        assert_eq!(
            eval_int("let x = 5\nlet r = 0\nif x > 10 { r = 1 } else if x > 3 { r = 2 } else { r = 3 }\nr").unwrap(),
            2
        );
    }

    #[test]
    fn non_boolean_condition_is_a_type_error() {
        assert!(run_str("if 5 { }").is_err());
    }

    #[test]
    fn assignment_in_block_updates_outer_variable() {
        // `=` reaches outward to the existing variable, so this persists.
        assert_eq!(eval_int("let r = 0\nif true { r = 9 }\nr").unwrap(), 9);
    }

    #[test]
    fn let_in_block_does_not_leak() {
        // A `let` inside a block is block-local; it is gone afterwards.
        assert!(run_str("if true { let y = 2 }\ny").is_err());
    }

    #[test]
    fn inner_let_shadows_outer_without_changing_it() {
        // Inner `let x` shadows the outer x only inside the block.
        assert_eq!(eval_int("let x = 1\nif true { let x = 99 }\nx").unwrap(), 1);
    }

    #[test]
    fn let_in_loop_body_does_not_leak() {
        assert!(run_str("let i = 0\nwhile i < 1 { let t = 5\ni = i + 1 }\nt").is_err());
    }

    #[test]
    fn nested_if_runs_inner_block() {
        assert_eq!(eval_int("let r = 0\nif true { if 2 > 1 { r = 7 } }\nr").unwrap(), 7);
    }
    // --- Control flow: while loops ---

    #[test]
    fn while_sums_numbers() {
        // 1 + 2 + 3 + 4 + 5 = 15
        assert_eq!(
            eval_int("let i = 1\nlet sum = 0\nwhile i <= 5 { sum = sum + i\ni = i + 1 }\nsum").unwrap(),
            15
        );
    }

    #[test]
    fn while_false_condition_never_runs() {
        assert_eq!(eval_int("let r = 0\nwhile false { r = 1 }\nr").unwrap(), 0);
    }

    #[test]
    fn while_counts_down() {
        assert_eq!(
            eval_int("let n = 3\nlet count = 0\nwhile n > 0 { n = n - 1\ncount = count + 1 }\ncount").unwrap(),
            3
        );
    }

    #[test]
    fn while_condition_must_be_boolean() {
        assert!(run_str("while 1 { }").is_err());
    }
    // --- print ---

    #[test]
    fn print_outputs_a_number() {
        assert_eq!(output_of("print 42"), "42");
    }

    #[test]
    fn print_outputs_a_boolean() {
        assert_eq!(output_of("print 3 < 5"), "true");
    }

    #[test]
    fn print_evaluates_the_expression() {
        assert_eq!(output_of("print 2 + 3 * 4"), "14");
    }

    #[test]
    fn print_in_a_loop_shows_each_step() {
        assert_eq!(
            output_of("let i = 1\nwhile i <= 3 { print i\ni = i + 1 }"),
            "1\n2\n3"
        );
    }

    #[test]
    fn print_undefined_variable_errors() {
        assert!(run_str("print x").is_err());
    }
    // --- functions ---

    #[test]
    fn function_returns_a_value() {
        assert_eq!(eval_int("fn add(a, b) { return a + b }\nadd(2, 3)").unwrap(), 5);
    }

    #[test]
    fn function_with_no_params() {
        assert_eq!(eval_int("fn answer() { return 42 }\nanswer()").unwrap(), 42);
    }

    #[test]
    fn function_without_return_yields_zero() {
        assert_eq!(eval_int("fn noop() { let x = 1 }\nnoop()").unwrap(), 0);
    }

    #[test]
    fn recursion_factorial() {
        let src = "fn fact(n) { if n <= 1 { return 1 }\nreturn n * fact(n - 1) }\nfact(5)";
        assert_eq!(eval_int(src).unwrap(), 120);
    }

    #[test]
    fn call_before_definition_works_via_hoisting() {
        assert_eq!(eval_int("let r = sq(4)\nfn sq(n) { return n * n }\nr").unwrap(), 16);
    }

    #[test]
    fn function_does_not_see_caller_locals() {
        // x is local to the if-block; the function must NOT see it.
        assert!(run_str("fn f() { return x }\nif true { let x = 5\nf() }").is_err());
    }

    #[test]
    fn function_does_see_globals() {
        assert_eq!(eval_int("let g = 7\nfn getg() { return g }\ngetg()").unwrap(), 7);
    }

    #[test]
    fn wrong_argument_count_errors() {
        assert!(run_str("fn add(a, b) { return a + b }\nadd(1)").is_err());
    }

    #[test]
    fn undefined_function_errors() {
        assert!(run_str("nope(1)").is_err());
    }

    #[test]
    fn return_from_inside_a_loop() {
        let src = "fn firstBig(limit) { let i = 1\nwhile i <= 100 { if i > limit { return i }\ni = i + 1 }\nreturn 0 }\nfirstBig(5)";
        assert_eq!(eval_int(src).unwrap(), 6);
    }

    #[test]
    fn a_function_can_print() {
        assert_eq!(output_of("fn show(n) { print n * 10\nreturn 0 }\nshow(3)"), "30");
    }

    #[test]
    fn string_literal_prints() {
        assert_eq!(output_of("print \"hello\""), "hello");
    }

    #[test]
    fn string_concatenation() {
        assert_eq!(output_of("print \"foo\" + \"bar\""), "foobar");
    }

    #[test]
    fn string_escapes_are_decoded() {
        assert_eq!(output_of("print \"a\\tb\""), "a\tb");
    }

    #[test]
    fn string_equality_and_inequality() {
        assert!(eval_bool("\"a\" == \"a\""));
        assert!(!eval_bool("\"a\" == \"b\""));
        assert!(eval_bool("\"a\" != \"b\""));
    }

    #[test]
    fn string_ordering_is_lexicographic() {
        assert!(eval_bool("\"Apple\" < \"banana\""));
        assert!(eval_bool("\"abc\" < \"abd\""));
    }

    #[test]
    fn string_plus_number_is_a_type_error() {
        assert!(run_str("\"x\" + 1").is_err());
    }

    #[test]
    fn string_compared_to_number_is_a_type_error() {
        assert!(run_str("\"x\" < 1").is_err());
    }

    #[test]
    fn strings_flow_through_variables_and_functions() {
        let out = output_of("fn greet(who) { return \"hi \" + who }\nlet name = \"sam\"\nprint greet(name)");
        assert_eq!(out, "hi sam");
    }

    #[test]
    fn str_converts_a_number() {
        assert_eq!(output_of("print str(42)"), "42");
    }

    #[test]
    fn str_converts_a_boolean() {
        assert_eq!(output_of("print str(true)"), "true");
    }

    #[test]
    fn str_of_a_string_is_unchanged() {
        assert_eq!(output_of("print str(\"hi\")"), "hi");
    }

    #[test]
    fn str_enables_number_concatenation() {
        assert_eq!(output_of("print \"n = \" + str(2 + 3)"), "n = 5");
    }

    #[test]
    fn str_with_wrong_arity_errors() {
        assert!(run_str("str(1, 2)").is_err());
        assert!(run_str("str()").is_err());
    }

    #[test]
    fn function_stored_in_a_variable_can_be_called() {
        let src = "fn square(n) { return n * n }\nlet f = square\nf(6)";
        assert_eq!(eval_int(src).unwrap(), 36);
    }

    #[test]
    fn function_passed_as_argument() {
        let src = "fn square(n) { return n * n }\nfn apply(g, x) { return g(x) }\napply(square, 7)";
        assert_eq!(eval_int(src).unwrap(), 49);
    }

    #[test]
    fn function_returned_from_a_function() {
        let src = "fn square(n) { return n * n }\nfn pick() { return square }\nlet h = pick()\nh(5)";
        assert_eq!(eval_int(src).unwrap(), 25);
    }

    #[test]
    fn bare_function_name_is_a_value() {
        assert_eq!(output_of("fn f(n) { return n }\nprint f"), "<function f>");
    }

    #[test]
    fn calling_a_non_function_errors() {
        assert!(run_str("let x = 5\nx(3)").is_err());
    }

    #[test]
    fn local_variable_shadows_a_function_name() {
        let src = "fn square(n) { return n * n }\nfn use_it(square) { return square + 1 }\nuse_it(10)";
        assert_eq!(eval_int(src).unwrap(), 11);
    }

    #[test]
    fn modulo_basic() {
        assert_eq!(eval_int("10 % 3").unwrap(), 1);
        assert_eq!(eval_int("12 % 4").unwrap(), 0);
    }

    #[test]
    fn modulo_precedence_matches_multiplication() {
        assert_eq!(eval_int("7 + 10 % 3").unwrap(), 8);
    }

    #[test]
    fn modulo_is_left_associative() {
        assert_eq!(eval_int("20 % 7 % 4").unwrap(), 2);
    }

    #[test]
    fn modulo_follows_sign_of_dividend() {
        assert_eq!(eval_int("-7 % 3").unwrap(), -1);
        assert_eq!(eval_int("7 % 3").unwrap(), 1);
    }

    #[test]
    fn modulo_by_zero_errors() {
        assert!(eval_int("5 % 0").is_err());
    }

    #[test]
    fn modulo_on_a_string_is_a_type_error() {
        assert!(run_str("\"x\" % 2").is_err());
    }

    // Parse a source string into a program (no execution), for Session tests.
    fn parse_program(source: &str) -> Program {
        let tokens = Lexer::new(source).tokenize().unwrap();
        Parser::new(tokens).parse().unwrap()
    }

    #[test]
    fn session_persists_variables_across_inputs() {
        let mut s = Session::new();
        s.run(&parse_program("let x = 5")).unwrap();
        let out = s.run(&parse_program("x + 1")).unwrap();
        assert_eq!(out, Some(Value::Int(6)));
    }

    #[test]
    fn session_persists_functions_across_inputs() {
        let mut s = Session::new();
        s.run(&parse_program("fn sq(n) { return n * n }")).unwrap();
        let out = s.run(&parse_program("sq(7)")).unwrap();
        assert_eq!(out, Some(Value::Int(49)));
    }

    #[test]
    fn output_before_an_error_is_kept() {
        let mut s = capturing_session();
        assert!(s.run(&parse_program("print 1\nprint 2\nprint 1 / 0")).is_err());
        assert_eq!(s.env.output, vec!["1", "2"]);
    }

    #[test]
    fn session_survives_an_error_and_keeps_state() {
        let mut s = Session::new();
        s.run(&parse_program("let x = 10")).unwrap();
        assert!(s.run(&parse_program("x + true")).is_err());
        let out = s.run(&parse_program("x")).unwrap();
        assert_eq!(out, Some(Value::Int(10)));
    }

    #[test]
    fn session_echoes_expression_value_but_not_statement() {
        let mut s = Session::new();
        let expr = s.run(&parse_program("2 + 3")).unwrap();
        assert_eq!(expr, Some(Value::Int(5)));
        let stmt = s.run(&parse_program("let y = 1")).unwrap();
        assert_eq!(stmt, None);
    }

    #[test]
    fn boolean_equality() {
        assert!(eval_bool("true == true"));
        assert!(!eval_bool("true == false"));
        assert!(eval_bool("true != false"));
        assert!(!eval_bool("false != false"));
    }

    #[test]
    fn comparison_results_can_be_compared() {
        assert!(eval_bool("(1 < 2) == (3 > 2)"));
    }

    #[test]
    fn cross_type_equality_is_still_a_type_error() {
        assert!(run_str("1 == true").is_err());
    }

    #[test]
    fn len_of_a_string() {
        assert_eq!(eval_int("len(\"hello\")").unwrap(), 5);
        assert_eq!(eval_int("len(\"\")").unwrap(), 0);
    }

    #[test]
    fn len_counts_characters_after_escapes() {
        assert_eq!(eval_int("len(\"a\\tb\")").unwrap(), 3);
    }

    #[test]
    fn len_of_a_non_string_is_a_type_error() {
        assert!(run_str("len(42)").is_err());
    }

    #[test]
    fn len_with_wrong_arity_errors() {
        assert!(run_str("len()").is_err());
        assert!(run_str("len(\"a\", \"b\")").is_err());
    }

    #[test]
    fn array_literal_prints() {
        assert_eq!(output_of("print [1, 2, 3]"), "[1, 2, 3]");
    }

    #[test]
    fn empty_array_prints() {
        assert_eq!(output_of("print []"), "[]");
    }

    #[test]
    fn array_quotes_strings_inside() {
        assert_eq!(output_of("print [1, \"hi\", true]"), "[1, \"hi\", true]");
    }

    #[test]
    fn arrays_can_nest() {
        assert_eq!(output_of("print [[1, 2], [3, 4]]"), "[[1, 2], [3, 4]]");
    }

    #[test]
    fn len_of_an_array() {
        assert_eq!(eval_int("len([10, 20, 30])").unwrap(), 3);
        assert_eq!(eval_int("len([])").unwrap(), 0);
    }

    #[test]
    fn array_equality() {
        assert!(eval_bool("[1, 2, 3] == [1, 2, 3]"));
        assert!(!eval_bool("[1, 2] == [1, 2, 3]"));
        assert!(eval_bool("[1, 2] != [2, 1]"));
    }

    #[test]
    fn array_can_hold_mixed_types() {
        assert_eq!(eval_int("len([1, \"two\", true])").unwrap(), 3);
    }

    #[test]
    fn array_elements_are_evaluated() {
        assert_eq!(output_of("let x = 5\nprint [x, x + 1, x * 2]"), "[5, 6, 10]");
    }

    #[test]
    fn array_indexing_reads_elements() {
        assert_eq!(eval_int("let a = [10, 20, 30]\na[0]").unwrap(), 10);
        assert_eq!(eval_int("let a = [10, 20, 30]\na[2]").unwrap(), 30);
    }

    #[test]
    fn index_with_an_expression() {
        assert_eq!(eval_int("let a = [5, 6, 7]\nlet i = 1\na[i + 1]").unwrap(), 7);
    }

    #[test]
    fn index_a_literal_directly() {
        assert_eq!(eval_int("[100, 200][1]").unwrap(), 200);
    }

    #[test]
    fn nested_array_indexing() {
        assert_eq!(eval_int("let m = [[1, 2], [3, 4]]\nm[1][0]").unwrap(), 3);
    }

    #[test]
    fn index_out_of_bounds_errors() {
        assert!(run_str("let a = [1, 2, 3]\na[5]").is_err());
        assert!(run_str("let a = [1, 2, 3]\na[0 - 1]").is_err());
    }

    #[test]
    fn indexing_a_non_array_errors() {
        assert!(run_str("let x = 5\nx[0]").is_err());
    }

    #[test]
    fn index_must_be_an_integer() {
        assert!(run_str("let a = [1, 2]\na[true]").is_err());
    }

    #[test]
    fn element_assignment_changes_in_place() {
        assert_eq!(output_of("let a = [1, 2, 3]\na[1] = 20\nprint a"), "[1, 20, 3]");
    }

    #[test]
    fn element_assignment_out_of_bounds_errors() {
        assert!(run_str("let a = [1, 2]\na[5] = 9").is_err());
    }

    #[test]
    fn element_assignment_on_non_array_errors() {
        assert!(run_str("let x = 5\nx[0] = 9").is_err());
    }

    #[test]
    fn push_appends_and_returns_new_length() {
        assert_eq!(eval_int("let a = [1, 2]\npush(a, 3)").unwrap(), 3);
    }

    #[test]
    fn push_mutates_the_array() {
        assert_eq!(output_of("let a = [1, 2]\npush(a, 3)\nprint a"), "[1, 2, 3]");
    }

    #[test]
    fn push_builds_an_array_in_a_loop() {
        let src = "let a = []\nlet i = 1\nwhile i <= 3 {\npush(a, i * i)\ni = i + 1\n}\nprint a";
        assert_eq!(output_of(src), "[1, 4, 9]");
    }

    #[test]
    fn push_requires_a_variable_first_arg() {
        assert!(run_str("push([1, 2], 3)").is_err());
    }

    #[test]
    fn push_on_non_array_errors() {
        assert!(run_str("let x = 5\npush(x, 1)").is_err());
    }

    #[test]
    fn overflow_is_an_error_not_a_crash() {
        assert!(run_str("9223372036854775807 + 1").is_err());
        assert!(run_str("-9223372036854775807 - 2").is_err());
        assert!(run_str("9223372036854775807 * 2").is_err());
    }

    #[test]
    fn smallest_integer_edge_cases_are_errors() {
        // The smallest i64 has no positive counterpart, so these overflow too.
        let min = "let m = -9223372036854775807 - 1\n";
        assert!(run_str(&format!("{}-m", min)).is_err());
        assert!(run_str(&format!("{}m / -1", min)).is_err());
        assert!(run_str(&format!("{}m % -1", min)).is_err());
    }

    #[test]
    fn largest_integer_still_works() {
        assert_eq!(eval_int("9223372036854775806 + 1").unwrap(), i64::MAX);
    }

    // Test threads have a small stack, so deep recursion needs its own thread.
    fn on_big_stack(test: fn()) {
        std::thread::Builder::new()
            .stack_size(STACK_SIZE)
            .spawn(test)
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn deep_recursion_works_up_to_the_limit() {
        on_big_stack(|| {
            let src = "fn f(n) { if n == 1 { return 1 }\nreturn 1 + f(n - 1) }\n";
            assert_eq!(eval_int(&format!("{}f(2000)", src)).unwrap(), 2000);
            assert!(run_str(&format!("{}f(2001)", src)).is_err());
        });
    }

    #[test]
    fn session_still_works_after_runaway_recursion() {
        on_big_stack(|| {
            let mut s = Session::new();
            s.run(&parse_program("fn f(n) { return f(n + 1) }")).unwrap();
            // Twice: the depth counter must go back to 0 after an error.
            assert!(s.run(&parse_program("f(0)")).is_err());
            assert!(s.run(&parse_program("f(0)")).is_err());
            s.run(&parse_program("fn g(n) { return n }")).unwrap();
            let out = s.run(&parse_program("g(7)")).unwrap();
            assert_eq!(out, Some(Value::Int(7)));
        });
    }

    // Run a program with these lines waiting to be read by input().
    fn run_typing(source: &str, typed: &[&str]) -> Result<String, Error> {
        let mut s = capturing_session();
        s.env.typed = typed.iter().map(|line| line.to_string()).collect();
        s.run(&parse_program(source))?;
        Ok(s.env.output.join("|"))
    }

    #[test]
    fn input_returns_the_line_as_a_string() {
        let out = run_typing("let n = input(\"Name? \")\nprint \"Hi \" + n", &["Sam"]);
        assert_eq!(out.unwrap(), "Name? |Hi Sam");
    }

    #[test]
    fn input_stays_a_string_even_for_digits() {
        assert!(run_typing("print input() + 1", &["42"]).is_err());
        assert_eq!(run_typing("print int(input()) + 1", &["42"]).unwrap(), "|43");
    }

    #[test]
    fn input_reads_one_line_per_call() {
        let out = run_typing("let a = input()\nlet b = input()\nprint b + a", &["x", "y"]);
        assert_eq!(out.unwrap(), "||yx");
    }

    #[test]
    fn input_without_any_input_left_errors() {
        assert!(run_typing("input()", &[]).is_err());
    }

    #[test]
    fn input_with_too_many_arguments_errors() {
        assert!(run_typing("input(1, 2)", &["x"]).is_err());
    }

    #[test]
    fn int_converts_text() {
        assert_eq!(eval_int("int(\"42\")").unwrap(), 42);
        assert_eq!(eval_int("int(\" -7 \")").unwrap(), -7);
        assert_eq!(eval_int("int(5)").unwrap(), 5);
    }

    #[test]
    fn int_rejects_what_is_not_a_whole_number() {
        for bad in ["\"abc\"", "\"\"", "\"3.5\"", "\"99999999999999999999\"", "true", "[1]"] {
            assert!(run_str(&format!("int({})", bad)).is_err(), "{}", bad);
        }
    }

    #[test]
    fn defining_a_function_named_like_a_builtin_errors() {
        for name in BUILTINS {
            assert!(run_str(&format!("fn {}(x) {{ return x }}", name)).is_err());
            // It must still work as a call, so every name is handled.
            assert!(run_str(&format!("{}(1, 2, 3)", name)).is_err());
        }
    }

    // Where the error in this source is reported.
    fn error_at(source: &str) -> (usize, usize) {
        let pos = match run_str(source) {
            Ok(_) => panic!("expected an error from: {}", source),
            Err(error) => error.pos,
        };
        (pos.line, pos.column)
    }

    #[test]
    fn runtime_errors_point_at_the_exact_place() {
        assert_eq!(error_at("let a = 6\nprint a / 0"), (2, 9)); // the operator
        assert_eq!(error_at("print 1 + \"x\" * 2"), (1, 15)); // the inner one
        assert_eq!(error_at("print 1 + missing"), (1, 11));
        assert_eq!(error_at("missing = 1"), (1, 1));
        assert_eq!(error_at("print -true"), (1, 7));
        assert_eq!(error_at("print 99999999999999999999"), (1, 7));
        assert_eq!(error_at("let x = 1\nif x + 1 { }"), (2, 4));
        assert_eq!(error_at("while 1 { }"), (1, 7));
    }

    #[test]
    fn index_errors_point_at_the_index() {
        assert_eq!(error_at("let a = [1]\nprint a[0] + a[3 + 4]"), (2, 16));
        assert_eq!(error_at("let a = [1]\na[5] = 2"), (2, 3));
        assert_eq!(error_at("let x = 1\nprint x[0]"), (2, 7));
        assert_eq!(error_at("let x = 1\nx[0] = 2"), (2, 1));
    }

    #[test]
    fn call_errors_point_at_the_call_or_the_argument() {
        assert_eq!(error_at("print 1 + nope(2)"), (1, 11));
        assert_eq!(error_at("fn f(a) { }\nprint f()"), (2, 7));
        assert_eq!(error_at("print len(5)"), (1, 11));
        assert_eq!(error_at("print len()"), (1, 7));
        assert_eq!(error_at("print int(\"abc\")"), (1, 11));
        assert_eq!(error_at("push([1], 2)"), (1, 6));
        assert_eq!(error_at("print 1\nfn len(x) { }"), (2, 4));
    }

    #[test]
    fn an_error_inside_a_function_points_into_its_body() {
        assert_eq!(error_at("fn half(n) {\n  return n / 0\n}\nprint half(4)"), (2, 12));
    }

    #[test]
    fn for_counts_through_a_range_without_the_end() {
        assert_eq!(output_of("for i in 0..4 { print i }"), "0\n1\n2\n3");
        assert_eq!(output_of("let n = 3\nfor i in n - 1..n + 1 { print i }"), "2\n3");
    }

    #[test]
    fn for_goes_through_an_array() {
        assert_eq!(output_of("for x in [5, \"a\", true] { print x }"), "5\na\ntrue");
    }

    #[test]
    fn empty_and_backwards_ranges_do_nothing() {
        assert_eq!(output_of("for i in 3..3 { print i }\nfor i in 5..0 { print i }"), "");
        assert_eq!(output_of("for x in [] { print x }"), "");
    }

    #[test]
    fn a_range_does_not_build_a_list() {
        // This would need far too much memory if every number were stored first.
        let source = "fn f() { for i in 0..9000000000000000000 { return i }\n return 1 }\nf()";
        assert_eq!(eval_int(source).unwrap(), 0);
    }

    #[test]
    fn for_uses_a_copy_of_the_array() {
        let source = "let a = [1, 2]\nfor x in a { push(a, x) }\nprint a";
        assert_eq!(output_of(source), "[1, 2, 1, 2]");
    }

    #[test]
    fn loop_variable_is_local_to_the_loop() {
        assert_eq!(output_of("let i = 9\nfor i in 0..2 { }\nprint i"), "9");
        assert_eq!(error_at("for i in 0..2 { }\nprint i"), (2, 7));
    }

    #[test]
    fn changing_the_loop_variable_does_not_change_the_count() {
        assert_eq!(output_of("for i in 0..3 { i = i + 10\nprint i }"), "10\n11\n12");
    }

    #[test]
    fn nested_for_loops() {
        let source = "for i in 0..3 { for j in 0..i { print str(i) + str(j) } }";
        assert_eq!(output_of(source), "10\n20\n21");
    }

    #[test]
    fn return_leaves_a_for_loop() {
        let source = "fn find(a, x) { for i in 0..len(a) { if a[i] == x { return i } }\nreturn -1 }\nfind([4, 7, 9], 7)";
        assert_eq!(eval_int(source).unwrap(), 1);
    }

    #[test]
    fn for_errors_point_at_what_is_wrong() {
        assert_eq!(error_at("for i in 5 { }"), (1, 10));
        assert_eq!(error_at("for i in 0..\"a\" { }"), (1, 13));
        assert_eq!(error_at("for i in 0..3 {\n  print 1 / 0\n}"), (2, 11));
    }

    #[test]
    fn a_failing_for_loop_leaves_no_scope_behind() {
        let mut session = capturing_session();
        assert!(session.run(&parse_program("for i in 0..2 { print 1 / 0 }")).is_err());
        assert!(session.run(&parse_program("print i")).is_err());
    }

    #[test]
    fn break_leaves_the_loop() {
        assert_eq!(output_of("for i in 0..9 { if i == 2 { break }\nprint i }\nprint 7"), "0\n1\n7");
        assert_eq!(output_of("let i = 0\nwhile true { i = i + 1\nif i > 4 { break } }\nprint i"), "5");
    }

    #[test]
    fn continue_skips_to_the_next_round() {
        assert_eq!(output_of("for i in 0..5 { if i % 2 == 0 { continue }\nprint i }"), "1\n3");
        let source = "let i = 0\nwhile i < 4 { i = i + 1\nif i == 2 { continue }\nprint i }";
        assert_eq!(output_of(source), "1\n3\n4");
    }

    #[test]
    fn break_only_leaves_the_inner_loop() {
        let source = "for i in 0..3 { for j in 0..3 { if j == 1 { break }\nprint str(i) + str(j) } }";
        assert_eq!(output_of(source), "00\n10\n20");
    }

    #[test]
    fn break_and_continue_clean_up_scopes() {
        assert_eq!(error_at("for i in 0..3 { if true { let x = 1\nbreak } }\nprint x"), (3, 7));
        assert_eq!(error_at("for i in 0..3 { let x = 1\ncontinue }\nprint i"), (3, 7));
    }

    #[test]
    fn break_works_inside_a_function() {
        let source = "fn f() { let n = 0\nwhile true { n = n + 1\nif n == 3 { break } }\nreturn n * 10 }\nf()";
        assert_eq!(eval_int(source).unwrap(), 30);
    }

    #[test]
    fn lambda_can_be_stored_and_called() {
        assert_eq!(eval_int("let double = fn(x) { return x * 2 }\ndouble(21)").unwrap(), 42);
        assert_eq!(output_of("print fn(x) { }"), "<function>");
    }

    #[test]
    fn lambda_passed_as_an_argument() {
        let source = "fn apply(f, x) { return f(x) }\napply(fn(n) { return n + 1 }, 4)";
        assert_eq!(eval_int(source).unwrap(), 5);
    }

    const COUNTER: &str = "fn make_counter() {
        let count = 0
        return fn() {
            count = count + 1
            return count
        }
    }\n";

    #[test]
    fn closure_keeps_its_variable_alive() {
        let source = format!("{}let next = make_counter()\nnext()\nnext()\nnext()", COUNTER);
        assert_eq!(eval_int(&source).unwrap(), 3);
    }

    #[test]
    fn each_call_makes_a_separate_closure() {
        let source = "let a = make_counter()\nlet b = make_counter()\na()\na()\nprint a()\nprint b()";
        assert_eq!(output_of(&format!("{}{}", COUNTER, source)), "3\n1");
    }

    #[test]
    fn closures_from_the_same_place_share_variables() {
        let source = "fn make() {
            let n = 0
            return [fn() { n = n + 1 }, fn() { return n }]
        }
        let pair = make()
        pair[0]()
        pair[0]()
        pair[1]()";
        assert_eq!(eval_int(source).unwrap(), 2);
    }

    #[test]
    fn lambda_can_call_itself() {
        let source = "fn test() {
            let fact = fn(n) {
                if n <= 1 { return 1 }
                return n * fact(n - 1)
            }
            return fact(5)
        }
        test()";
        assert_eq!(eval_int(source).unwrap(), 120);
    }

    #[test]
    fn inner_functions_with_the_same_name_stay_separate() {
        let source = "fn a() { fn h() { return 1 }\nreturn h }
        fn b() { fn h() { return 2 }\nreturn h }
        let x = a()
        let y = b()
        print x()
        print y()";
        assert_eq!(output_of(source), "1\n2");
    }

    #[test]
    fn inner_function_sees_outer_variables_but_is_not_seen_outside() {
        let source = "fn outer(n) { fn inner() { return n * 10 }\nreturn inner() }\n";
        assert_eq!(eval_int(&format!("{}outer(3)", source)).unwrap(), 30);
        assert!(run_str(&format!("{}outer(3)\ninner()", source)).is_err());
    }

    #[test]
    fn inner_functions_are_hoisted_too() {
        let source = "fn f(n) {
            return even(n)
            fn even(n) { if n == 0 { return true }\nreturn odd(n - 1) }
            fn odd(n) { if n == 0 { return false }\nreturn even(n - 1) }
        }
        f(10)";
        assert!(eval_bool(source));
    }

    #[test]
    fn each_loop_round_has_its_own_variable_to_capture() {
        let source = "let fs = []\nfor i in 0..3 { push(fs, fn() { return i }) }\nfor f in fs { print f() }";
        assert_eq!(output_of(source), "0\n1\n2");
    }

    #[test]
    fn closure_does_not_see_the_callers_variables() {
        let source = "let f = fn() { return secret }\nfn g() { let secret = 1\nreturn f() }\ng()";
        assert!(run_str(source).is_err());
    }

    #[test]
    fn closure_can_change_a_captured_array() {
        let source = "fn make() { let a = []\nreturn fn(x) { push(a, x)\na[0] = 9\nreturn a } }
        let add = make()
        add(1)
        print add(2)";
        assert_eq!(output_of(source), "[9, 2]");
    }

    #[test]
    fn results_can_be_called_directly() {
        assert_eq!(eval_int(&format!("{}make_counter()()", COUNTER)).unwrap(), 1);
        assert_eq!(eval_int("let fs = [fn(x) { return x + 1 }]\nfs[0](5)").unwrap(), 6);
        assert_eq!(eval_int("fn add(a) { return fn(b) { return a + b } }\nadd(2)(3)").unwrap(), 5);
    }

    #[test]
    fn calling_something_else_says_what_it_is() {
        assert_eq!(run_str("let a = [1]\na[0]()").err().unwrap().message, "cannot call a number");
        assert_eq!(
            run_str("fn(x) { }").err().unwrap().message,
            "expected a function name after 'fn', found '('"
        );
        assert_eq!(
            run_str("let a = [fn(x) { }]\na[0]()").err().unwrap().message,
            "this function expects 1 argument(s), got 0"
        );
    }

    #[test]
    fn a_function_held_by_a_variable_wins_over_a_builtin() {
        assert_eq!(eval_int("let f = fn(len) { return len(3) }\nf(fn(x) { return x })").unwrap(), 3);
        assert_eq!(eval_int("let len = 7\nlen([1, 2])").unwrap(), 2);
    }

    #[test]
    fn an_error_in_a_closure_restores_the_callers_scopes() {
        let mut session = capturing_session();
        session.run(&parse_program("let x = 1\nlet bad = fn() { let x = 2\nreturn 1 / 0 }")).unwrap();
        assert!(session.run(&parse_program("bad()")).is_err());
        assert_eq!(session.run(&parse_program("x")).unwrap(), Some(Value::Int(1)));
    }
}
