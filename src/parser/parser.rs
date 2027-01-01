use super::ast::{BinaryOp, Expr, ExprKind, FnDef, Items, Program, Stmt, UnaryOp};
use crate::error::{fail, Error, Pos};
use crate::lexer::token::{Token, TokenKind};
use std::rc::Rc;

// Grammar we are implementing:
//
//   program              -> statement*
//   statement            -> let_statement | assignment | expression_statement
//   let_statement        -> "let" IDENTIFIER "=" expression
//   assignment           -> IDENTIFIER "=" expression
//   expression_statement -> expression
//
//   expression -> comparison
//   comparison -> additive (("<" | "<=" | ">" | ">=" | "==" | "!=") additive)*
//   additive   -> term (("+" | "-") term)*
//   term       -> unary (("*" | "/") unary)*
//   unary      -> "-" unary | factor
//   factor     -> NUMBER | IDENTIFIER | "true" | "false" | "(" expression ")"
//
// Newlines: a statement ends at the end of its line. An operator, "[" or "("
// at the START of a line never continues the line above. Inside ( ) or [ ],
// or after a line that ends with an operator, the expression carries on.
//
// Each rule is one function. A looser-binding operator lives in a HIGHER
// rule and is built LAST, so comparison (loosest) sits above additive.

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    // How many ( and [ are currently open. Newlines only matter at 0.
    nesting: usize,
    // How many loops we are inside, within the current function. `break` and
    // `continue` are only allowed when this is above 0.
    loops: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Parser {
        Parser { tokens, pos: 0, nesting: 0, loops: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    // Look one token past the current one, for disambiguation.
    fn peek_next(&self) -> &Token {
        let next = self.pos + 1;
        if next < self.tokens.len() {
            &self.tokens[next]
        } else {
            // The list always ends with Eof, so this is a safe fallback.
            &self.tokens[self.tokens.len() - 1]
        }
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        match token.kind {
            TokenKind::LeftParen | TokenKind::LeftBracket => self.nesting += 1,
            TokenKind::RightParen | TokenKind::RightBracket => {
                // saturating: a stray ) must be a parse error, not a crash
                self.nesting = self.nesting.saturating_sub(1);
            }
            _ => {}
        }
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        token
    }

    // True if the current token begins a new line and we are not inside
    // brackets, so it cannot continue the expression on the line above.
    fn at_line_start(&self) -> bool {
        self.nesting == 0
            && self.pos > 0
            && self.peek().line > self.tokens[self.pos - 1].line
    }

    // program -> statement*
    pub fn parse(&mut self) -> Result<Program, Error> {
        let mut statements = Vec::new();
        while self.peek().kind != TokenKind::Eof {
            statements.push(self.parse_statement()?);
        }
        Ok(statements)
    }

    // statement -> let_statement | assignment | expression_statement
    fn parse_statement(&mut self) -> Result<Stmt, Error> {
        if self.peek().kind == TokenKind::Let {
            return self.parse_let_statement();
        }

        if self.peek().kind == TokenKind::If {
            return self.parse_if_statement();
        }

        if self.peek().kind == TokenKind::While {
            return self.parse_while_statement();
        }

        if self.peek().kind == TokenKind::For {
            return self.parse_for_statement();
        }

        if matches!(self.peek().kind, TokenKind::Break | TokenKind::Continue) {
            return self.parse_break_or_continue();
        }

        if self.peek().kind == TokenKind::Print {
            return self.parse_print_statement();
        }

        if self.peek().kind == TokenKind::Fn {
            return self.parse_function();
        }

        if self.peek().kind == TokenKind::Return {
            return self.parse_return();
        }

        // Lookahead: an identifier followed by "=" is a simple assignment.
        if let TokenKind::Identifier(_) = self.peek().kind {
            if self.peek_next().kind == TokenKind::Equals {
                return self.parse_assignment();
            }
        }

        // Otherwise parse an expression. If it is an array element followed by
        // "=", it is an element assignment; otherwise a bare expression.
        let expr = self.parse_expression()?;
        if self.peek().kind == TokenKind::Equals {
            self.advance(); // consume =
            let value = self.parse_expression()?;
            return match expr.kind {
                ExprKind::Index { target, index } => match target.kind {
                    ExprKind::Identifier(name) => Ok(Stmt::IndexAssign {
                        name,
                        index: *index,
                        value,
                        pos: target.pos,
                    }),
                    _ => fail(
                        target.pos,
                        "can only assign to a[i] where a is a variable (nested index assignment isn't supported yet)".to_string(),
                    ),
                },
                _ => fail(
                    expr.pos,
                    "the left side of '=' must be a variable or an array element".to_string(),
                ),
            };
        }
        Ok(Stmt::Expression(expr))
    }

    // let_statement -> "let" IDENTIFIER "=" expression
    fn parse_let_statement(&mut self) -> Result<Stmt, Error> {
        self.advance(); // consume "let"

        let (name, _) = self.expect_name("a variable name after 'let'")?;
        self.expect(TokenKind::Equals)?;
        let value = self.parse_expression()?;
        Ok(Stmt::Let { name, value })
    }

    // assignment -> IDENTIFIER "=" expression
    // We already know (from lookahead) that this is an identifier then "=".
    fn parse_assignment(&mut self) -> Result<Stmt, Error> {
        let (name, pos) = self.expect_name("a variable name")?;
        self.expect(TokenKind::Equals)?;
        let value = self.parse_expression()?;
        Ok(Stmt::Assign { name, value, pos })
    }

    // if_statement -> "if" expression block ("else" (if_statement | block))?
    fn parse_if_statement(&mut self) -> Result<Stmt, Error> {
        self.advance(); // consume "if"
        let condition = self.parse_expression()?;
        let then_block = self.parse_block()?;

        let else_block = if self.peek().kind == TokenKind::Else {
            self.advance(); // consume "else"
            if self.peek().kind == TokenKind::If {
                // `else if ...` — the else branch is a single nested if.
                Some(vec![self.parse_if_statement()?])
            } else {
                Some(self.parse_block()?)
            }
        } else {
            None
        };

        Ok(Stmt::If {
            condition,
            then_block,
            else_block,
        })
    }

    // block -> "{" statement* "}"
    fn parse_block(&mut self) -> Result<Vec<Stmt>, Error> {
        self.expect(TokenKind::LeftBrace)?;
        let mut statements = Vec::new();
        while self.peek().kind != TokenKind::RightBrace
            && self.peek().kind != TokenKind::Eof
        {
            statements.push(self.parse_statement()?);
        }
        self.expect(TokenKind::RightBrace)?;
        Ok(statements)
    }

    // while_statement -> "while" expression block
    fn parse_while_statement(&mut self) -> Result<Stmt, Error> {
        self.advance(); // consume "while"
        let condition = self.parse_expression()?;
        let body = self.parse_loop_body()?;
        Ok(Stmt::While { condition, body })
    }

    fn parse_loop_body(&mut self) -> Result<Vec<Stmt>, Error> {
        self.loops += 1;
        let body = self.parse_block()?;
        self.loops -= 1;
        Ok(body)
    }

    fn parse_break_or_continue(&mut self) -> Result<Stmt, Error> {
        let token = self.advance();
        if self.loops == 0 {
            return fail(token.pos(), format!("{} can only be used inside a loop", token.kind));
        }
        if token.kind == TokenKind::Break {
            Ok(Stmt::Break)
        } else {
            Ok(Stmt::Continue)
        }
    }

    // for name in start..end { body }   or   for name in array { body }
    //
    // `..` is read only here, not as a general operator. The two ends are whole
    // expressions, so 0..n - 1 means 0..(n - 1).
    fn parse_for_statement(&mut self) -> Result<Stmt, Error> {
        self.advance(); // consume "for"
        let (name, _) = self.expect_name("a variable name after 'for'")?;
        self.expect(TokenKind::In)?;

        let first = self.parse_expression()?;
        let items = if self.peek().kind == TokenKind::DotDot && !self.at_line_start() {
            self.advance(); // consume ..
            Items::Range(first, self.parse_expression()?)
        } else {
            Items::Each(first)
        };

        let body = self.parse_loop_body()?;
        Ok(Stmt::For { name, items, body })
    }

    // print_statement -> "print" expression
    fn parse_print_statement(&mut self) -> Result<Stmt, Error> {
        self.advance(); // consume "print"
        let value = self.parse_expression()?;
        Ok(Stmt::Print(value))
    }

    // function -> "fn" IDENTIFIER "(" (IDENT ("," IDENT)*)? ")" block
    fn parse_function(&mut self) -> Result<Stmt, Error> {
        self.advance(); // consume "fn"
        let (name, pos) = self.expect_name("a function name after 'fn'")?;
        let def = self.parse_params_and_body()?;
        Ok(Stmt::Function { name, def, pos })
    }

    // (a, b) { body } — the same for named functions and lambdas.
    fn parse_params_and_body(&mut self) -> Result<Rc<FnDef>, Error> {
        self.expect(TokenKind::LeftParen)?;
        let mut params = Vec::new();
        if self.peek().kind != TokenKind::RightParen {
            loop {
                let (param, param_pos) = self.expect_name("a parameter name")?;
                if params.contains(&param) {
                    return fail(param_pos, format!("parameter '{}' is used twice", param));
                }
                params.push(param);
                if self.peek().kind == TokenKind::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(TokenKind::RightParen)?;

        // The body is a fresh start. A loop around the function is not its loop,
        // and brackets around it, as in map(a, fn(x) { ... }), must not switch
        // off the newline rule inside.
        let outer_loops = std::mem::replace(&mut self.loops, 0);
        let outer_nesting = std::mem::replace(&mut self.nesting, 0);
        let body = self.parse_block()?;
        self.loops = outer_loops;
        self.nesting = outer_nesting;
        Ok(Rc::new(FnDef { params, body }))
    }

    // return -> "return" expression
    fn parse_return(&mut self) -> Result<Stmt, Error> {
        self.advance(); // consume "return"
        let value = self.parse_expression()?;
        Ok(Stmt::Return(value))
    }

    // call -> IDENTIFIER "(" (expression ("," expression)*)? ")"
    // The identifier has already been consumed by the caller.
    fn parse_call(&mut self, callee: Expr) -> Result<Expr, Error> {
        self.advance(); // consume "("
        let mut args = Vec::new();
        if self.peek().kind != TokenKind::RightParen {
            loop {
                args.push(self.parse_expression()?);
                if self.peek().kind == TokenKind::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(TokenKind::RightParen)?;
        let pos = callee.start();
        let kind = ExprKind::Call { callee: Box::new(callee), args };
        Ok(Expr { kind, pos })
    }

    // expression -> comparison  (the entry point is the loosest level)
    fn parse_expression(&mut self) -> Result<Expr, Error> {
        self.parse_comparison()
    }

    // comparison -> additive (COMPARE_OP additive)*
    // Comparisons bind looser than + and -, so they sit above `additive`:
    // the arithmetic on each side is built first, then compared.
    fn parse_comparison(&mut self) -> Result<Expr, Error> {
        let mut left = self.parse_additive()?;

        while !self.at_line_start() {
            let op = match self.peek().kind {
                TokenKind::Less => BinaryOp::Less,
                TokenKind::LessEqual => BinaryOp::LessEqual,
                TokenKind::Greater => BinaryOp::Greater,
                TokenKind::GreaterEqual => BinaryOp::GreaterEqual,
                TokenKind::EqualEqual => BinaryOp::Equal,
                TokenKind::BangEqual => BinaryOp::NotEqual,
                _ => break,
            };
            let pos = self.advance().pos(); // point at the operator
            let right = self.parse_additive()?;
            let kind = ExprKind::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
            left = Expr { kind, pos };
        }

        Ok(left)
    }

    // additive -> term (("+" | "-") term)*
    fn parse_additive(&mut self) -> Result<Expr, Error> {
        let mut left = self.parse_term()?;

        while !self.at_line_start() {
            let op = match self.peek().kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Subtract,
                _ => break,
            };
            let pos = self.advance().pos(); // point at the operator
            let right = self.parse_term()?;
            let kind = ExprKind::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
            left = Expr { kind, pos };
        }

        Ok(left)
    }

    // term -> unary (("*" | "/") unary)*
    fn parse_term(&mut self) -> Result<Expr, Error> {
        let mut left = self.parse_unary()?;

        while !self.at_line_start() {
            let op = match self.peek().kind {
                TokenKind::Star => BinaryOp::Multiply,
                TokenKind::Slash => BinaryOp::Divide,
                TokenKind::Percent => BinaryOp::Modulo,
                _ => break,
            };
            let pos = self.advance().pos(); // point at the operator
            let right = self.parse_unary()?;
            let kind = ExprKind::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
            left = Expr { kind, pos };
        }

        Ok(left)
    }

    // unary -> "-" unary | factor
    fn parse_unary(&mut self) -> Result<Expr, Error> {
        if self.peek().kind == TokenKind::Minus {
            let pos = self.advance().pos();
            let operand = self.parse_unary()?;
            let kind = ExprKind::Unary {
                op: UnaryOp::Negate,
                operand: Box::new(operand),
            };
            Ok(Expr { kind, pos })
        } else {
            self.parse_postfix()
        }
    }

    // postfix -> factor ("[" expression "]")*   (array indexing, chains left to right)
    fn parse_index(&mut self, target: Expr) -> Result<Expr, Error> {
        self.advance(); // consume [
        let index = self.parse_expression()?;
        self.expect(TokenKind::RightBracket)?;
        let pos = target.start();
        let kind = ExprKind::Index {
            target: Box::new(target),
            index: Box::new(index),
        };
        Ok(Expr { kind, pos })
    }

    fn parse_postfix(&mut self) -> Result<Expr, Error> {
        let mut expr = self.parse_factor()?;
        // A ( or [ on a new line starts a new statement instead.
        while !self.at_line_start() {
            match self.peek().kind {
                TokenKind::LeftParen => expr = self.parse_call(expr)?,
                TokenKind::LeftBracket => expr = self.parse_index(expr)?,
                _ => break,
            }
        }
        Ok(expr)
    }

    // factor -> NUMBER | STRING | array | IDENTIFIER | call | "true" | "false" | "(" expression ")"
    fn parse_factor(&mut self) -> Result<Expr, Error> {
        let token = self.peek().clone();
        let pos = token.pos();

        let kind = match token.kind {
            TokenKind::Integer(text) => {
                self.advance();
                ExprKind::Number(text)
            }
            TokenKind::True => {
                self.advance();
                ExprKind::Bool(true)
            }
            TokenKind::False => {
                self.advance();
                ExprKind::Bool(false)
            }
            TokenKind::Str(text) => {
                self.advance();
                ExprKind::Str(text)
            }
            TokenKind::LeftBracket => {
                self.advance(); // consume [
                let mut elements = Vec::new();
                // Empty array [] skips the loop; otherwise parse
                // comma-separated expressions until the closing ].
                if self.peek().kind != TokenKind::RightBracket {
                    loop {
                        elements.push(self.parse_expression()?);
                        if self.peek().kind == TokenKind::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(TokenKind::RightBracket)?;
                ExprKind::Array(elements)
            }
            TokenKind::Identifier(name) => {
                self.advance();
                ExprKind::Identifier(name)
            }
            TokenKind::Fn => {
                self.advance();
                ExprKind::Lambda(self.parse_params_and_body()?)
            }
            TokenKind::LeftParen => {
                self.advance();
                let expr = self.parse_expression()?;
                self.expect(TokenKind::RightParen)?;
                return Ok(expr);
            }
            TokenKind::Const => {
                return fail(pos, format!("{} is reserved but not supported yet", token.kind));
            }
            other => return fail(pos, format!("expected a value, found {}", other)),
        };
        Ok(Expr { kind, pos })
    }

    // Read a name and where it was, or fail saying what was `wanted` there.
    fn expect_name(&mut self, wanted: &str) -> Result<(String, Pos), Error> {
        let token = self.peek().clone();
        let pos = token.pos();
        match token.kind {
            TokenKind::Identifier(name) => {
                self.advance();
                Ok((name, pos))
            }
            other => fail(pos, format!("expected {}, found {}", wanted, other)),
        }
    }

    fn expect(&mut self, kind: TokenKind) -> Result<(), Error> {
        if self.peek().kind == kind {
            self.advance();
            Ok(())
        } else {
            let found = self.peek();
            fail(found.pos(), format!("expected {}, found {}", kind, found.kind))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::ast::node;
    use crate::lexer::lexer::Lexer;

    fn parse_str(source: &str) -> Result<Program, Error> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    fn parse_one(source: &str) -> Stmt {
        let program = parse_str(source).unwrap();
        assert_eq!(program.len(), 1, "expected exactly one statement");
        program.into_iter().next().unwrap()
    }

    #[test]
    fn single_number_is_expression_statement() {
        let stmt = parse_one("42");
        assert_eq!(stmt, Stmt::Expression(node(ExprKind::Number("42".to_string()))));
    }

    #[test]
    fn true_literal() {
        let stmt = parse_one("true");
        assert_eq!(stmt, Stmt::Expression(node(ExprKind::Bool(true))));
    }

    #[test]
    fn false_literal() {
        let stmt = parse_one("false");
        assert_eq!(stmt, Stmt::Expression(node(ExprKind::Bool(false))));
    }

    #[test]
    fn simple_addition() {
        let stmt = parse_one("1 + 2");
        assert_eq!(
            stmt,
            Stmt::Expression(node(ExprKind::Binary {
                left: Box::new(node(ExprKind::Number("1".to_string()))),
                op: BinaryOp::Add,
                right: Box::new(node(ExprKind::Number("2".to_string()))),
            }))
        );
    }

    #[test]
    fn precedence_multiply_binds_tighter() {
        let stmt = parse_one("1 + 2 * 3");
        match stmt {
            Stmt::Expression(Expr { kind: ExprKind::Binary { op: BinaryOp::Add, right, .. }, .. }) => {
                assert!(matches!(*right, Expr { kind: ExprKind::Binary { op: BinaryOp::Multiply, .. }, .. }));
            }
            _ => panic!("expected + at the top with a * on the right"),
        }
    }

    #[test]
    fn parentheses_override_precedence() {
        let stmt = parse_one("(1 + 2) * 3");
        match stmt {
            Stmt::Expression(Expr { kind: ExprKind::Binary { op: BinaryOp::Multiply, left, .. }, .. }) => {
                assert!(matches!(*left, Expr { kind: ExprKind::Binary { op: BinaryOp::Add, .. }, .. }));
            }
            _ => panic!("expected * at the top with a + on the left"),
        }
    }

    #[test]
    fn left_associativity() {
        let stmt = parse_one("1 - 2 - 3");
        match stmt {
            Stmt::Expression(Expr { kind: ExprKind::Binary { op: BinaryOp::Subtract, left, .. }, .. }) => {
                assert!(matches!(*left, Expr { kind: ExprKind::Binary { op: BinaryOp::Subtract, .. }, .. }));
            }
            _ => panic!("expected left-associative subtraction"),
        }
    }

    #[test]
    fn simple_negation() {
        let stmt = parse_one("-5");
        assert_eq!(
            stmt,
            Stmt::Expression(node(ExprKind::Unary {
                op: UnaryOp::Negate,
                operand: Box::new(node(ExprKind::Number("5".to_string()))),
            }))
        );
    }

    #[test]
    fn identifier_is_an_expression() {
        let stmt = parse_one("x");
        assert_eq!(stmt, Stmt::Expression(node(ExprKind::Identifier("x".to_string()))));
    }

    #[test]
    fn comparison_parses() {
        let stmt = parse_one("1 < 2");
        assert_eq!(
            stmt,
            Stmt::Expression(node(ExprKind::Binary {
                left: Box::new(node(ExprKind::Number("1".to_string()))),
                op: BinaryOp::Less,
                right: Box::new(node(ExprKind::Number("2".to_string()))),
            }))
        );
    }

    #[test]
    fn comparison_binds_looser_than_arithmetic() {
        // 1 + 2 < 3  must parse as  (1 + 2) < 3
        let stmt = parse_one("1 + 2 < 3");
        match stmt {
            Stmt::Expression(Expr { kind: ExprKind::Binary { op: BinaryOp::Less, left, .. }, .. }) => {
                assert!(matches!(*left, Expr { kind: ExprKind::Binary { op: BinaryOp::Add, .. }, .. }));
            }
            _ => panic!("expected < at the top with a + on the left"),
        }
    }

    #[test]
    fn equality_operator_parses() {
        let stmt = parse_one("x == 5");
        assert!(matches!(
            stmt,
            Stmt::Expression(Expr { kind: ExprKind::Binary { op: BinaryOp::Equal, .. }, .. })
        ));
    }

    #[test]
    fn not_equal_operator_parses() {
        let stmt = parse_one("3 != 4");
        assert!(matches!(
            stmt,
            Stmt::Expression(Expr { kind: ExprKind::Binary { op: BinaryOp::NotEqual, .. }, .. })
        ));
    }

    #[test]
    fn let_statement() {
        let stmt = parse_one("let x = 5");
        assert_eq!(
            stmt,
            Stmt::Let {
                name: "x".to_string(),
                value: node(ExprKind::Number("5".to_string())),
            }
        );
    }

    #[test]
    fn let_with_boolean_value() {
        let stmt = parse_one("let b = true");
        assert_eq!(
            stmt,
            Stmt::Let {
                name: "b".to_string(),
                value: node(ExprKind::Bool(true)),
            }
        );
    }

    #[test]
    fn let_with_comparison_value() {
        let stmt = parse_one("let big = 10 > 3");
        match stmt {
            Stmt::Let { name, value } => {
                assert_eq!(name, "big");
                assert!(matches!(value, Expr { kind: ExprKind::Binary { op: BinaryOp::Greater, .. }, .. }));
            }
            _ => panic!("expected a let statement"),
        }
    }

    #[test]
    fn assignment_statement() {
        let stmt = parse_one("x = 10");
        assert_eq!(
            stmt,
            Stmt::Assign {
                name: "x".to_string(),
                value: node(ExprKind::Number("10".to_string())),
                pos: Pos { line: 1, column: 1 },
            }
        );
    }

    #[test]
    fn assignment_with_expression_value() {
        let stmt = parse_one("x = y + 1");
        match stmt {
            Stmt::Assign { name, value, .. } => {
                assert_eq!(name, "x");
                assert!(matches!(value, Expr { kind: ExprKind::Binary { op: BinaryOp::Add, .. }, .. }));
            }
            _ => panic!("expected an assignment"),
        }
    }

    #[test]
    fn identifier_used_in_expression_is_not_assignment() {
        let stmt = parse_one("x + 2");
        assert!(matches!(stmt, Stmt::Expression(Expr { kind: ExprKind::Binary { .. }, .. })));
    }

    #[test]
    fn bare_identifier_is_expression_not_assignment() {
        let stmt = parse_one("x");
        assert!(matches!(stmt, Stmt::Expression(Expr { kind: ExprKind::Identifier(_), .. })));
    }

    #[test]
    fn multiple_statements_with_assignment() {
        let program = parse_str("let x = 5\nx = 10\nx").unwrap();
        assert_eq!(program.len(), 3);
        assert!(matches!(program[0], Stmt::Let { .. }));
        assert!(matches!(program[1], Stmt::Assign { .. }));
        assert!(matches!(program[2], Stmt::Expression(_)));
    }

    #[test]
    fn let_without_name_errors() {
        assert!(parse_str("let = 5").is_err());
    }

    #[test]
    fn missing_closing_paren_errors() {
        assert!(parse_str("(1 + 2").is_err());
    }
    #[test]
    fn if_statement_parses() {
        let stmt = parse_one("if x < 10 { x = 1 }");
        assert!(matches!(stmt, Stmt::If { .. }));
    }

    #[test]
    fn if_without_else_has_no_else_block() {
        let stmt = parse_one("if x { x = 1 }");
        match stmt {
            Stmt::If { else_block, .. } => assert!(else_block.is_none()),
            _ => panic!("expected an if statement"),
        }
    }

    #[test]
    fn if_else_parses() {
        let stmt = parse_one("if x { x = 1 } else { x = 2 }");
        match stmt {
            Stmt::If { else_block, .. } => assert!(else_block.is_some()),
            _ => panic!("expected an if statement"),
        }
    }

    #[test]
    fn else_if_parses_as_nested_if() {
        let stmt = parse_one("if x { x = 1 } else if y { x = 2 }");
        match stmt {
            Stmt::If { else_block: Some(block), .. } => {
                assert_eq!(block.len(), 1);
                assert!(matches!(block[0], Stmt::If { .. }));
            }
            _ => panic!("expected an if with a nested else-if"),
        }
    }

    #[test]
    fn block_with_multiple_statements() {
        let stmt = parse_one("if x { let a = 1\nlet b = 2\na = b }");
        match stmt {
            Stmt::If { then_block, .. } => assert_eq!(then_block.len(), 3),
            _ => panic!("expected an if statement"),
        }
    }

    #[test]
    fn missing_closing_brace_errors() {
        assert!(parse_str("if x { x = 1").is_err());
    }

    #[test]
    fn missing_block_after_if_errors() {
        assert!(parse_str("if x x = 1").is_err());
    }
    #[test]
    fn while_statement_parses() {
        let stmt = parse_one("while x < 10 { x = x + 1 }");
        assert!(matches!(stmt, Stmt::While { .. }));
    }

    #[test]
    fn while_body_can_have_multiple_statements() {
        let stmt = parse_one("while x { a = 1\nb = 2 }");
        match stmt {
            Stmt::While { body, .. } => assert_eq!(body.len(), 2),
            _ => panic!("expected a while statement"),
        }
    }

    #[test]
    fn while_missing_block_errors() {
        assert!(parse_str("while x x = 1").is_err());
    }
    #[test]
    fn print_statement_parses() {
        let stmt = parse_one("print x + 1");
        assert!(matches!(stmt, Stmt::Print(_)));
    }

    #[test]
    fn print_with_parentheses_parses() {
        let stmt = parse_one("print(42)");
        assert!(matches!(stmt, Stmt::Print(_)));
    }
    #[test]
    fn function_definition_parses() {
        let stmt = parse_one("fn add(a, b) { return a + b }");
        match stmt {
            Stmt::Function { name, def, .. } => {
                assert_eq!(name, "add");
                assert_eq!(def.params, vec!["a".to_string(), "b".to_string()]);
            }
            _ => panic!("expected a function"),
        }
    }

    #[test]
    fn function_with_no_params_parses() {
        let stmt = parse_one("fn ping() { return 1 }");
        match stmt {
            Stmt::Function { def, .. } => assert!(def.params.is_empty()),
            _ => panic!("expected a function"),
        }
    }

    #[test]
    fn call_parses_as_expression() {
        let stmt = parse_one("add(2, 3)");
        match stmt {
            Stmt::Expression(Expr { kind: ExprKind::Call { callee, args }, .. }) => {
                assert_eq!(callee.kind, ExprKind::Identifier("add".to_string()));
                assert_eq!(args.len(), 2);
            }
            _ => panic!("expected a call expression"),
        }
    }

    #[test]
    fn call_with_no_args_parses() {
        let stmt = parse_one("ping()");
        match stmt {
            Stmt::Expression(Expr { kind: ExprKind::Call { args, .. }, .. }) => assert!(args.is_empty()),
            _ => panic!("expected a call expression"),
        }
    }

    #[test]
    fn return_statement_parses() {
        let stmt = parse_one("return 42");
        assert!(matches!(stmt, Stmt::Return(_)));
    }

    #[test]
    fn modulo_binds_like_multiplication() {
        // 7 + 10 % 3  ->  7 + (10 % 3)
        let stmt = parse_one("7 + 10 % 3");
        let expected = Stmt::Expression(node(ExprKind::Binary {
            left: Box::new(node(ExprKind::Number("7".to_string()))),
            op: BinaryOp::Add,
            right: Box::new(node(ExprKind::Binary {
                left: Box::new(node(ExprKind::Number("10".to_string()))),
                op: BinaryOp::Modulo,
                right: Box::new(node(ExprKind::Number("3".to_string()))),
            })),
        }));
        assert_eq!(stmt, expected);
    }

    #[test]
    fn minus_on_a_new_line_starts_a_new_statement() {
        assert_eq!(parse_str("let y = x\n-3").unwrap().len(), 2);
    }

    #[test]
    fn bracket_on_a_new_line_is_not_an_index() {
        assert_eq!(parse_str("print x\n[1, 2]").unwrap().len(), 2);
    }

    #[test]
    fn paren_on_a_new_line_is_not_a_call() {
        assert_eq!(parse_str("let y = f\n(1 + 2)").unwrap().len(), 2);
    }

    #[test]
    fn line_ending_with_an_operator_continues() {
        assert_eq!(parse_one("1 +\n2"), parse_one("1 + 2"));
    }

    #[test]
    fn newlines_are_ignored_inside_brackets() {
        assert_eq!(parse_one("(1\n+ 2)"), parse_one("(1 + 2)"));
        assert_eq!(parse_one("[1,\n2\n- 1]"), parse_one("[1, 2 - 1]"));
        assert_eq!(parse_one("f(1\n+ 2,\n3)"), parse_one("f(1 + 2, 3)"));
        assert_eq!(parse_one("a[i\n+ 1]"), parse_one("a[i + 1]"));
    }

    #[test]
    fn leading_plus_on_a_new_line_is_an_error() {
        assert!(parse_str("let y = x\n+ 3").is_err());
    }

    #[test]
    fn stray_closing_paren_is_an_error_not_a_crash() {
        assert!(parse_str("fn )").is_err());
        assert!(parse_str(")").is_err());
    }

    // The message and position of the error this source gives.
    fn error_of(source: &str) -> (String, usize, usize) {
        let error = parse_str(source).unwrap_err();
        (error.message, error.pos.line, error.pos.column)
    }

    #[test]
    fn errors_name_tokens_the_way_the_user_typed_them() {
        let (message, line, column) = error_of("print (1 + 2\nprint 3");
        assert_eq!(message, "expected ')', found 'print'");
        assert_eq!((line, column), (2, 1));
    }

    #[test]
    fn error_at_the_end_points_after_the_last_token() {
        let (message, line, column) = error_of("let x = 5 +\n\n");
        assert_eq!(message, "expected a value, found the end of the input");
        assert_eq!((line, column), (1, 12));
    }

    #[test]
    fn missing_names_are_reported_where_they_should_be() {
        assert_eq!(error_of("let 5 = 1").2, 5);
        assert_eq!(error_of("fn (a) { }").2, 4);
        assert_eq!(error_of("fn f(a, 1) { }").2, 9);
    }

    #[test]
    fn bad_assignment_target_is_pointed_at() {
        assert_eq!(error_of("print 1\n  5 = 2").1, 2);
        assert_eq!(error_of("print 1\n  5 = 2").2, 3);
    }

    #[test]
    fn repeated_parameter_name_errors() {
        let (message, _, column) = error_of("fn f(a, a) { }");
        assert_eq!(message, "parameter 'a' is used twice");
        assert_eq!(column, 9); // the second one
    }

    #[test]
    fn const_says_it_is_not_supported_yet() {
        assert_eq!(error_of("const x = 1").0, "'const' is reserved but not supported yet");
    }

    #[test]
    fn for_over_a_range_parses() {
        let program = parse_str("for i in 0..n - 1 { print i }").unwrap();
        match &program[0] {
            Stmt::For { name, items: Items::Range(_, end), body } => {
                assert_eq!(name, "i");
                assert!(matches!(end.kind, ExprKind::Binary { op: BinaryOp::Subtract, .. }));
                assert_eq!(body.len(), 1);
            }
            other => panic!("expected a for loop, got {:?}", other),
        }
    }

    #[test]
    fn for_over_an_array_parses() {
        let program = parse_str("for x in [1, 2] { }").unwrap();
        assert!(matches!(program[0], Stmt::For { items: Items::Each(_), .. }));
    }

    #[test]
    fn broken_for_loops_say_what_is_missing() {
        assert_eq!(error_of("for i = 0 { }").0, "expected 'in', found '='");
        assert_eq!(error_of("for (i in 0..5) { }").0, "expected a variable name after 'for', found '('");
        assert_eq!(error_of("for i in 0..{ }").0, "expected a value, found '{'");
    }

    #[test]
    fn break_and_continue_parse_inside_loops() {
        assert!(parse_str("while true { if true { break } }").is_ok());
        assert!(parse_str("for i in 0..3 { for j in 0..3 { }\ncontinue }").is_ok());
    }

    #[test]
    fn break_and_continue_outside_a_loop_are_errors() {
        let (message, line, column) = error_of("print 1\nif false { break }");
        assert_eq!(message, "'break' can only be used inside a loop");
        assert_eq!((line, column), (2, 12));
        assert_eq!(error_of("continue").0, "'continue' can only be used inside a loop");
        assert!(parse_str("while true { }\nbreak").is_err());
    }

    #[test]
    fn a_function_inside_a_loop_is_not_in_the_loop() {
        assert!(parse_str("while true { fn f() { break } }").is_err());
        assert!(parse_str("while true { fn f() { }\nbreak }").is_ok());
    }

    #[test]
    fn lambda_is_an_expression() {
        let program = parse_str("let f = fn(a, b) { return a }").unwrap();
        match &program[0] {
            Stmt::Let { value: Expr { kind: ExprKind::Lambda(def), .. }, .. } => {
                assert_eq!(def.params.len(), 2);
            }
            other => panic!("expected a lambda, got {:?}", other),
        }
    }

    #[test]
    fn calls_and_indexes_can_be_chained() {
        let program = parse_str("f()[0](1)").unwrap();
        match &program[0] {
            Stmt::Expression(Expr { kind: ExprKind::Call { callee, args }, .. }) => {
                assert_eq!(args.len(), 1);
                assert!(matches!(callee.kind, ExprKind::Index { .. }));
            }
            other => panic!("expected a call, got {:?}", other),
        }
    }

    #[test]
    fn newlines_still_matter_in_a_lambda_inside_brackets() {
        // let y = x   and   -3   are two statements, not x - 3.
        let program = parse_str("f(fn(x) { let y = x\n-3\nreturn y })").unwrap();
        match &program[0] {
            Stmt::Expression(Expr { kind: ExprKind::Call { args, .. }, .. }) => match &args[0].kind {
                ExprKind::Lambda(def) => assert_eq!(def.body.len(), 3),
                other => panic!("expected a lambda, got {:?}", other),
            },
            other => panic!("expected a call, got {:?}", other),
        }
    }

    #[test]
    fn break_in_a_lambda_does_not_see_the_loop_outside() {
        assert!(parse_str("while true { let f = fn() { break } }").is_err());
    }
}
