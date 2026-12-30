# Rynix — Project State

## Work log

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

### 2026-12-20 — str() builtin
- First builtin function: `str(x)` converts any value (number/bool/string) to
  its text form, via the existing Display impl. Checked before user functions
  in the evaluator's Call arm; no lexer/parser/AST change (the grammar already
  parses `str(x)` as a call). Closes the strict-`+` gap. 144 tests (5 new).
  Notes 26. Commit: one file (eval.rs).

### 2026-12-21 — first-class functions
- A function is now a Value (Value::Function, a name-handle into the registry),
  so it can be stored in a variable, passed as an argument, and returned. A
  bare function name evaluates to this value; the call path invokes a function
  held in a variable/parameter; variables shadow functions of the same name.
  Evaluator-only (no front-end change). 150 tests (6 new). Notes 27. Commit:
  one file (eval.rs). Closures + lambdas deferred.

### 2026-12-23 — modulo (%)
- A full-stack operator: Percent token (lexer), BinaryOp::Modulo (AST), parsed
  in parse_term at multiplication precedence (parser), evaluated with remainder
  semantics (sign of dividend) and a `% 0` guard (eval). Integers only. 158
  tests (8 new). Notes 28. Commits: one per file (5).

### 2026-12-24 — a REPL
- Interactive read-eval-print loop. `cargo run` with no file starts it; a file
  argument still runs the file. A persistent Session (eval.rs) keeps ONE Env
  across lines, so state persists; the loop (main.rs) echoes a bare
  expression's value and survives errors. First change to the driver, not the
  language. 163 tests (5 new). Notes 29. Commits: one per file (2).

### 2026-12-26 — boolean equality + len()
- Boolean equality: `== !=` now work on booleans (two dispatch arms), so
  `true == false` and comparing comparison results work; cross-type stays a
  type error. len(): a builtin returning a string's character count; type
  error on non-strings. Both eval-only. 170 tests (7 new). Notes 30-31.
  Commits: one per feature (eval.rs).

### 2026-12-26 — arrays (build + read)
- First compound type. Full-stack: bracket tokens; Expr::Array + Expr::Index;
  array literals in the parser and indexing as a new postfix layer;
  Value::Array (Vec<Value>, heterogeneous, nests). Printing quotes strings
  inside; len() and == extend to arrays; indexing is zero-based with loud
  out-of-bounds errors, integer indices, no negatives, array-only. Read-only so
  far — element assignment and push are next. 185 tests (15 new). Notes 32.
  Commits: one per file (8 across the two steps).

### 2026-12-27 — mutable arrays (element assignment + push)
- Arrays became mutable. New Env::get_mut returns a &mut into a stored value
  (the first in-place mutation of a compound value). `a[i] = x` via a
  generalized assignment (lvalue is a variable or an index; single-level,
  nested deferred). push(a, x) is a mutating special-form builtin whose first
  arg must be an array variable; returns the new length. A bubble sort now runs
  in Rynix. 193 tests (8 new). Notes 33. Commits: one per file (3).

### 2026-12-28 — crash and correctness fixes
- Edge-case testing before v1.0 found real bugs; three fixed today.
- Integer overflow is a runtime error (checked arithmetic), not a Rust panic.
- Newlines end a statement: an operator, `[` or `(` at the start of a line no
  longer continues the line above (except inside brackets).
- Recursion: the interpreter runs on a 512 MB stack with a limit of 2000 nested
  calls, so runaway recursion is an error instead of a crash.
- 205 tests (12 new). Notes 34. Commits: one per file.

### 2026-12-28 — immediate print, input() and int()
- print writes straight to the screen, so output before an error is kept. Tests
  capture it instead. The duplicate `run` is gone; Session runs everything.
- input() / input(prompt) reads a line, always as a string. int(x) converts
  text to a number and errors on anything else.
- Builtins moved into call_builtin. Defining a function with a builtin's name
  is an error (it used to be silently ignored).
- 213 tests (8 new). Notes 35. Commits: one per file.

### 2026-12-29 — errors with line, column and a caret
- Every lexer, parser and runtime error now shows file:line:column, the source
  line and a caret. New src/error.rs (Pos, Error, render).
- Expr became a struct (kind + pos) around the old enum, now ExprKind.
- Parser messages use real symbols: `expected ')', found 'print'`.
- The REPL numbers its inputs, so an error can point into an earlier line.
- 228 tests (15 new). Notes 36. Commits: one per file.

### 2026-12-30 — v1.0
- Bug hunt before the release; three fixes: files that start with a byte order
  mark run, `fn f(a, a)` is an error, and `for`/`const` say they are reserved.
- examples/bubble_sort.ryx added. tests/examples.rs runs the real program on
  every example and checks exit codes and error output.
- 238 tests (10 new: 2 unit, 8 end-to-end). Notes 37. Commits: one per file.
- Tagged v1.0.0.

### 2026-12-30 — for loops (after v1.0)
- `for i in 0..n { }` and `for x in array { }`. New tokens `in` and `..`, new
  Stmt::For with Items (Range or Each), exec_for in the evaluator.
- The bubble sort example uses for loops now.
- 254 tests (16 new). Notes 38. Commits: one per file.

### 2026-12-30 — break and continue, v1.1.0
- Two more Flow signals, handled by the nearest loop. The parser counts open
  loops and rejects a misplaced `break` or `continue` before the program runs.
- examples/primes.ryx added.
- 264 tests (10 new). Notes 39. Commits: one per file.

## Snapshot
- Current version: v1.1.0 — a complete little programming language you can run
  from `.ryx` files OR interactively (REPL):
  arithmetic (incl. modulo), variables, mutation, booleans + boolean equality,
  comparisons, if/else, while, print, block scoping, first-class functions with
  recursion, strings, mutable arrays, and str/int/len/push/input builtins.
  Turing-complete.
- Milestone: arrays are complete — literals, indexing, element assignment, and
  push. Real algorithms now run (a bubble sort works), and overflow, newlines
  and deep recursion no longer crash or misparse. Programs can read input.
  Errors point at the exact line and column. v1.1 adds
  `for` loops, `break` and `continue`.

## What works
- Full pipeline: source -> tokens -> AST -> executed program (+ output).
- Arithmetic (+ - * / %, parens, precedence, unary minus, i64), booleans
  (incl. `==`/`!=`), comparisons (-> bool), with strict typing (mismatches
  are errors).
- Variables: `let` declares (block-local, shadows); `x = value` reassigns an
  existing variable in any enclosing scope.
- Control flow: if / else / else if; while; for (over a range or an array);
  break and continue. Blocks `{ }` are block-scoped.
- Functions: `fn name(params) { body }`, calls `name(args)` as expressions,
  `return expr`; recursion; hoisted (call-before-define works); a function
  sees globals + its params only; no-return yields 0.
- Functions are first-class values: `let f = fib`, pass a function as an
  argument, return a function. Represented by name (a registry handle); no
  closures or lambdas yet.
- Output: `print <expression>`, shown immediately (tests capture it).
- Runs `.ryx` source files from the command line (`cargo run -- file.ryx`):
  output to stdout, errors to stderr with a non-zero exit. examples/ corpus
  (factorial.ryx, fib.ryx, sum.ryx, bubble_sort.ryx, primes.ryx,
  numbers.ryx).
- Interactive REPL (`cargo run` with no file): one persistent session, state
  survives across lines, bare expressions are echoed, errors don't end the
  session. `exit`/`quit` or end-of-input to leave.
- Strings: double-quoted literals with `\n \t \" \\` escapes (resolved in the
  lexer); `+` concatenates; `== != < <= > >=` work (lexicographic). Mixed-type
  operations (e.g. string + number) are strict type errors.
- Builtins: `str(x)` (any value -> text), `int(x)` (text -> number), `len(x)`
  (string/array length), `push(arr, x)` (append in place), and
  `input(prompt)` (read a line; the prompt is optional). Their names cannot be
  used for functions.
- Arrays: literals `[1, 2, 3]` (heterogeneous, nestable), indexing `a[i]`,
  element assignment `a[i] = x`, `push(a, x)` (appends in place), `len`, and
  equality. Mutable — real algorithms (e.g. a bubble sort) run.
- Errors at every phase: lexer, parser, runtime (division by zero, undefined
  variable/function, assign-to-undefined, type mismatch, wrong arg count,
  integer overflow, too much recursion). Each one shows file, line, column and
  a caret under the exact spot.
- 264 passing tests (255 unit, 9 end-to-end), no warnings. Repo pushed; one commit per file.

## Architecture
- src/error.rs     — Pos, Error, and drawing an error with its caret
- src/lexer/       — token.rs, lexer.rs, mod.rs
- src/parser/      — ast.rs (Expr = ExprKind + position; Stmt: Let/Assign/If/While/For/Break/Continue/Print/
                     Function/Return/Expression), parser.rs, mod.rs
- src/interpreter/ — eval.rs (Value, Output, Flow, FuncDef, Env with a scope
                     stack + function registry + output; run/exec_block/
                     exec_scoped_block/exec/eval), mod.rs
- src/main.rs      — CLI: runs a `.ryx` file, or a REPL when given no file
- tests/examples.rs — runs the built program on the examples and on bad input
- docs/            — DESIGN.md, NOTES.md (0-39), PROJECT_STATE.md, README.md

## Grammar (current)
    program    -> statement*
    statement  -> let | assign | if | while | for | "break" | "continue" | print | function | return | expr
    let        -> "let" IDENTIFIER "=" expression
    assign     -> (IDENTIFIER | IDENTIFIER "[" expression "]") "=" expression
    if         -> "if" expression block ("else" (if | block))?
    while      -> "while" expression block
    for        -> "for" IDENTIFIER "in" expression (".." expression)? block
    print      -> "print" expression
    function   -> "fn" IDENTIFIER "(" (IDENT ("," IDENT)*)? ")" block
    return     -> "return" expression
    block      -> "{" statement* "}"
    expression -> comparison
    comparison -> additive (("<"|"<="|">"|">="|"=="|"!=") additive)*
    additive   -> term (("+" | "-") term)*
    term       -> unary (("*" | "/" | "%") unary)*
    unary      -> "-" unary | postfix
    postfix    -> factor ("[" expression "]")*
    factor     -> NUMBER | STRING | array | IDENTIFIER | call | "true" | "false" | "(" expression ")"
    array      -> "[" (expression ("," expression)*)? "]"
    call       -> IDENTIFIER "(" (expression ("," expression)*)? ")"

## Decisions locked
- Name: Rynix. Extension: .ryx. Implementation: Rust.
- Philosophy: diagnostics-first, DSA-capable, safety-flavoured, GC-backed.
- Strategy: tree-walk interpreter (current) -> bytecode VM -> native back-end.
- Integers: i64; literals kept as String through lexer+parser.
- Comments: ~ ... ~ (multi-line; unterminated is an error).
- Grammar layering encodes precedence; the evaluator is precedence-agnostic.
- Mutability: `let` declares (block-local, shadows); `=` reassigns existing.
- Booleans: distinct type; strict. `bool == bool` / `!=` now supported;
  cross-type comparison is still an error.
- Strings: third value type; `+` concatenates; comparisons lexicographic;
  escapes resolved in the lexer; mixed-type ops are strict type errors.
- Binary operators dispatch on (operator, operand types) rather than coercing
  both operands to int first.
- Builtins (e.g. `str`) are handled in the evaluator's call path, checked
  before user functions; they need no lexer/parser/AST support.
- Functions are first-class values, a name-handle into the registry
  (Value::Function(name)); a variable shadows a function of the same name. No
  closures or anonymous functions yet.
- Modulo `%` has multiplication precedence and remainder semantics (sign of the
  dividend, Rust's `%`); `% 0` is a runtime error, like `/ 0`.
- The REPL keeps one persistent Session (Env) across lines and echoes a bare
  expression's value; `cargo run` with no file starts it, a file argument runs
  that file. Driver logic in main.rs; the Session entry point in eval.rs.
- Arrays: `Value::Array(Vec<Value>)`, heterogeneous and nestable; literals
  `[...]`; indexing is a postfix rule binding tighter than unary; out-of-bounds
  is a runtime error; indices are non-negative integers; array-only for now.
- Arrays are mutable: `a[i] = x` (generalized assignment; single-level) and
  push(a, x) (mutating builtin, first arg must be a variable, returns the new
  length). Mutation goes through Env::get_mut.
- Control flow: braces, no parens on the condition; `if` is a statement;
  `else if` = nested if; block-scoped via a stack of scopes.
- for: the range end is excluded, arrays are looped over as a copy, and the loop
  variable is local to each round. Ranges are not values.
- break and continue act on the innermost loop; the parser rejects them outside
  one. A function body inside a loop starts fresh.
- print: a keyword; writes immediately. Tests capture the output instead.
- input() always returns a string. Conversion is explicit, with int().
- Newlines: a statement ends at the end of its line, unless inside ( ) or [ ]
  or when the line ends with an operator.
- Integer overflow is a runtime error; it never wraps.
- Errors carry a position. Operators point at the operator, index errors at the
  index, argument errors at the argument.
- Functions: named (no anonymous functions yet), hoisted; `return expr`, no-return -> 0;
  `return` via a Flow signal; lexical call scoping (globals + params only).

## Known limitations
- No closures or anonymous functions (lambdas); functions are first-class
  values but do not capture their defining scope.
- No chained calls like `f()()` (the call target must be a name).
- Numbers, booleans, strings, functions, and arrays (no floats or maps).
- No nested element assignment (`m[0][1] = x`); indexing is array-only (no
  string indexing) and has no negative indices.
- Errors have no error codes or "did you mean" suggestions, and show only where
  the failure happened, not the chain of calls that led there.
- Types are checked at runtime; the static checking planned in DESIGN.md is not
  built.
- Recursion is limited to 2000 nested calls.
- One expression with around 200,000 chained operators overflows the stack and
  crashes the interpreter.
- `const` and a bare `return` are not supported yet.
- The REPL is single-line only (each line is a complete program; no multi-line
  entry of an unterminated block).

## Next milestone — road to v1.0 (target: end of January 2027)
- Done: boolean equality, len(), arrays (complete — build, index, assign, push).
- Done: overflow, newline and recursion fixes.
- Done: immediate print, input(), int().
- Done: errors with line, column and a caret.
- Done: v1.0 polish pass — bug hunt, bubble sort example, end-to-end tests.
- Done in v1.1: `for` loops, `break` and `continue`.
- NEXT: closures and lambdas.
- Later: `const`, bare `return`; error codes and suggestions; nested index assignment; string
  indexing; the bytecode-VM backend.
