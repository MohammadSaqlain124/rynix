// The Abstract Syntax Tree (AST) for Rynix.
//
// Expressions PRODUCE a value. Statements DO something (an action).
// They are separate types so the type system keeps them distinct.

use crate::error::Pos;
use std::rc::Rc;

// An expression, plus where it is in the source so errors can point at it.
#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub pos: Pos,
}

impl Expr {
    // Where the expression begins. A binary operation's own position is its
    // operator, which is not the start: in `i + 1` it is the +.
    pub fn start(&self) -> Pos {
        match &self.kind {
            ExprKind::Binary { left, .. } => left.start(),
            _ => self.pos,
        }
    }
}

// Two expressions are equal if they mean the same thing, wherever they were
// written. Tests rely on this to compare trees.
impl PartialEq for Expr {
    fn eq(&self, other: &Expr) -> bool {
        self.kind == other.kind
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    // A number literal, e.g. 42. Stored as text so the AST stays
    // independent of how integers are represented (i64 vs bignum).
    Number(String),

    // A boolean literal: true or false.
    Bool(bool),

    // A string literal's value (already decoded by the lexer).
    Str(String),

    // An array literal: [e1, e2, ...]. Each element is an expression,
    // evaluated when the literal runs.
    Array(Vec<Expr>),

    // Using a variable's value, e.g. the `x` in `x + 2`.
    Identifier(String),

    // A unary operation: OP operand, e.g. -5.
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },

    // A binary operation: left OP right, e.g. 2 * 3. Box because the type
    // is recursive (a type cannot directly contain itself — that would be
    // infinite size; Box is a fixed-size pointer to the heap).
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },

    // A function call: callee(args). The callee is usually a name, but any
    // expression can be called, as in handlers[0](5) or make_counter()().
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },

    // A function without a name, used as a value: fn(x) { return x * 2 }
    Lambda(Rc<FnDef>),

    // Indexing: target[index], e.g. a[0]. Both are expressions.
    Index {
        target: Box<Expr>,
        index: Box<Expr>,
    },
}

// A statement performs an action. A program is a sequence of these.
// The written part of a function. It never changes while the program runs, so
// every function value made from it shares this one copy through Rc.
#[derive(Debug, Clone, PartialEq)]
pub struct FnDef {
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
}

// What a `for` loop goes through.
#[derive(Debug, Clone, PartialEq)]
pub enum Items {
    // start..end — the numbers from start up to, but not including, end.
    Range(Expr, Expr),

    // Any other expression. It has to be an array when the program runs.
    Each(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    // `let name = value` — DECLARE a new variable (create it).
    Let { name: String, value: Expr },

    // `name = value` — REASSIGN an existing variable. Assigning to a
    // variable that was never declared is an error (checked at runtime).
    Assign { name: String, value: Expr, pos: Pos },

    // `name[index] = value` — assign into an array element in place.
    IndexAssign {
        name: String,
        index: Expr,
        value: Expr,
        pos: Pos, // of the name
    },

    // if condition { then_block } else { else_block }  (else optional).
    // A block is a list of statements. For `else if`, else_block holds a
    // single nested If statement.
    If {
        condition: Expr,
        then_block: Vec<Stmt>,
        else_block: Option<Vec<Stmt>>,
    },

    // while condition { body } — run the body repeatedly while the
    // condition (a boolean) stays true.
    While {
        condition: Expr,
        body: Vec<Stmt>,
    },

    // for name in items { body } — run the body once per item.
    For {
        name: String,
        items: Items,
        body: Vec<Stmt>,
    },

    // Leave the innermost loop, or go on to its next round. The parser only
    // accepts these inside a loop.
    Break,
    Continue,

    // print expression — evaluate it and send its text to output.
    Print(Expr),

    // fn name(params) { body } — define a named function.
    Function {
        name: String,
        def: Rc<FnDef>,
        pos: Pos, // of the name
    },

    // return expression — exit the current function with a value.
    Return(Expr),

    // A bare expression on its own, e.g. `y * 10`.
    Expression(Expr),
}

// A whole program is just a list of statements, run in order.
pub type Program = Vec<Stmt>;

// The unary (prefix) operators. Just negation for now.
#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Negate, // -
}

// Binary operators. The arithmetic ones produce a number; the comparison
// ones produce a boolean. A separate enum (rather than reusing TokenKind)
// so an operator is always one of these valid choices.
#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    // Arithmetic -> number
    Add,      // +
    Subtract, // -
    Multiply, // *
    Divide,   // /
    Modulo,   // %

    // Comparison -> boolean
    Less,         // <
    LessEqual,    // <=
    Greater,      // >
    GreaterEqual, // >=
    Equal,        // ==
    NotEqual,     // !=
}

// Build a node by hand, for tests that do not care about positions.
#[cfg(test)]
pub fn node(kind: ExprKind) -> Expr {
    Expr { kind, pos: Pos { line: 1, column: 1 } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_expression() {
        let expr = node(ExprKind::Number("42".to_string()));
        assert_eq!(expr, node(ExprKind::Number("42".to_string())));
    }

    #[test]
    fn bool_expression() {
        let expr = node(ExprKind::Bool(true));
        assert_eq!(expr, node(ExprKind::Bool(true)));
    }

    #[test]
    fn build_one_plus_two_by_hand() {
        let expr = node(ExprKind::Binary {
            left: Box::new(node(ExprKind::Number("1".to_string()))),
            op: BinaryOp::Add,
            right: Box::new(node(ExprKind::Number("2".to_string()))),
        });

        if let Expr { kind: ExprKind::Binary { left, op, right }, .. } = expr {
            assert_eq!(*left, node(ExprKind::Number("1".to_string())));
            assert_eq!(op, BinaryOp::Add);
            assert_eq!(*right, node(ExprKind::Number("2".to_string())));
        } else {
            panic!("expected a Binary expression");
        }
    }

    #[test]
    fn build_one_plus_two_times_three_by_hand() {
        let expr = node(ExprKind::Binary {
            left: Box::new(node(ExprKind::Number("1".to_string()))),
            op: BinaryOp::Add,
            right: Box::new(node(ExprKind::Binary {
                left: Box::new(node(ExprKind::Number("2".to_string()))),
                op: BinaryOp::Multiply,
                right: Box::new(node(ExprKind::Number("3".to_string()))),
            })),
        });

        if let Expr { kind: ExprKind::Binary { op, right, .. }, .. } = expr {
            assert_eq!(op, BinaryOp::Add);
            assert!(matches!(*right, Expr { kind: ExprKind::Binary { op: BinaryOp::Multiply, .. }, .. }));
        } else {
            panic!("expected a Binary expression at the top");
        }
    }

    #[test]
    fn build_negation_by_hand() {
        let expr = node(ExprKind::Unary {
            op: UnaryOp::Negate,
            operand: Box::new(node(ExprKind::Number("5".to_string()))),
        });

        if let Expr { kind: ExprKind::Unary { op, operand }, .. } = expr {
            assert_eq!(op, UnaryOp::Negate);
            assert_eq!(*operand, node(ExprKind::Number("5".to_string())));
        } else {
            panic!("expected a Unary expression");
        }
    }

    #[test]
    fn build_comparison_by_hand() {
        let expr = node(ExprKind::Binary {
            left: Box::new(node(ExprKind::Number("3".to_string()))),
            op: BinaryOp::Less,
            right: Box::new(node(ExprKind::Number("5".to_string()))),
        });
        assert!(matches!(expr, Expr { kind: ExprKind::Binary { op: BinaryOp::Less, .. }, .. }));
    }

    #[test]
    fn build_let_statement_by_hand() {
        let stmt = Stmt::Let {
            name: "x".to_string(),
            value: node(ExprKind::Number("5".to_string())),
        };

        if let Stmt::Let { name, value } = stmt {
            assert_eq!(name, "x");
            assert_eq!(value, node(ExprKind::Number("5".to_string())));
        } else {
            panic!("expected a Let statement");
        }
    }

    #[test]
    fn build_assign_statement_by_hand() {
        let stmt = Stmt::Assign {
            name: "x".to_string(),
            value: node(ExprKind::Number("10".to_string())),
            pos: Pos { line: 1, column: 1 },
        };

        if let Stmt::Assign { name, value, .. } = stmt {
            assert_eq!(name, "x");
            assert_eq!(value, node(ExprKind::Number("10".to_string())));
        } else {
            panic!("expected an Assign statement");
        }
    }
}
