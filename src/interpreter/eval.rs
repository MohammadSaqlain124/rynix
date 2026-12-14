use crate::parser::ast::{BinaryOp, Expr, Program, Stmt, UnaryOp};
use std::collections::HashMap;
use std::fmt;

// A Rynix value is EITHER an integer or a boolean. This is the type
// `eval` produces.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Bool(bool),
}

// How a value prints to the user (e.g. the program's final result).
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(n) => write!(f, "{}", n),
            Value::Bool(b) => write!(f, "{}", b),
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
    }
}

// Pull a boolean out of a value, or report a type error. An `if` condition
// must be a boolean; `if 5 { }` is a type error.
fn as_bool(value: Value) -> Result<bool, String> {
    match value {
        Value::Bool(b) => Ok(b),
        Value::Int(_) => Err("expected a boolean, found a number".to_string()),
    }
}

// The environment: a STACK of scopes. Each block (an if/while body) pushes a
// new scope; `let` defines in the innermost one, so a variable declared in a
// block vanishes when the block ends. Lookup and assignment search from the
// innermost scope outward.
pub struct Env {
    scopes: Vec<HashMap<String, Value>>,
}

impl Env {
    pub fn new() -> Env {
        Env {
            scopes: vec![HashMap::new()], // one global scope to start
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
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
            .insert(name.to_string(), value);
    }

    // Look up a variable, innermost scope first.
    fn get(&self, name: &str) -> Option<Value> {
        for scope in self.scopes.iter().rev() {
            if let Some(v) = scope.get(name) {
                return Some(v.clone());
            }
        }
        None
    }

    // `=`: update an existing variable wherever it lives; error if nowhere.
    fn assign(&mut self, name: &str, value: Value) -> Result<(), String> {
        for scope in self.scopes.iter_mut().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_string(), value);
                return Ok(());
            }
        }
        Err(format!("cannot assign to undefined variable: {}", name))
    }
}

// Run a whole program, threading one environment through all statements.
// Returns the value of the last statement if it was an expression.
// What running a program produces: the lines it printed, plus the value of
// its last expression statement (if any). Collecting output rather than
// printing directly keeps evaluation testable and lets output be redirected.
#[derive(Debug, PartialEq)]
pub struct Output {
    pub printed: Vec<String>,
    pub value: Option<Value>,
}

pub fn run(program: &Program) -> Result<Output, String> {
    let mut env = Env::new();
    let mut printed = Vec::new();
    let value = exec_block(program, &mut env, &mut printed)?;
    Ok(Output { printed, value })
}

// Execute a list of statements in order, returning the value of the last
// one (if it was an expression). Used for the whole program and for the
// body of an `if` block. Flat scope for now: a block shares the caller's
// environment, so variables set inside it stay visible afterwards.
fn exec_block(
    statements: &[Stmt],
    env: &mut Env,
    printed: &mut Vec<String>,
) -> Result<Option<Value>, String> {
    let mut last_value = None;
    for stmt in statements {
        last_value = exec(stmt, env, printed)?;
    }
    Ok(last_value)
}

// Run a block in its OWN fresh scope: variables declared with `let` inside
// vanish when the block ends. We pop the scope whether or not a statement
// errored, so an error can't leave a dangling scope behind.
fn exec_scoped_block(
    statements: &[Stmt],
    env: &mut Env,
    printed: &mut Vec<String>,
) -> Result<Option<Value>, String> {
    env.push_scope();
    let result = exec_block(statements, env, printed);
    env.pop_scope();
    result
}

// Execute one statement.
fn exec(stmt: &Stmt, env: &mut Env, printed: &mut Vec<String>) -> Result<Option<Value>, String> {
    match stmt {
        // `let` DECLARES: always insert (create or overwrite).
        Stmt::Let { name, value } => {
            let v = eval(value, env)?;
            env.define(name, v);
            Ok(None)
        }

        // `=` REASSIGNS: only allowed if the variable already exists.
        Stmt::Assign { name, value } => {
            let v = eval(value, env)?;
            env.assign(name, v)?;
            Ok(None)
        }

        // if: run the chosen block. The condition must be a boolean.
        // An `if` is a statement, so it produces no value of its own.
        Stmt::If {
            condition,
            then_block,
            else_block,
        } => {
            if as_bool(eval(condition, env)?)? {
                exec_scoped_block(then_block, env, printed)?;
            } else if let Some(else_statements) = else_block {
                exec_scoped_block(else_statements, env, printed)?;
            }
            Ok(None)
        }

        // while: re-check the condition each pass; run the body while true.
        Stmt::While { condition, body } => {
            while as_bool(eval(condition, env)?)? {
                exec_scoped_block(body, env, printed)?;
            }
            Ok(None)
        }

        // print: evaluate the expression and record its text as output.
        Stmt::Print(expr) => {
            let v = eval(expr, env)?;
            printed.push(format!("{}", v));
            Ok(None)
        }

        Stmt::Expression(expr) => {
            let v = eval(expr, env)?;
            Ok(Some(v))
        }
    }
}

// Evaluate an expression to a value, using the environment for lookups.
pub fn eval(expr: &Expr, env: &Env) -> Result<Value, String> {
    match expr {
        Expr::Number(text) => text
            .parse::<i64>()
            .map(Value::Int)
            .map_err(|_| format!("invalid integer literal: {}", text)),

        Expr::Bool(b) => Ok(Value::Bool(*b)),

        Expr::Identifier(name) => env
            .get(name)
            .ok_or_else(|| format!("undefined variable: {}", name)),

        Expr::Unary { op, operand } => {
            let value = eval(operand, env)?;
            match op {
                // Negation needs a number; -true is a type error.
                UnaryOp::Negate => Ok(Value::Int(-as_int(value)?)),
            }
        }

        Expr::Binary { left, op, right } => {
            // Both sides must be numbers (strict: no boolean arithmetic or
            // comparison). Arithmetic produces an Int; comparison a Bool.
            let l = as_int(eval(left, env)?)?;
            let r = as_int(eval(right, env)?)?;
            match op {
                BinaryOp::Add => Ok(Value::Int(l + r)),
                BinaryOp::Subtract => Ok(Value::Int(l - r)),
                BinaryOp::Multiply => Ok(Value::Int(l * r)),
                BinaryOp::Divide => {
                    if r == 0 {
                        Err("division by zero".to_string())
                    } else {
                        Ok(Value::Int(l / r))
                    }
                }
                BinaryOp::Less => Ok(Value::Bool(l < r)),
                BinaryOp::LessEqual => Ok(Value::Bool(l <= r)),
                BinaryOp::Greater => Ok(Value::Bool(l > r)),
                BinaryOp::GreaterEqual => Ok(Value::Bool(l >= r)),
                BinaryOp::Equal => Ok(Value::Bool(l == r)),
                BinaryOp::NotEqual => Ok(Value::Bool(l != r)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lexer::Lexer;
    use crate::parser::parser::Parser;

    fn run_str(source: &str) -> Result<Output, String> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        let program = parser.parse()?;
        run(&program)
    }

    // Run a program expected to yield an integer value.
    fn eval_int(source: &str) -> Result<i64, String> {
        match run_str(source)?.value.expect("expected a value") {
            Value::Int(n) => Ok(n),
            Value::Bool(b) => panic!("expected an integer, got boolean {}", b),
        }
    }

    // Run a program expected to yield a boolean value.
    fn eval_bool(source: &str) -> bool {
        match run_str(source).unwrap().value.expect("expected a value") {
            Value::Bool(b) => b,
            Value::Int(n) => panic!("expected a boolean, got integer {}", n),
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
}

