# Rynix — Language Design Document

**Status:** Draft (living document)
**Language version:** 1.1.0
**Author:** Mohd Saqlain Hussain (Sam)

> **Goal and current state.** Sections 1 to 9 describe the language I am
> aiming for. What exists today is a tree-walking interpreter with types
> checked at runtime. Static type checking, the bytecode VM and the garbage
> collector are not built yet. Section 15 records what has actually been done.

---

## 1. What Rynix is meant to be

The goal for Rynix is a statically-typed, imperative programming language
with a hand-written, multi-phase compiler. It should be a language you can
actually *write algorithms in*, from basic programs up to
data-structures-and-algorithms (DSA) level work, with clear error
messages and attention to time and space complexity.

Rynix is safety-flavoured (no null, explicit types, predictable
behaviour) but garbage-collected. It sits closer to Go than to Rust on
the systems-vs-ergonomics spectrum: safe and simple, not
manual-memory-management.

## 2. Philosophy & design values

In priority order, when values conflict:

1. **Diagnostics first.** Error messages are a feature, not an
   afterthought. Every error points at the exact source span and, where
   possible, suggests a fix. The model to follow is rustc.
2. **Explicit over implicit.** The reader should not have to guess types
   or control flow. Clarity beats cleverness.
3. **Predictable cost.** The language should not hide expensive
   operations. Complexity is documented and, eventually, checked.
4. **Small and teachable.** Every feature must be explainable. If a
   feature can't be justified, it doesn't ship.

## 3. Distinguishing angle: complexity-awareness

The idea I most want to explore:

- The standard library will document the time and space complexity of every
  operation.
- (Research goal, later) A linter that detects and *warns* about
  accidental super-linear patterns (e.g. an O(n²) built from nested
  linear scans).

This angle is a stated non-trivial goal, not a v1.0 requirement.

## 4. Non-goals (honesty)

- Not a manual-memory / borrow-checked systems language (v1.0).
- Not the fastest language; correctness and clarity come first.
- Not attempting native codegen early — see §7.
- Not implementing every advanced feature; tiers in §8 are ordered and
  we finish each before starting the next.

## 5. Type system

- **Static**, checked at compile time.
- **Nominal** (types are equal by name, not shape).
- **Explicit annotations first**; local (bidirectional) type inference
  added later so `let x = 5` works. Global Hindley–Milner inference is
  an advanced, optional goal.
- **Generics**: intermediate tier. Monomorphization vs boxing decided
  when we reach it.

## 6. Memory model

- **Value semantics** through the early phases (no heap).
- A **simple mark-and-sweep tracing GC** introduced as an explicit
  milestone once heap types (strings, arrays) exist.
- Ownership / region-based memory is an advanced research track, not a
  v1.0 feature.

## 7. Compilation strategy (a progression, not one choice)

1. **Tree-walking interpreter** — fastest path to a running language;
   validates semantics and the type checker.
2. **Custom IR + bytecode VM** — the highest-value learning phase.
3. **Native / portable back-end** — chosen at Phase 5. Candidates:
   WebAssembly, Cranelift, hand-rolled x86-64. Deliberately deferred.

## 8. Language features (tiers, built strictly in order)

- **Core (v0.1–v1.0):** int/float/bool/string literals, variables &
  constants, arithmetic & comparison operators, if/else, while & for,
  functions with typed params & returns, lexical scoping, print/I/O,
  comments.
- **Intermediate (post-1.0):** arrays, structs, enums, pattern matching,
  modules, closures, error handling, generics.
- **Advanced:** iterators, standard library, maps, traits, concurrency.
- **Experimental / research:** ownership, compile-time evaluation,
  macros, complexity linter, incremental compilation.

## 9. Compiler architecture (phase boundaries are sacred)

    Source
      -> Lexer      -> Tokens
      -> Parser     -> AST
      -> Name Resolution
      -> Type Checking
      -> IR
      -> (Optimization, later)
      -> Code Generation
      -> Runtime + Standard Library

Rule: phases communicate ONLY through their defined data structures
(tokens, AST, IR). No phase reaches into another's internals.

## 10. Repository structure (grows with the project)

Current:

    rynix/
    ├── Cargo.toml
    ├── README.md
    ├── docs/           DESIGN.md, NOTES.md, PROJECT_STATE.md
    ├── examples/       sample .ryx programs
    └── src/
        ├── main.rs         file runner and REPL
        ├── error.rs        positions and error display
        ├── lexer/          token.rs, lexer.rs
        ├── parser/         ast.rs, parser.rs
        └── interpreter/    eval.rs

New directories (semantic/, types/, ir/, backend/, runtime/, tests/,
benchmarks/) are added only when
the corresponding phase actually exists — never scaffolded ahead of time.

## 11. Roadmap

Done, as of v1.1: lexer, parser, evaluation, variables and scoping,
booleans, comparisons, `if`, `while`, `for`, `break` and `continue`, functions and recursion, strings,
modulo, a file runner, a REPL, arrays, basic input, and
errors with line, column and a caret.

- Next — `const`, error codes and suggestions, nested array assignment, closures, string indexing
- Later — type checker, bytecode VM, garbage collector

The order changed from the first plan: I put a usable interpreter first and
moved the type checker and VM after v1.0.

## 12. Diagnostics standard

Every user-facing error must eventually include: an error code, the
source file, a line:column span, a caret pointing at the offending text,
and (where possible) a help/suggestion line. Format may evolve.

## 13. Testing standard

Every feature ships with tests: unit, integration, end-to-end, and
negative (invalid input produces the right error). Every fixed bug
becomes a permanent regression test.

## 14. Open questions (decide later)

- Native back-end target (Phase 5).
- Generics: monomorphization vs boxing.
- Integer model (fixed-width vs arbitrary precision).
- Concurrency model (if any).

## 15. Design-decision changelog

- 2026-08-29 — Language named Rynix; extension `.ryx`. Implementation
  language: Rust. Philosophy: diagnostics-first, DSA-capable,
  safety-flavoured, GC-backed. Strategy: interpreter -> bytecode VM ->
  deferred native back-end.

- 2026-08-30 — Comments are delimited with `~ ... ~` (multi-line; an
  unterminated comment is an error), chosen over `//` to look distinct.
- 2026-08-31 — Integer literals are kept as text (`String`) through the
  lexer and parser, and converted to `i64` only in the evaluator, so the
  numeric representation can change (e.g. to bignum) in one place.
- 2026-09-01 — Mutability model: `let` declares (and overwrites); a bare
  `name = value` reassigns an existing variable only (assigning to an
  undefined variable is an error).
- 2026-12-06 — Booleans are a distinct value type, not integers, and are
  strict: a boolean never acts as a number (`1 + true` is a type error),
  rather than C-style (bool = int) or Python-style (bool coerces to int).
  The evaluator now produces a `Value` (Int | Bool).
- 2026-12-09 — Comparison operators (`<` `<=` `>` `>=` `==` `!=`) take two
  integers and produce a boolean; they bind looser than `+`/`-` (a new
  grammar level above arithmetic). `==`/`!=` compare integers only for now
  (boolean equality deferred). Strict typing makes `true < 5` and the
  chained `1 < 2 < 3` type errors.
- 2026-12-11 — Control flow and output. `if`/`else`/`else if` and `while`
  use `{ }` blocks with no parens around the condition; `if` is a statement;
  conditions must be booleans (strict). Blocks use flat scope for now (block
  scoping deferred). `print` is a keyword; output is collected into a buffer
  that `run` returns, rather than printed directly, so it is testable and
  redirectable. Rynix is now Turing-complete.
- 2026-12-14 — Block scoping: the environment is a stack of scopes. `let`
  defines in the innermost scope (block-local; shadows an outer name), `=`
  updates an existing variable in any enclosing scope, and each block
  (if/while body) pushes and pops its own scope. Replaces the earlier flat
  scope.
- 2026-12-14 — Functions. Named functions (not first-class) in a registry,
  hoisted so calls may precede definitions and recursion works. `fn name(params)
  { body }`, calls `name(args)` as expressions, `return expr`. A function
  falling off the end yields 0. `return` unwinds via a Flow control-flow
  signal; calls use lexical scoping (globals + parameters, not the caller's
  locals). New token: comma.
- 2026-12-19 — A command-line runner: `cargo run -- file.ryx` reads a `.ryx`
  source file and runs it (output to stdout, errors to stderr with a non-zero
  exit). The `.ryx` extension is a convention, not enforced — the runner reads
  any path. Dropped the old last-value `Result:` echo; programs communicate
  through `print`. Added an examples/ corpus.
- 2026-12-19 — Strings: a third value type (Value::Str). Double-quoted literals
  with `\n \t \" \\` escapes resolved in the lexer; `+` concatenates two
  strings; `== != < <= > >=` compare strings (lexicographic). Mixed-type
  operations (string + number, string < number) are strict type errors. The
  binary-operator evaluator was restructured to dispatch on (operator, operand
  types) instead of coercing both operands to i64 first — the seed of operator
  overloading. New token: Str; new AST node: Str.
- 2026-12-20 — `str()`, Rynix's first builtin function: converts any value
  (number, boolean, string) to its text form, implemented with the existing
  Display impl. Checked before user-defined functions in the evaluator's Call
  path; needs no lexer/parser/AST support because the grammar already parses
  `str(x)` as a call. Closes the strict-`+` gap -- `"n = " + str(n)` now works.
- 2026-12-21 — First-class functions: a function is now a Value
  (Value::Function), so it can be stored in a variable, passed as an argument,
  and returned. Represented as a name-handle into the function registry; a bare
  function name evaluates to this value, and the call path invokes a function
  held in a variable or parameter. Variables shadow functions of the same name.
  Evaluator-only (no front-end change). Closures and anonymous functions
  deferred to their own later topics.
- 2026-12-23 — Modulo `%`: a full-stack operator touching every phase -- a
  Percent token (lexer), a Modulo binary op (AST), parsed in `parse_term` at
  multiplication precedence (parser), and evaluated with remainder semantics
  (sign of the dividend) and a `% 0` guard (evaluator). Integers only.
- 2026-12-24 — A REPL (interactive read-eval-print loop). `cargo run` with no
  file argument starts it; a file argument still runs the file. A persistent
  `Session` (added to eval.rs) keeps ONE Env alive across lines, so variables
  and functions defined earlier remain in scope; the loop (in main.rs) echoes a
  bare expression's value and keeps going after an error. First change to the
  driver rather than the language itself. Completes the planned feature arc.
- 2026-12-26 — Boolean equality: `== !=` extended to booleans (two dispatch
  arms); cross-type comparison stays a type error. len(): a builtin returning a
  string's character count (characters, not bytes), with a type error on
  non-strings -- the same shape arrays will reuse. Both evaluator-only.
- 2026-12-26 — Arrays, the first compound type. Full-stack: bracket tokens,
  Expr::Array + Expr::Index, array literals in the parser and indexing as a new
  postfix rule (between unary and factor), and Value::Array(Vec<Value>) --
  heterogeneous, nestable, with structural equality from Rust's Vec. Printing
  quotes strings inside a container; len() and == extend to arrays. Indexing is
  zero-based, bounds-checked (loud error), integer-only, non-negative, and
  array-only. Element assignment and push deferred to the next step.
- 2026-12-27 — Mutable arrays. A new Env::get_mut returns a mutable reference
  to a stored value, enabling the first in-place mutation of a compound value.
  `a[i] = x` via a generalized assignment statement (the left of `=` may be a
  variable or a single-level index; nested deferred). push(a, x) is a mutating
  special-form builtin: its first argument must be an array variable (values
  are copied, so it needs a named target), and it returns the new length.
- 2026-12-28 — Newlines end statements. An operator, `[` or `(` at the start of
  a line does not continue the previous line, unless inside ( ) or [ ]. Before
  this, `let y = x` followed by `-3` was silently read as `x - 3`.
- 2026-12-28 — Integer overflow is a runtime error, never a wrap or a crash.
- 2026-12-28 — Recursion is capped at 2000 nested calls, and the interpreter
  runs on a thread with a 512 MB stack so that the cap is always reached before
  the real stack runs out.
- 2026-12-28 — `print` writes immediately. This replaces the earlier decision to
  collect output and show it at the end, which lost everything on an error.
- 2026-12-28 — input() always returns a string, and int() converts it. The type
  of a value never depends on what the user typed. int() on bad text is an
  error, not 0.
- 2026-12-28 — Builtin names are reserved: defining a function called `len`,
  `input` and so on is an error.
- 2026-12-29 — Every error carries one position and is shown with file, line,
  column, the source line and a caret (section 12). Positions live on a wrapper
  struct, Expr { kind, pos }, and are ignored when comparing trees. Error codes,
  spans and suggestions are deferred past v1.0.
- 2026-12-30 — Version 1.0. Two parameters of one function cannot share a name.
  `for` and `const` are reserved and say so when used. A byte order mark at the
  start of a file is ignored.
- 2026-12-30 — `for name in start..end` and `for name in array`. The end of a
  range is not included, so 0..len(a) is exactly the valid indexes. The loop
  works on a copy of the array, like assignment and calls do, and the loop
  variable is local to each round. `..` exists only in a for loop; a range is
  not a value. `in` is now a reserved word, a small breaking change after 1.0.
- 2026-12-30 — `break` and `continue`, for the innermost loop. Using one outside
  a loop is an error from the parser, before anything runs. A function written
  inside a loop does not count as being in that loop. Both words are reserved.
