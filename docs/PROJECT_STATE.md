# Rynix — Project State

## Session log

### 2026-08-29, 20:07 IST
- Resolved full environment setup (Windows PATH; Rust 1.98.0 confirmed).
- Consolidated a nested-folder mistake into one clean project.
- Finalized design doc (docs/DESIGN.md) and README.
- Committed scaffolding: `cargo run` prints the banner.
- Commits: 4e930ec (design doc), 1e1196c (skeleton).

### 2026-08-30, 22:35 IST
- Built Token data structures + the full lexer (integers, identifiers,
  10 keywords, `+ - * / =`, parens, `~...~` comments, Eof, line/column
  positions, clean errors). Changed comments from `//` to `~...~`.
- Wrote learning notes (NOTES.md sections 0-10) and a printable PDF.
- Commits: e310eed, 28ffa6a, 5555721, 7c703a2.

### 2026-08-31 (10:04 start)
- Built the AST (Expr enum, Box for recursion, BinaryOp).
- Built the recursive-descent parser (grammar: expression -> term ->
  factor). Precedence and left-associativity fall out of grammar layering.
- Built the tree-walking interpreter. Children-first evaluation obeys
  precedence for free. String->i64 decision landed here. Division-by-zero
  handled as a runtime error.
- Notes: NOTES.md sections 11 (AST), 12 (parser), 13 (interpreter).
- Commits: b1c7cc9 (AST), ab5d6d5 (parser), b7d7f57 (interpreter).

### 2026-09-01
- Added UNARY MINUS: new `unary` grammar level below `term`, so negation
  binds tighter than * and /; recursion handles --5. UnaryOp::Negate.
- Added VARIABLES: Stmt type (Let, Expression) + Program; Expr::Identifier;
  the ENVIRONMENT (HashMap<String,i64>); run/exec/eval split. Rynix became
  a real language (multi-statement programs sharing memory).
- Added ASSIGNMENT: Stmt::Assign; one-token lookahead (peek_next) to tell
  `x = 10` (assignment) from `x + 2` (expression); existence check so `=`
  only reassigns an existing variable (else error). `let` declares,
  `=` reassigns.
- Notes: NOTES.md sections 14 (unary minus), 15 (variables), 16 (assignment).
- Commits: fb8dfc2 (unary minus), 7f291da (variables), 2dcbca1 (assignment).

### 2026-12-06, ~23:30 IST
- Resumed after a ~3-month gap (final-year project, exams, back recovery).
- Confirmed the build was still green (52 tests) before changing anything.
- Decided sequencing: B (booleans/comparisons) BEFORE A (print), because
  `print` is then built once against the final value model.
- B1 DONE — booleans and a real value type:
  - New `Value` enum (Int | Bool); `eval` now returns `Value`, not i64.
  - Environment is now HashMap<String, Value>.
  - `true` / `false` literals (Expr::Bool); the lexer already had the
    keywords from session two.
  - STRICT typing via an `as_int` helper: booleans never act as numbers.
    `1 + true`, `-true`, `true * 3` are runtime TYPE ERRORS. Chosen over
    C-style (bool=int) and Python-style (bool coerces to int) to match
    the safety-flavoured philosophy.
  - Display impl so values print as `15` / `true`.
- 63 passing tests (up from 52), no warnings.
- Notes: NOTES.md section 17 (booleans + value type).
- Commits: 7a5f7f5 (feat: booleans), plus a docs commit for this update.

## Snapshot
- Current version: v0.5.0 — Rynix has two value types (int, bool) with
  strict type checking.
- Current milestone: B1 (booleans) complete. Next: B2 (comparison
  operators), then A (print statement).

## What works
- Full pipeline: source text -> tokens -> AST -> executed program.
- Arithmetic: + - * /, nested parentheses, correct precedence and
  left-associativity, unary minus (-5, --5, -(3+2)), integer (i64)
  semantics.
- Values: integers AND booleans (`true` / `false`). A `Value` enum
  (Int | Bool) is what evaluation produces.
- Strict typing: booleans never participate in arithmetic; `1 + true`,
  `-true`, `true * 3` are clean runtime type errors.
- Variables: `let` declares (create/overwrite); `x = value` reassigns an
  existing variable (errors if undefined); variables may hold booleans.
- Errors at every phase: illegal char / unterminated comment (lexer);
  malformed statement / missing paren / let-without-name (parser);
  division by zero / undefined variable / assign-to-undefined / type
  mismatch (runtime).
- 63 passing tests, no warnings.
- Repo: MohammadSaqlain124/rynix, branch main, all pushed.

## Architecture (current)
- src/lexer/       — token.rs, lexer.rs, mod.rs
- src/parser/      — ast.rs (Expr incl. Bool; Stmt), parser.rs, mod.rs
- src/interpreter/ — eval.rs (Value enum, Env, as_int, run/exec/eval), mod.rs
- src/main.rs      — wires the pipeline; runs a program; prints the result
- docs/            — DESIGN.md, NOTES.md, PROJECT_STATE.md, README.md

## Grammar (current)
    program              -> statement*
    statement            -> let_statement | assignment | expression_statement
    let_statement        -> "let" IDENTIFIER "=" expression
    assignment           -> IDENTIFIER "=" expression
    expression_statement -> expression
    expression -> term (("+" | "-") term)*
    term       -> unary (("*" | "/") unary)*
    unary      -> "-" unary | factor
    factor     -> NUMBER | IDENTIFIER | "true" | "false" | "(" expression ")"

## Decisions locked
- Name: Rynix. Extension: .ryx. Implementation: Rust.
- Philosophy: diagnostics-first, DSA-capable, safety-flavoured, GC-backed.
- Strategy: tree-walk interpreter (DONE) -> bytecode VM -> deferred native
  back-end.
- Integers: i64 semantics; literals kept as String through lexer+parser,
  converted to i64 only in the evaluator (swappable to bignum in one line).
- Comments: ~ ... ~ (multi-line; unterminated is an error).
- Grammar layering encodes precedence; the evaluator is precedence-agnostic.
- Mutability: `let` declares-or-overwrites; `=` reassigns an existing
  variable only (assign-to-undefined is an error).
- Booleans: a DISTINCT value type (not C-style int-as-bool, not
  Python-style coercion). Strict — booleans never do arithmetic;
  `1 + true` is a type error.

## Known limitations
- No comparison operators yet (`<`, `>`, `==`, `!=`, `<=`, `>=`) — that is
  B2, the next step.
- No output from within the language (no `print`) — only the final value
  is shown. That is A, after B2.
- No control flow (no if / while).
- Integers and booleans only (no floats, strings).
- No functions (fn/return reserved but unused).

## Next milestone
- B2 — comparison operators (`<`, `>`, `==`, `!=`, `<=`, `>=`): take
  integers, produce booleans. New lexer tokens (two-char ones need
  lookahead), a new precedence level (comparisons bind looser than +/-),
  and eval rules returning Value::Bool. Groundwork for if/while.
- Then A — a `print` statement for output mid-run.

## Next task
- Build B2 (comparisons). After B2: full recap + refreshed NOTES PDF.
