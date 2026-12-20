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

### 2026-12-19 — .ryx file runner
- main.rs became a CLI: reads a `.ryx` path and runs it (stdout for output,
  stderr + non-zero exit for errors); dropped the old `Result:` echo. Added
  examples/ (factorial.ryx, fib.ryx, sum.ryx). No interpreter changes; 131
  tests unchanged. Commits: one per file.

### 2026-12-19 — strings (third value type)
- Value::Str added. Double-quoted literals with `\n \t \" \\` escapes resolved
  in the lexer; `+` concatenates; `== != < <= > >=` work on strings
  (lexicographic). Mixed-type ops (string + number) are strict type errors.
- Binary-op evaluation restructured: dispatch on (operator, operand types)
  instead of coercing both operands to i64 first — the seed of operator
  overloading. 139 tests (8 new). Notes 25. Commits: one per file.

## Snapshot
- Current version: v0.8.0 — a complete little programming language, run from
  `.ryx` source files:
  arithmetic, variables, mutation, booleans, comparisons, if/else, while,
  print, block scoping, functions with recursion, and strings.
  Turing-complete.
- Milestone: strings done — a third value type. Binary operators now dispatch
  on operand types (the seed of operator overloading). `.ryx` programs can
  print labels, not just numbers.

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
- Runs `.ryx` source files from the command line (`cargo run -- file.ryx`):
  output to stdout, errors to stderr with a non-zero exit. examples/ corpus
  (factorial.ryx, fib.ryx, sum.ryx).
- Strings: double-quoted literals with `\n \t \" \\` escapes (resolved in the
  lexer); `+` concatenates; `== != < <= > >=` work (lexicographic). Mixed-type
  operations (e.g. string + number) are strict type errors.
- Errors at every phase: lexer, parser, runtime (division by zero, undefined
  variable/function, assign-to-undefined, type mismatch, wrong arg count).
- 139 passing tests, no warnings. Repo pushed; one commit per file.

## Architecture
- src/lexer/       — token.rs, lexer.rs, mod.rs
- src/parser/      — ast.rs (Expr incl. Call; Stmt: Let/Assign/If/While/Print/
                     Function/Return/Expression), parser.rs, mod.rs
- src/interpreter/ — eval.rs (Value, Output, Flow, FuncDef, Env with a scope
                     stack + function registry + output; run/exec_block/
                     exec_scoped_block/exec/eval), mod.rs
- src/main.rs      — CLI runner (reads and runs a `.ryx` file)
- docs/            — DESIGN.md, NOTES.md (0-25), PROJECT_STATE.md, README.md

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
    factor     -> NUMBER | STRING | IDENTIFIER | call | "true" | "false" | "(" expression ")"
    call       -> IDENTIFIER "(" (expression ("," expression)*)? ")"

## Decisions locked
- Name: Rynix. Extension: .ryx. Implementation: Rust.
- Philosophy: diagnostics-first, DSA-capable, safety-flavoured, GC-backed.
- Strategy: tree-walk interpreter (current) -> bytecode VM -> native back-end.
- Integers: i64; literals kept as String through lexer+parser.
- Comments: ~ ... ~ (multi-line; unterminated is an error).
- Grammar layering encodes precedence; the evaluator is precedence-agnostic.
- Mutability: `let` declares (block-local, shadows); `=` reassigns existing.
- Booleans: distinct type; strict. `bool == bool` is still a type error.
- Strings: third value type; `+` concatenates; comparisons lexicographic;
  escapes resolved in the lexer; mixed-type ops are strict type errors.
- Binary operators dispatch on (operator, operand types) rather than coercing
  both operands to int first.
- Control flow: braces, no parens on the condition; `if` is a statement;
  `else if` = nested if; block-scoped via a stack of scopes.
- print: a keyword; output collected into a buffer (testable, redirectable).
- Functions: named (not first-class), hoisted; `return expr`, no-return -> 0;
  `return` via a Flow signal; lexical call scoping (globals + params only).

## Known limitations
- No first-class functions / closures (can't pass a function as a value).
- Numbers, booleans, strings only (no floats, arrays).
- No int<->string conversion yet (a `str()` builtin would pair with strict `+`).
- No boolean equality (`true == false`).
- No modulo operator `%` yet (blocks FizzBuzz / primality demos).

## Next milestone (candidates, decide next session)
- (a) A `str()` builtin (number -> string), so `print "n = " + str(n)` works —
  pairs naturally with the strict `+` decision. Claude's lean.
- (b) A modulo operator `%` (small; unlocks FizzBuzz, primality).
- (c) First-class functions / closures.
- (d) A REPL (read-eval-print loop).

## Next task
- Decide, then build.
