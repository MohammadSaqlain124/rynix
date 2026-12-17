# Rynix — Project State

## Session log

### 2026-08-29 — setup + scaffolding
- Environment setup; clean project; design doc; README; banner.

### 2026-08-30 — the lexer
- Token types + full lexer (`~...~` comments, line/column). Notes 0-10.

### 2026-08-31 — parser + interpreter
- AST, recursive-descent parser, tree-walking interpreter. Notes 11-13.

### 2026-09-01 — unary minus, variables, assignment
- Unary minus; variables + environment; assignment. Notes 14-16.

### 2026-12-06 — B1: booleans
- Value enum (Int | Bool); strict typing. 63 tests. Notes 17.

### 2026-12-08 — B2: comparison operators
- < <= > >= == != ; two-char lexer lookahead; produce Bool. 82 tests. Notes 18.

### 2026-12-11 — control flow + print
- if / else / else if; while; print (output buffer). 112 tests. Notes 19-21.

### 2026-12-14 — block scoping + functions
- Block scoping: environment became a stack of scopes; `let` is block-local
  (shadows), `=` reaches outward. 115 tests. Notes 22.
- Functions: named functions in a hoisted registry; `fn`/`return`/calls;
  recursion; `return` as a Flow signal; lexical call scoping (globals +
  params, not caller locals); no-return yields 0. 131 tests. Notes 23.
  Commits: one per file.

## Snapshot
- Current version: v0.7.0 — a complete little programming language:
  arithmetic, variables, mutation, booleans, comparisons, if/else, while,
  print, block scoping, and functions with recursion. Turing-complete.
- Milestone: functions done. Rynix can express real algorithms (recursion,
  loops, conditionals, local state, output).

## What works
- Full pipeline: source -> tokens -> AST -> executed program (+ output).
- Arithmetic (+ - * /, parens, precedence, unary minus, i64), booleans,
  comparisons (-> bool), with strict typing (type mismatches are errors).
- Variables: `let` declares (block-local, shadows); `x = value` reassigns an
  existing variable in any enclosing scope.
- Control flow: if / else / else if; while. Blocks `{ }` are block-scoped.
- Functions: `fn name(params) { body }`, calls `name(args)` as expressions,
  `return expr`; recursion; hoisted (call-before-define works); a function
  sees globals + its params only; no-return yields 0.
- Output: `print <expression>`, collected into a returned buffer.
- Errors at every phase: lexer, parser, runtime (division by zero, undefined
  variable/function, assign-to-undefined, type mismatch, wrong arg count).
- 131 passing tests, no warnings. Repo pushed; one commit per file.

## Architecture
- src/lexer/       — token.rs, lexer.rs, mod.rs
- src/parser/      — ast.rs (Expr incl. Call; Stmt: Let/Assign/If/While/Print/
                     Function/Return/Expression), parser.rs, mod.rs
- src/interpreter/ — eval.rs (Value, Output, Flow, FuncDef, Env with a scope
                     stack + function registry + output; run/exec_block/
                     exec_scoped_block/exec/eval), mod.rs
- src/main.rs      — runs a program (recursive factorial demo)
- docs/            — DESIGN.md, NOTES.md (0-23), PROJECT_STATE.md, README.md

## Grammar (current)
    program    -> statement*
    statement  -> let | assign | if | while | print | function | return | expr
    let        -> "let" IDENTIFIER "=" expression
    assign     -> IDENTIFIER "=" expression
    if         -> "if" expression block ("else" (if | block))?
    while      -> "while" expression block
    print      -> "print" expression
    function   -> "fn" IDENTIFIER "(" (IDENT ("," IDENT)*)? ")" block
    return     -> "return" expression
    block      -> "{" statement* "}"
    expression -> comparison
    comparison -> additive (("<"|"<="|">"|">="|"=="|"!=") additive)*
    additive   -> term (("+" | "-") term)*
    term       -> unary (("*" | "/") unary)*
    unary      -> "-" unary | factor
    factor     -> NUMBER | IDENTIFIER | call | "true" | "false" | "(" expression ")"
    call       -> IDENTIFIER "(" (expression ("," expression)*)? ")"

## Decisions locked
- Name: Rynix. Extension: .ryx. Implementation: Rust.
- Philosophy: diagnostics-first, DSA-capable, safety-flavoured, GC-backed.
- Strategy: tree-walk interpreter (current) -> bytecode VM -> native back-end.
- Integers: i64; literals kept as String through lexer+parser.
- Comments: ~ ... ~ (multi-line; unterminated is an error).
- Grammar layering encodes precedence; the evaluator is precedence-agnostic.
- Mutability: `let` declares (block-local, shadows); `=` reassigns existing.
- Booleans: distinct type; strict. `==`/`!=` on integers only.
- Control flow: braces, no parens on the condition; `if` is a statement;
  `else if` = nested if; block-scoped via a stack of scopes.
- print: a keyword; output collected into a buffer (testable, redirectable).
- Functions: named (not first-class), hoisted; `return expr`, no-return -> 0;
  `return` via a Flow signal; lexical call scoping (globals + params only).

## Known limitations
- No first-class functions / closures (can't pass a function as a value).
- Integers and booleans only (no strings, floats, arrays).
- No boolean equality (`true == false`).
- No way to run a `.ryx` file yet — the program is hardcoded in main.rs.

## Next milestone (candidates, decide next session)
- (a) Run `.ryx` files: a CLI that reads a source file from disk (makes the
  language actually usable, and gives a nice demo corpus).
- (b) Strings: a third value type, so `print "..."` works.
- (c) First-class functions / closures.
- (d) A REPL (read-eval-print loop).

## Next task
- Decide a/b/c/d (Claude will lay out trade-offs), then build.
