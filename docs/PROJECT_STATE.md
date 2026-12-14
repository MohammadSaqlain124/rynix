# Rynix — Project State

## Session log

### 2026-08-29 — setup + scaffolding
- Environment setup (Windows PATH; Rust 1.98.0). Clean project, design doc,
  README, banner. Commits: 4e930ec, 1e1196c.

### 2026-08-30 — the lexer
- Token types + full lexer (integers, identifiers, keywords, operators,
  `~...~` comments, line/column, clean errors). Notes 0-10.

### 2026-08-31 — parser + interpreter
- AST, recursive-descent parser (precedence from grammar layering),
  tree-walking interpreter, division-by-zero. Notes 11-13.

### 2026-09-01 — unary minus, variables, assignment
- Unary minus; variables + environment; assignment with lookahead. Notes 14-16.

### 2026-12-06 — B1: booleans
- `Value` enum (Int | Bool); strict typing via as_int; true/false literals.
  63 tests. Notes 17.

### 2026-12-08 — B2: comparison operators
- Six comparisons (`< <= > >= == !=`); two-char lexer lookahead; new parser
  precedence level; produce Value::Bool. 82 tests. Notes 18.

### 2026-12-11 — control flow + print
- if / else (blocks, else-if, strict boolean condition, flat scope via a
  shared exec_block). while loops (same condition machinery, repeated).
  print (new keyword; output collected into an Output buffer, not printed
  directly, so it is testable and redirectable). 112 tests.
  Commits: one per file (brace tokens, if/else, while, print).

### 2026-12-14 — revision, docs, block scoping
- Consolidated revision of if/else, while, print; Notes 19-21; refreshed
  printable PDF; docs updated.
- Block scoping: the environment is now a stack of scopes. `let` is
  block-local (shadows); `=` reaches outward; blocks push/pop a scope.
  Notes 22. Commit: 4a25c8b.

## Snapshot
- Current version: v0.6.1 — a Turing-complete interpreted language, now
  with block-scoped variables:
  branches (if/else), loops (while), variables, mutation, booleans,
  comparisons, arithmetic, and output (print).
- Milestone: control flow + output complete. Rynix can express any
  computation. Next steps are about expressiveness, not capability.

## What works
- Full pipeline: source -> tokens -> AST -> executed program (+ output).
- Arithmetic: + - * /, parentheses, precedence, left-associativity, unary
  minus, i64 semantics.
- Values: integers and booleans; a `Value` enum. Strict typing: booleans
  never do arithmetic or get compared as numbers, and conditions must be
  booleans (`if 5 { }`, `1 + true`, `true < 5` are type errors).
- Comparisons: < <= > >= == != (integers -> boolean).
- Variables: `let` declares/overwrites; `x = value` reassigns existing.
- Control flow: `if` / `else` / `else if`; `while` loops. Blocks `{ ... }`
  are block-scoped: a `let` inside is local and vanishes when the block
  ends; `=` reaches outward to an existing variable; inner `let` shadows.
- Output: `print <expression>`, collected into a returned buffer.
- Errors at every phase: lexer, parser, runtime (division by zero,
  undefined variable, assign-to-undefined, type mismatch).
- 112 passing tests, no warnings. Repo pushed; one commit per file.

## Architecture
- src/lexer/       — token.rs, lexer.rs (match_char, read_operator), mod.rs
- src/parser/      — ast.rs (Expr; Stmt: Let/Assign/If/While/Print/Expr),
                     parser.rs, mod.rs
- src/interpreter/ — eval.rs (Value, Output, Env, as_int, as_bool,
                     run/exec_block/exec/eval), mod.rs
- src/main.rs      — runs a program, prints output then final value
- docs/            — DESIGN.md, NOTES.md (0-21), PROJECT_STATE.md, README.md

## Grammar (current)
    program    -> statement*
    statement  -> let | assign | if | while | print | expression
    let        -> "let" IDENTIFIER "=" expression
    assign     -> IDENTIFIER "=" expression
    if         -> "if" expression block ("else" (if | block))?
    while      -> "while" expression block
    print      -> "print" expression
    block      -> "{" statement* "}"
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
  the evaluator.
- Comments: ~ ... ~ (multi-line; unterminated is an error).
- Grammar layering encodes precedence; the evaluator is precedence-agnostic.
- Mutability: `let` declares-or-overwrites; `=` reassigns existing only.
- Booleans: a distinct type; strict (no bool arithmetic/comparison as
  numbers; conditions must be booleans). `==`/`!=` on integers only for now.
- Control flow: braces `{ }`, no parens around the condition; `if` is a
  statement; `else if` = nested if.
- Scope: block-scoped via a stack of scopes. `let` defines in the innermost
  scope (local; shadows an outer name); `=` updates an existing variable in
  any enclosing scope; blocks push/pop a scope (while: per iteration).
- print: a keyword; output collected into a buffer (testable, redirectable),
  not printed directly from the evaluator.

## Known limitations
- No functions (fn / return reserved but unused).
- Integers and booleans only (no floats, strings, arrays).
- No boolean equality (`true == false`) yet.

## Next milestone
- Functions (fn / return): definitions, calls, parameters, recursion. A
  function call reuses the scope stack — run the body in a fresh scope with
  the parameters pre-defined. The next big expressiveness leap.

## Next task
- Build functions (fn / return).
