# Rynix — Project State

## Session log

### 2026-08-29 — setup + scaffolding
- Environment setup (Windows PATH; Rust 1.98.0). Clean project, design doc,
  README, banner. Commits: 4e930ec, 1e1196c.

### 2026-08-30 — the lexer
- Token types + full lexer (integers, identifiers, 10 keywords,
  `+ - * / =`, parens, `~...~` comments, Eof, line/column, clean errors).
  Notes 0-10. Commits: e310eed, 28ffa6a, 5555721, 7c703a2.

### 2026-08-31 — parser + interpreter
- AST (Expr, Box recursion, BinaryOp). Recursive-descent parser
  (expression -> term -> factor); precedence + left-associativity from
  grammar layering. Tree-walking interpreter; String->i64 lands here;
  division-by-zero as a runtime error. Notes 11-13.
  Commits: b1c7cc9, ab5d6d5, b7d7f57.

### 2026-09-01 — unary minus, variables, assignment
- Unary minus (new `unary` level). Variables (Stmt, Program, Identifier,
  the environment HashMap, run/exec/eval). Assignment (Stmt::Assign,
  one-token lookahead, existence check). Notes 14-16.
  Commits: fb8dfc2, 7f291da, 2dcbca1.

### 2026-12-06 — B1: booleans (after a ~3-month gap)
- Resumed; confirmed green (52 tests). Chose B (booleans/comparisons)
  before A (print). B1 done: `Value` enum (Int | Bool); eval returns Value;
  env is HashMap<String,Value>; `true`/`false` literals; STRICT typing via
  `as_int` (booleans never do arithmetic); Display impl. 63 tests.
  Notes 17. Commit 7a5f7f5 + four per-file docs commits.

### 2026-12-08 — B2: comparison operators
- Dropped pre-code comprehension checks in favour of an end-of-topic
  revision. Switched to one-commit-per-file always (even within a feature).
- B2 done: six comparison operators (`<` `<=` `>` `>=` `==` `!=`). Lexer
  two-char lookahead (match_char/read_operator); `=` left single_char_token.
  New parser level `parse_comparison` above `parse_additive` (renamed).
  Eval: comparisons produce Value::Bool via strict as_int. `==`/`!=` on
  integers only for now. 82 tests.
  Commits: b6e10d2, bdbd6fa, 1dbc3f0, c9e72bc, 670f951, 20e2ffe (one per file).

### 2026-12-09 — revision + docs
- End-of-topic revision of everything built so far; Notes 18; refreshed
  printable PDF; docs updated. (This entry + per-file docs commits.)

## Snapshot
- Current version: v0.5.1 — two value types (int, bool) with strict typing;
  arithmetic, variables, mutation, and comparisons all working.
- Milestone: B1 + B2 complete (booleans exist AND can be computed from
  comparisons). Next: control flow (if/while) — or a print statement first.

## What works
- Full pipeline: source -> tokens -> AST -> executed program.
- Arithmetic: + - * /, parentheses, precedence, left-associativity, unary
  minus, i64 semantics.
- Values: integers AND booleans (`true`/`false`); a `Value` enum.
- Comparisons: < <= > >= == != take integers, produce booleans; bind looser
  than + and -.
- Strict typing: booleans never do arithmetic or get compared as numbers;
  `1 + true`, `true < 5`, chained `1 < 2 < 3` are clean type errors.
- Variables: `let` declares/overwrites; `x = value` reassigns an existing
  variable; variables may hold booleans.
- Errors at every phase: lexer (illegal char, unterminated comment, lone
  `!`), parser (malformed statement, missing paren), runtime (division by
  zero, undefined variable, assign-to-undefined, type mismatch).
- 82 passing tests, no warnings. Repo pushed; one commit per file.

## Architecture
- src/lexer/       — token.rs, lexer.rs (match_char, read_operator), mod.rs
- src/parser/      — ast.rs (Expr, Stmt, BinaryOp incl. comparisons),
                     parser.rs (comparison -> additive -> term -> unary ->
                     factor), mod.rs
- src/interpreter/ — eval.rs (Value, Env, as_int, run/exec/eval), mod.rs
- src/main.rs      — runs a program, prints the result
- docs/            — DESIGN.md, NOTES.md (0-18), PROJECT_STATE.md, README.md

## Grammar (current)
    program              -> statement*
    statement            -> let_statement | assignment | expression_statement
    let_statement        -> "let" IDENTIFIER "=" expression
    assignment           -> IDENTIFIER "=" expression
    expression_statement -> expression
    expression -> comparison
    comparison -> additive (("<"|"<="|">"|">="|"=="|"!=") additive)*
    additive   -> term (("+" | "-") term)*
    term       -> unary (("*" | "/") unary)*
    unary      -> "-" unary | factor
    factor     -> NUMBER | IDENTIFIER | "true" | "false" | "(" expression ")"

## Decisions locked
- Name: Rynix. Extension: .ryx. Implementation: Rust.
- Philosophy: diagnostics-first, DSA-capable, safety-flavoured, GC-backed.
- Strategy: tree-walk interpreter (current) -> bytecode VM -> native back-end.
- Integers: i64; literals kept as String through lexer+parser, converted in
  the evaluator (swappable to bignum in one place).
- Comments: ~ ... ~ (multi-line; unterminated is an error).
- Grammar layering encodes precedence; the evaluator is precedence-agnostic.
- Mutability: `let` declares-or-overwrites; `=` reassigns existing only.
- Booleans: a distinct type; strict (no bool arithmetic, no bool comparison
  as numbers). Comparisons: `==`/`!=` on integers only for now.

## Known limitations
- No control flow yet (no if / while) — the next big step; conditions
  (booleans) now exist, so we are ready for it.
- No output from within the language (no `print`).
- No boolean equality (`true == false`) yet — a small add-on.
- Integers and booleans only (no floats, strings).
- No functions (fn/return reserved but unused).

## Next milestone (decide next session)
- `if` / `else` (and then `while`): control flow. This is the leap to a
  Turing-complete language. Needs a block/statement-list concept and a
  boolean condition (which we now have).
- OR a `print` statement first (small, gives visible output mid-run).

## Next task
- Decide: control flow (if/while) vs print. Then build it.
