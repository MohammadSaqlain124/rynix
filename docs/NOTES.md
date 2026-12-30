# Rynix — Learning Notes

My personal notebook for building the Rynix programming language and its
compiler from scratch, in Rust. Written so that even someone who knows
nothing about Rust or compilers can follow along. Updated as we learn.

---

## 0. What are we even building?

A **programming language** called Rynix, and the **compiler** that runs it.

- A *programming language* is a set of rules for writing instructions
  (like Python or C).
- A *compiler* is the program that reads code written in that language
  and turns it into something the computer can actually run.

We're writing our compiler in **Rust** (a fast, safe systems language).

Think of it like inventing a new human language AND also building the
translator that converts it into something others understand.

---

## 1. How a compiler is structured (the big picture)

A compiler is not one big blob. It's a **pipeline** — a series of stages,
each doing one job and passing its result to the next:

    Source code (plain text you write)
      -> Lexer        -> Tokens
      -> Parser       -> AST (a tree)
      -> Name Resolution
      -> Type Checking
      -> IR (intermediate representation)
      -> Code Generation
      -> Runnable output

**Golden rule:** each stage only talks to the next through a clearly
defined result (tokens, tree, etc). No stage reaches into another's
internals. This keeps everything testable and changeable.

Analogy: an assembly line. Each worker does one task and passes the
product along. Nobody reaches back to redo someone else's station.

---

## 2. The Lexer (Stage 1) — what and why

The **lexer** (also called scanner or tokenizer) is the FIRST stage.

**Problem it solves:** source code arrives as one long, flat string of
characters. For example `let x = 42` is just the characters
l, e, t, space, x, space, =, space, 4, 2 — meaningless individually.

**What the lexer does:** it chops that character stream into **tokens** —
meaningful chunks with labels. So `let x = 42` becomes:

    [ Let, Identifier("x"), Equals, Integer("42") ]

Whitespace gets thrown away. Each piece is now labeled.

Analogy: reading a sentence. Before you understand grammar, your brain
first splits the letters into WORDS. "Thecatsat" is hard; "The cat sat"
is easy. The lexer adds those word-boundaries.

**Why it's a separate stage:** the next stage (parser) is far simpler if
it works on clean labeled tokens instead of raw characters. One job per
stage.

---

## 3. Rust concept: enums (sum types)

To represent tokens, we use a Rust **enum**.

In many languages an enum is just a list of names (RED, GREEN, BLUE).
In Rust, an enum is more powerful: **each variant can carry its own
data**, of different types.

Example:

    enum Shape {
        Circle(f64),         // carries one number (radius)
        Rectangle(f64, f64)  // carries two numbers (width, height)
    }

A `Shape` value is EXACTLY ONE of these — never both, never neither.
This is perfect for tokens: a token is exactly one kind, and different
kinds carry different data (a number carries its digits; a `+` carries
nothing).

Bonus: later, when we process tokens, Rust FORCES us to handle every
variant, or it won't compile. The language catches whole classes of bugs
for us. This is a big reason we chose Rust.

---

## 4. The files we made for tokens

### `src/lexer/token.rs` (new)
Defines the data structures the lexer will produce:
- `TokenKind` — an enum of every kind of token (Integer, Identifier,
  Plus, Minus, Star, Slash, LeftParen, RightParen, Eof).
- `Token` — a struct holding a `TokenKind` PLUS its location
  (line, column) in the source.

We built the DATA STRUCTURES first, before the lexing logic. Habit:
"data before algorithm" — define what tokens ARE, then write the code
that makes them.

### `src/lexer/mod.rs` (new)
The "front door" of the lexer module. Right now it just says
`pub mod token;` to connect token.rs into the project.

### `src/main.rs` (modified)
Added `mod lexer;` so the program knows the lexer module exists.

**How Rust finds files:** `main.rs` says `mod lexer;` -> Rust looks for
`src/lexer/mod.rs` -> that says `mod token;` -> Rust looks for
`src/lexer/token.rs`. Each parent explicitly declares its children.
Nothing is visible unless connected this way.

---

## 5. The most important design decision so far

**We store integer literals as text (a `String`), not as a parsed number.**

So the token is `Integer("42")`, not `Integer(42)`.

**Why?** The lexer's only job is to recognize "these characters form a
number." It should NOT decide how that number is stored (64-bit? bignum?).
If the lexer stored `Integer(i64)`, it would be permanently deciding that
Rynix integers are 64-bit — and if we later switch to arbitrary-precision
(bignum) numbers, we'd have to go back and change the lexer.

By keeping it a `String`, the lexer stays ignorant of representation.
The decision "turn these digits into an i64 / bignum" moves to a LATER
stage that's actually responsible for it.

Analogy: a mailroom clerk routes an envelope labeled "number literal"
without opening it. Opening it and doing the accounting is a different
department's job. If the clerk started doing accounting, changing the
accounting software would wrongly force retraining the clerk.

General principle: **each stage makes only the decisions it owns, and
defers everything else.** (This is sometimes called "deferring
commitment" — don't lock in a decision until the stage that needs it.)

---

## 6. Rust concept: `#[derive(...)]`

On top of `TokenKind` and `Token` we wrote:

    #[derive(Debug, Clone, PartialEq)]

This auto-generates standard behavior so we don't hand-write it:
- `Debug`   -> lets us print a value for inspection (great for debugging).
- `Clone`   -> lets us copy a value when needed.
- `PartialEq` -> lets us compare values with `==` (our tests need this).

Deriving is the normal, idiomatic Rust way to get this for free.

---

## 7. Rust concept: tests in the same file

Rust convention: unit tests live in the same file as the code, inside:

    #[cfg(test)]
    mod tests {
        use super::*;   // pull in the code from this file
        ...
    }

- `#[cfg(test)]` means "only compile this when running tests" — it's not
  part of the real program.
- `cargo test` runs them.

Our first two tests just check that a `Token` correctly holds its kind
and location. They prove the data structures work — NOT that lexing
works (there's no lexer yet).

---

## 8. Things that confused me / gotchas

- **Windows PATH:** after installing Rust, the terminal couldn't find
  `cargo`/`rustc` until I opened a FRESH terminal. Environment variables
  are read once when a terminal opens; changes need a new terminal.
- **Doubled folder:** I accidentally created `rynix\rynix` (nested). Cargo
  commands must be run from the folder that has `Cargo.toml`. Always
  check the terminal path before running commands.
- **"never used" warnings:** Rust warned that my token variants are never
  used. That's EXPECTED — nothing creates tokens yet. The lexer will.
  Warnings aren't always errors; sometimes they're just "not yet".

---

## Current status
- Project scaffold works (`cargo run` prints a banner).
- Token data structures defined and tested (2 passing tests).
- Next: write the actual lexer logic — read a source string and produce
  a list of tokens.

---

## 9. The Lexer logic (Stage 1, now actually working)

We built `src/lexer/lexer.rs` — the code that reads real source text and
produces tokens. Before, we only had the token *types*; now we have the
thing that *makes* them.

### How it works: the cursor

The lexer holds:
- `chars`: the source turned into a list of characters (so we can jump to
  any position by number).
- `pos`: how far we've read (starts at 0, marches forward).
- `line`, `column`: where we are in the source, for error messages.

It walks the source one character at a time. At each character it decides:
- whitespace  -> skip it
- a digit     -> read a whole number (loop until digits stop)
- + - * / ( ) -> emit that single-character token
- anything else -> report an error and stop

At the very end it adds one `Eof` token so later stages know where input
ends.

### Two fundamental operations: peek and advance

- `peek()` looks at the current character WITHOUT moving. Used to *decide*.
- `advance()` consumes the current character and moves forward (updating
  line/column). Used to *commit*.

Almost every lexer is built from this pair: peek to look, advance to move.
Separating them is what lets us "look before we leap" — essential for
multi-character tokens.

### Fixed vs variable-length tokens (the key idea)

- `+` is ONE token made of ONE character. Easy: emit and move on.
- `423` is ONE token made of THREE characters. We must LOOP, consuming
  digits until a non-digit appears, collecting them into a string.

That loop lives in `read_number`. This same "keep consuming while a
condition holds" pattern will power identifiers, strings, and keywords
later.

Analogy: reading the number 423 off a page — your eye keeps scanning
right (4, 2, 3) until the digits stop, THEN you know the number.

### Rust concepts that showed up

- `Option<char>`: a value that is either `Some(c)` or `None`. `peek`
  returns this because at the end of input there's no character. Rust
  forces us to handle "there might be nothing here" — preventing
  read-past-the-end bugs.
- `Result<Vec<Token>, String>`: lexing either succeeds (`Ok` with the
  token list) or fails (`Err` with a message). Rust's standard way to
  handle errors that can happen — no exceptions, just a value we must
  check.
- The `?` operator: shorthand for "if this is None/Err, stop and return
  it now."

### Tests we wrote (6 new)

Empty input (only Eof), a single number, a multi-digit number as ONE
token, a full expression `1 + 2 * 3`, parentheses, and a NEGATIVE test
that an illegal character `@` produces an error instead of crashing.
Negative tests prove the compiler fails *gracefully*.

### Files
- `src/lexer/lexer.rs` (new) — the lexer.
- `src/lexer/mod.rs` (updated) — now exposes both `token` and `lexer`.
- `src/main.rs` (updated) — tokenizes a sample expression

---

## 10. Identifiers, keywords, and comments

### Identifiers (names)

An identifier is a name like `x`, `count`, `main`, `_temp1`. The rule:
- The FIRST character must be a letter or underscore.
- The REST can be letters, digits, or underscores.

So `count`, `_temp`, and `x1` are valid; `1x` is not an identifier — it
reads as the number `1` followed by the identifier `x`.

This is handled by `read_identifier_or_keyword`, which uses the SAME loop
pattern as `read_number`: start on a valid first character, then keep
consuming while the next characters are valid. Identifiers are numbers'
cousin.

Two helper functions express the "first vs rest" rule:
- `is_identifier_start`  -> letter or underscore
- `is_identifier_continue` -> letter, digit, or underscore

### Keywords (the "read then classify" trick)

Keywords are reserved words like `let` and `if`. They LOOK exactly like
identifiers (they're just letters). So how does the lexer know `let` is
special but `count` isn't?

The trick: **read the whole word first, THEN check if it's a keyword.**
We read every letter (`l`, `e`, `t`), get the finished word, and look it
up in a keyword list. If it's there -> keyword token. If not -> plain
identifier.

Because the check happens on the COMPLETE word, `lettuce` is never
mistaken for `let` + `tuce`. The lexer reads all of `lettuce`, checks the
list, doesn't find it, and makes it an identifier.

The key line does this compactly:
`keyword_kind(&text).unwrap_or(TokenKind::Identifier(text))`
= "if it's a keyword use that; otherwise, it's an identifier."

### Rynix's keywords (so far)

These 10 words are reserved. The lexer recognizes them now; their exact
meaning is defined later when the parser and semantics reach them.

| Keyword  | Purpose (planned)                     |
|----------|---------------------------------------|
| let      | declare a variable                    |
| const    | declare a constant                    |
| if       | conditional                           |
| else     | the alternative branch of an if       |
| while    | loop while a condition holds          |
| for      | loop over a range/collection          |
| fn       | define a function                     |
| return   | return a value from a function        |
| true     | boolean literal (true)                |
| false    | boolean literal (false)               |

More keywords will be added as the language grows.

### Comments: Rynix uses ~ ... ~

Most languages use `//` or `/* */`. Rynix deliberately uses a tilde on
both sides — `~ this is a comment ~` — mainly to look distinct. Comments
are for humans; the lexer discards them and they never become tokens.

Design consequences (honest notes):
- A Rynix comment can span MULTIPLE lines (like a block comment), which a
  `//` line comment couldn't.
- Because it's delimited by `~` on both sides, forgetting the closing `~`
  would eat the rest of the file. So an unterminated comment is treated
  as an ERROR (with the position where it started), not silently ignored.
- Using `~` for comments means `~` can't also be an operator later. We
  don't need it as one, so that's an acceptable trade.

`skip_comment` consumes the opening `~`, then everything up to the next
`~`. If it reaches the end of input first, it returns an error.

### Files changed
- `src/lexer/token.rs` — added keyword variants (Let, Const, ... False)
  and the `=` token (Equals). (Comments need NO token — they're discarded.)
- `src/lexer/lexer.rs` — added identifier/keyword reading, `~...~`
  comment skipping, and unterminated-comment errors.
- `src/main.rs` — demo now tokenizes `let count = 42 ~ a comment ~`.

### Status
The lexer is complete for our core vocabulary: integers, identifiers, 10
keywords, `+ - * / =`, parentheses, `~...~` comments, whitespace, and
Eof — all with line/column positions, and clean errors for bad input.
16 passing tests.

---

## 11. The AST (Abstract Syntax Tree)

### The problem the AST solves

The lexer gave us a flat LIST of tokens:

    1 + 2 * 3  ->  [ Integer("1"), Plus, Integer("2"), Star, Integer("3") ]

But a flat list doesn't capture MEANING. `1 + 2 * 3` should be 7, not 9,
because `*` binds tighter than `+` (do 2*3 first, then 1+6). The list has
no notion of grouping or priority — everything is at the same level.

We need a structure that captures how the pieces RELATE. That structure
is a TREE — the Abstract Syntax Tree.

### Tree shape encodes meaning

`1 + 2 * 3` becomes:

        +
       / \
      1   *
         / \
        2   3

The shape itself encodes "multiply before add". To compute the top `+`,
you must first compute its children — and its right child is `2 * 3`. So
the `*` runs first even though it's lower.

**Key rule:** the tree shape is decided by PRECEDENCE, not by reading
order.
- Tighter-binding operator (*) -> sinks LOWER -> computed EARLIER.
- Looser-binding operator (+)   -> rises to TOP -> computed LAST.
- The operator at the top of the tree runs LAST.

Proof that reading order doesn't matter: `3 * 2 + 1` (where * appears
first in the text) STILL puts `+` on top, because + binds looser. Same
shape logic as `1 + 2 * 3`.

Parentheses OVERRIDE precedence: `(1 + 2) * 3` forces the + into a group
that must run first, so + sinks low and * rises to the top:

        *
       / \
      +   3
     / \
    1   2

Order of authority: parentheses beat precedence; precedence beats reading
order; reading order doesn't matter at all.

### Why "Abstract"

The tree KEEPS the essential structure and DROPS surface details that
were only there to help write it as text — parentheses, spaces. In
`(1 + 2) * 3` the parentheses were vital in the text, but the tree
already captures that grouping in its SHAPE, so it doesn't store the
parentheses themselves.

Analogy: a family tree captures relationships (who is whose parent), not
where people stood in a photo. The AST is the family tree of the program.

### Expressions are recursive

An expression is:
- a number, OR
- two expressions joined by an operator (left OP right), OR
- ...

"Expression" appears inside its own definition. That recursion is why
programs can nest to any depth (1 + 2 * 3 - 4 / 5). Building a parser is
one of the best ways to truly understand recursion, because you BUILD the
tree, not just walk one.

### The Rust code: src/parser/ast.rs

Two types:

- `Expr` — an enum of expression shapes:
  - `Number(String)` — a number literal, stored as TEXT (same reason as
    the lexer: don't commit to i64 vs bignum; a later phase interprets it).
  - `Binary { left, op, right }` — a binary operation. `left` and `right`
    are themselves expressions (the recursive case). Uses named fields so
    left/right (both the same type) don't get mixed up.

- `BinaryOp` — a small enum of exactly four operators (Add, Subtract,
  Multiply, Divide). A SEPARATE enum (not reusing TokenKind) so the type
  system guarantees an operator is always one of these four — you can't
  build a Binary with a parenthesis as its operator.

### New Rust concept: Box (for recursive types)

A type cannot directly contain itself. If `Binary` held a plain `Expr` on
each side, the type would need INFINITE size (a + holds two Exprs, each
of which could be a + holding two more... forever). Rust needs every type
to have a known, finite size at compile time.

Fix: `Box<Expr>`. A Box is a POINTER to an Expr stored on the heap. A
pointer has a fixed, known size (just an address), no matter how big the
thing it points to is. So the type is finite, and the tree can still nest
to any depth — each level is just a pointer to the next.

To read the value through a Box, use `*` (dereference): `*left` follows
the pointer to get the Expr.

### Data before algorithm (again)

We defined WHAT the tree is before writing the code that BUILDS it. The
tests construct trees BY HAND (e.g. the 1 + 2 * 3 tree) to prove the data
structures can represent the shapes we want. There is NO parser yet — the
parser (next step) will build these same shapes automatically from tokens.
Building them by hand first means we already know what "correct" looks
like.

### Files
- `src/parser/ast.rs` (new) — Expr, BinaryOp, and by-hand tree tests.
- `src/parser/mod.rs` (new) — exposes the ast module.
- `src/main.rs` (updated) — registered the parser module.

### Status
AST data structures done, 3 tests. Dead-code warnings (Subtract, Divide,
Expr, BinaryOp "never used") are EXPECTED — nothing builds these yet. The
parser will.

---

## 12. The Parser (recursive descent)

### What the parser does

The lexer gave us a flat LIST of tokens. The parser reads that list and
builds the TREE (the AST), getting precedence right automatically. It is
the bridge from "words in a row" to "structured meaning".

We use RECURSIVE DESCENT — the most common hand-written parsing method,
and the most readable: the code ends up mirroring the language's grammar,
one function per rule.

### Step 1: a grammar

Before parsing, we describe precisely what a valid expression is. That
description is a GRAMMAR — rules saying "this thing is made of these
smaller things":

    expression -> term (("+" | "-") term)*
    term       -> factor (("*" | "/") factor)*
    factor     -> NUMBER | "(" expression ")"

Reading the notation:
- `|`  means "or".
- `*` at the end of a line means "repeat zero or more times".
- `factor` is the smallest piece: a NUMBER, or a whole expression inside
  parentheses (the recursive case).
- `term` handles * and /: a factor, then zero-or-more of (*|/) factor.
- `expression` handles + and -: same shape, one level up, built from terms.

### Step 2: the key insight — layering IS precedence

The operators are separated by LEVEL:
- + and - live in `expression` (the TOP level).
- * and / live in `term` (the level BELOW).
- `expression` is built out of `term`s.

Because `expression` CALLS `term`, and `term` runs to COMPLETION before
returning, `term` greedily grabs the entire `2 * 3` before `expression`
ever builds the `+`. So the `*` gets bound tightly and sits LOWER in the
tree.

**Deeper rule -> runs to completion first -> binds tighter.**

We never wrote an "if operator is * then higher priority" rule. Precedence
falls out of the grammar's nesting for free. Want a new operator that
binds tighter than *? Add a new level BELOW factor. Looser than +? Add a
level ABOVE expression. Precedence = which level you live on.

### Step 3: "recursive descent" explained

- DESCENT: the parser descends through levels —
  parse_expression -> parse_term -> parse_factor — loosest to tightest.
- RECURSIVE: parse_factor can call parse_expression again (for a
  parenthesized group), so the whole thing loops back on itself. That is
  what lets parentheses nest to any depth: ((42)).

Analogy: nested Russian dolls sorted by rule. To open the outer doll
(expression) you must first fully open the one inside (term), and inside
that (factor). A factor that is ( ... ) contains a whole new set of dolls.

### The code: src/parser/parser.rs

- One function per grammar rule: parse_expression, parse_term,
  parse_factor. Each body mirrors its grammar line almost word for word.
- Mechanical tools (cursor over the token list):
  - peek()   -> look at the current token without consuming.
  - advance() -> consume the current token, move forward.
  - expect(kind) -> consume only if it matches, else a located error.
- parse() is the entry point: parse one expression, then require Eof
  (nothing left over).

### Left-associativity (a real correctness property)

In parse_expression / parse_term, each loop iteration does:

    left = Binary { left: Box::new(left), op, right };

It wraps the tree built SO FAR as the new node's LEFT child. So
`1 - 2 - 3` builds `((1 - 2) - 3)` — the earliest operation ends up
deepest on the left. That is LEFT-associativity, and it is correct:
1 - 2 - 3 means (1-2)-3 = -4, not 1-(2-3) = 2. Most beginners get this
wrong; our loop shape gets it right by construction.

### Diagnostics beginning

`expect` produces located errors ("expected RightParen, found ... at line
X, column Y"). So `(1 + 2` (missing close paren) fails cleanly instead of
crashing. The messages are basic now, but the location-aware MACHINERY is
in place — the start of the "diagnostics-first" goal.

### Honest note: .clone()

The parser clones a few tokens for simplicity. Cloning has a small cost,
but for a learning compiler on small inputs it is fine and keeps the code
clear. Avoiding clones now would be premature optimization. Revisit only
if benchmarks ever show it matters.

### Files
- src/parser/parser.rs (new) — the parser + 9 tests.
- src/parser/mod.rs (updated) — exposes ast and parser.
- src/main.rs (updated) — now lexes AND parses, printing the tree.

### Status
Full pipeline works: source -> tokens -> AST. Handles + - * /, nested
parentheses, correct precedence and left-associativity, located syntax
errors. 29 passing tests, no warnings. `1 + 2 * (3 - 4)` builds the
correctly-shaped tree automatically.

---

## 13. The Interpreter (tree-walking evaluation)

### What it does

We had a tree (the AST). The evaluator WALKS the tree and computes a
single number. For `1 + 2 * 3` it produces `7`. This is the first time
the whole pipeline runs end to end: source -> tokens -> tree -> RESULT.

The method is called TREE-WALKING because you literally traverse the AST
node by node, computing as you go. It is RECURSIVE, like the parser,
because the tree is recursive.

### Two rules (that's the whole evaluator)

- Number node -> interpret its text as an actual i64 integer.
- Binary node -> evaluate the LEFT child, evaluate the RIGHT child, then
  combine them with the operator.

Rule 2 is recursive: to evaluate a Binary, you first evaluate its
children — which may themselves be Binary nodes — all the way down until
you hit Number leaves. The recursion bottoms out at numbers.

Trace of 1 + 2 * 3 (tree: + on top, 2*3 as its right child):
1. Evaluate top +. Need left and right first.
2. Left = Number("1") -> 1.
3. Right = the * node. Evaluate it: 2 * 3 = 6.
4. Back at +: 1 + 6 = 7.

Analogy: totalling a bill. To get the grand total (the top +) you first
total each section (the * subtree). You work from innermost sub-totals
outward — leaves to root.

### Children-first gives precedence for free

The evaluator knows NOTHING about which operator binds tighter. It just
follows one dumb rule: evaluate my children before I combine them.

Because the parser already put the tighter-binding operator LOWER in the
tree (as a child), "children first" computes it earlier — automatically.
Precedence was DECIDED by the parser (in the tree shape) and is merely
OBEYED by the evaluator.

Division of labour worth remembering:
- Precedence is a PARSING concern, decided once, in the tree's shape.
- Evaluation is dumb on purpose — walk children-first, the shape does
  the rest.
- Add a new operator with new precedence -> change the GRAMMAR; the
  evaluator needs ZERO changes.

### The deferred i64 decision finally lands here

Way back, we stored integers as text (String) so the lexer and parser
would not commit to a number representation. The EVALUATOR is the phase
that owns that decision, because it is the phase that actually does
arithmetic.

`text.parse::<i64>()` turns "42" into the i64 value 42. The `::<i64>`
literally names our representation choice. If we ever switch to bignum,
THIS ONE LINE changes; nothing else in the codebase does. This is the
"defer the decision to the phase that owns it" principle paying off
exactly as planned.

### Syntax error vs runtime error (important distinction)

- SYNTAX error: a problem with the FORM of the code. Caught by the
  parser, before anything runs, just by looking at how tokens are
  arranged. Example: `(1 + 2` (missing close paren) — malformed.
- RUNTIME error: a problem that only appears WHILE executing. The code is
  shaped correctly, but doing what it says hits an impossible operation.
  Example: `10 / 0` — a perfectly valid tree, but you cannot divide by
  zero.

Parsing asks "is this valid code?"; evaluation asks "does running this
valid code work?" That is why `eval` returns a Result: some well-formed
trees still cannot be computed.

### Other notes

- Integer division truncates: 7 / 2 = 3 (not 3.5), because i64 division
  discards the remainder. This is a deliberate language decision, proven
  by a test. Floats later will divide differently.
- Division by zero is checked explicitly and returns a clean error
  instead of crashing (Rust would otherwise panic).
- `eval` is a free function (no state) for now. When variables arrive
  (let x = 5), we'll add an ENVIRONMENT to remember values, and eval will
  take that as a parameter. We add state exactly when it's needed, not
  before.
- The `?` operator propagates a child's error straight to the top, so an
  error anywhere in the tree (e.g. 1 + 10/0) surfaces cleanly.

### Files
- src/interpreter/eval.rs (new) — the evaluator + 9 tests.
- src/interpreter/mod.rs (new) — exposes eval.
- src/main.rs (updated) — full pipeline; prints the computed Result.

### Status
Rynix computes. Full pipeline source -> tokens -> AST -> result, with
correct precedence/associativity, integer semantics, division-by-zero
handling. 38 passing tests, no warnings.

---

## 14. Unary minus (prefix operators)

### The problem

Rynix couldn't handle `-5`. Our grammar only knew `-` as a BINARY
operator — something BETWEEN two values (`8 - 3`). But in `-5`, the `-`
sits IN FRONT OF one value. Different shape, no rule for it.

### Binary vs unary operators

- BINARY (infix): between two operands. `a + b`, `a - b`. Needs a left
  AND a right side.
- UNARY (prefix): in front of one operand. `-5`, `-x`, `-(a + b)`. Needs
  only one thing, on its right.

The `-` character now does DOUBLE DUTY: binary in `8 - 3` (subtraction),
unary in `-5` (negation). Same symbol, two roles.

Analogy: the word "left" — "I LEFT the room" (verb) vs "turn LEFT"
(direction). Same word, role decided by WHERE it appears.

### Position decides the role

- A `-` that appears AFTER a complete value -> binary subtraction.
- A `-` that appears WHERE A VALUE IS EXPECTED (start of expression,
  after `(`, after another operator) -> unary negation.

Example `10 - -3`: the first `-` comes after `10` (a complete value) ->
binary. The second appears where a new value is expected -> unary. Result:
10 - (-3) = 13. The parser never "figures out which minus is which" — the
grammar structure routes each one to the right function based on where the
parser is.

### Where unary fits in the grammar

Unary minus binds TIGHTER than * and /: `-2 + 3` is `(-2) + 3 = 1`, not
`-(2 + 3) = -5`. By the "deeper rule = tighter binding" rule, unary sits
BELOW `term`, above `factor`:

    expression -> term (("+" | "-") term)*
    term       -> unary (("*" | "/") unary)*
    unary      -> "-" unary | factor          <- NEW
    factor     -> NUMBER | "(" expression ")"

`term` now calls `unary` instead of `factor`. Because `term` calls
`unary` and `unary` finishes first, negation is fully parsed before * or
/ is applied -> binds tighter.

### The recursion in `unary`

    unary -> "-" unary | factor

`unary` refers to ITSELF. That is what lets `--5` (and `---5`) work: a `-`
followed by a unary, which is another `-` followed by a unary, until it
bottoms out at a factor. A non-recursive rule (`"-" factor | factor`)
would only allow ONE leading minus. `--5` = -(-5) = 5.

The `| factor` alternative is the "no leading minus" path — plain numbers
flow straight through untouched.

### Why the change was small (localized)

Because the parser is one-function-per-rule, adding a precedence level
meant: add ONE function (`parse_unary`) and change ONE word in
`parse_term` (call `parse_unary` instead of `parse_factor`).
`parse_expression` and `parse_factor` were untouched. This is the payoff
of the layered grammar: precedence changes are contained, not a rewrite.

### The evaluator

New AST node `Unary { op, operand }` and `UnaryOp::Negate`. Evaluation:
evaluate the operand (children-first, same principle), then apply the
operator (`Negate` -> `-value`). Three lines. It's a `match` (not an `if`)
on the operator so that adding future unary operators forces us to handle
them.

### Files
- src/parser/ast.rs — added Unary variant + UnaryOp enum.
- src/parser/parser.rs — added parse_unary; term now calls it.
- src/interpreter/eval.rs — added the Negate rule.
- src/main.rs — demo with negation.

### Status
Unary minus works: -5, -(3+2), --5, correct precedence (-2 + 3 = 1,
-2 * 3 = -6), mixed binary/unary (10 - -3 = 13). 49 passing tests.

---

## 15. Variables — statements and the environment

This is the step where Rynix stopped being a calculator (one expression,
one value) and became a real language: a PROGRAM is a sequence of
statements that share memory.

### Statements vs expressions

- EXPRESSION: produces a value. `y * 10`, `x + 2`. You can ask "what does
  it equal?"
- STATEMENT: does an ACTION, not necessarily a value. `let x = 5` creates
  a binding. Asking "what does `let x = 5` equal?" doesn't make sense.

Analogy: a recipe. "2 cups flour + 1 cup sugar" is an EXPRESSION (a
quantity). "Preheat the oven to 180C" is a STATEMENT (an action that
changes state). A program, like a recipe, is a SEQUENCE of statements,
some of which contain expressions.

We keep Stmt and Expr as SEPARATE Rust types, so the type system enforces
the distinction — you can't use a statement where a value is expected.

### The new grammar (a top layer above expressions)

    program              -> statement*
    statement            -> let_statement | expression_statement
    let_statement        -> "let" IDENTIFIER "=" expression
    expression_statement -> expression

A program is zero-or-more statements. A statement is a `let` or a bare
expression. Statements sit ABOVE expressions and CONTAIN them.

### The environment (memory)

When you write `let x = 5`, the evaluator must REMEMBER that x is 5 so a
later statement can use it. That memory is the ENVIRONMENT — a map from
names to values: HashMap<String, i64>.

    { "x" -> 5, "y" -> 7 }

Two operations:
- DEFINE: `env.insert(name, value)` — `let x = 5` stores x -> 5. Because
  insert overwrites, re-declaring (`let x = 10`) just changes x. That's
  our chosen "let defines-or-overwrites" behaviour.
- LOOK UP: `env.get(name)` — evaluating the expression `x` reads its
  value. If the name isn't there -> "undefined variable" error.

### Why the evaluator was stateless before

Three sessions ago, `eval` was a plain function with no state, and we said
"add state when it's needed, not before." THIS is that moment. Before
variables, there was nothing to remember. Now `eval` takes the
environment as a parameter. We didn't build it speculatively — we added it
exactly when the feature that needs it arrived.

### Three levels: run / exec / eval

Mirrors the grammar's layers (program -> statement -> expression):
- run(program)   -> makes one environment, executes each statement in
                    order, threading the SAME env through all of them so
                    later statements see earlier variables. Returns the
                    last expression's value.
- exec(stmt)     -> runs one statement. `let` defines (no value);
                    a bare expression is evaluated and its value returned.
- eval(expr)     -> evaluates one expression, using the env to look up
                    variables.

The SHARED environment threaded through every statement is what makes a
program more than a list of independent expressions — it's the memory
connecting them.

### Rust detail: &mut env vs &env

- exec takes `&mut Env` — a statement (let) can CHANGE the environment.
- eval takes `&Env` — an expression only READS variables, never defines
  them.
The types document who is allowed to modify memory: statements can,
expressions can't. A real language rule enforced by Rust's borrow system.

### The lexer needed NO change

We already tokenized `let`, identifiers, and `=` (built in early). That
foresight paid off — this whole step touched only the AST, parser, and
evaluator.

### Files
- src/parser/ast.rs — added Expr::Identifier, the Stmt type (Let,
  Expression), and Program (= Vec<Stmt>).
- src/parser/parser.rs — parse_program/statement/let_statement; factor
  now accepts an identifier.
- src/interpreter/eval.rs — the environment (HashMap) + run/exec/eval.
- src/main.rs — runs a whole program, prints the final value.

### Status
Multi-statement programs run. Variables are defined, remembered across
statements, looked up, and overwritten by re-let. Undefined variables
error cleanly. `let x = 5; let y = x + 2; y * 10` -> 70. 58 passing tests.

---

## 16. Assignment — declaration vs reassignment

We already had `let` (which overwrote on re-declare). Now we add proper
bare assignment: `x = 10` reassigns an EXISTING variable, and assigning to
one that was never declared is an ERROR. This cleanly separates two ideas:

- `let x = 5` — DECLARE: create a new variable.
- `x = 10`    — REASSIGN: change an existing one.
- `x = 10` with no prior `let x` -> error ("cannot assign to undefined
  variable").

Reading `let x` you know a variable is being CREATED; reading `x =` you
know an existing one is being CHANGED. The syntax communicates intent.

### The wrinkle: `=` and identifiers do double duty

The `=` token appears in BOTH `let x = 5` and `x = 10`. And an identifier
at the START of a statement is ambiguous:
- `x = 10`  -> assignment
- `x + 2`   -> expression statement (x used as a value)
- `x`       -> expression statement (bare)

### One-token lookahead resolves it

When the parser sees an identifier starting a statement, it PEEKS at the
NEXT token:
- identifier followed by `=`  -> assignment
- identifier followed by anything else -> expression statement

This needs `peek_next` (look one token past current) — the parser-level
version of the lexer's two-char lookahead for comments.

### Why `let` is NOT ambiguous but an identifier IS

`let` is a DEDICATED keyword — it can only begin a let-statement. Seeing
`let` IS the decision. An identifier is OVERLOADED — it can begin an
assignment OR an expression — so the identifier alone isn't enough; the
parser must look one token ahead.

Dedicated keyword vs overloaded token is a useful lens: a dedicated token
decides the rule instantly; an overloaded one needs lookahead.

Analogy: a sentence starting with a name. "Sam runs fast" (Sam = subject,
a value) vs "Sam, come here" (Sam = addressed, an action). You don't know
which until the NEXT word (verb vs comma). The parser peeks the same way.

### The grammar

    statement -> let_statement | assignment | expression_statement
    let_statement -> "let" IDENTIFIER "=" expression
    assignment    -> IDENTIFIER "=" expression
    expression_statement -> expression

`assignment` and `expression_statement` both start with IDENTIFIER — the
lookahead is what tells them apart.

### The evaluator: same insert, one extra check

Both `Let` and `Assign` ultimately call `env.insert(name, value)`. The
difference is a guard BEFORE it:

- `Let`    -> insert unconditionally (create or overwrite).
- `Assign` -> FIRST check `env.contains_key(name)`. If absent, error. Only
  if present, insert.

That single existence check is the entire difference between declaration
and reassignment. `let` may create; `=` may only change what already
exists.

### Subtle: `x = x + 1` uses the current value

The right-hand side is evaluated FIRST (with x's current value), THEN
stored back. `x = x + 1` when x is 5: evaluate `x + 1` = 6, then insert 6.
Order in `exec` matters: eval the value, then update.

### Files
- src/parser/ast.rs — added Stmt::Assign.
- src/parser/parser.rs — added peek_next + lookahead in parse_statement;
  parse_assignment.
- src/interpreter/eval.rs — Assign rule with the existence check.
- src/main.rs — demo reassignment.

### Gotcha I hit
Editing 4 files at once, I missed saving ast.rs. Rust gave 5 errors, all
"Assign not found", all pointing at ast.rs. Lesson: many errors pointing
at ONE definition site = that file wasn't updated. Read errors literally.

### Status
Mutability complete: let declares, = reassigns (errors if undefined),
assignment uses current values. `let x = 5; x = x + 10; x * 2` -> 30.
52 passing tests.
---

## 17. Booleans and the value type (B1)

Until now, every value in Rynix was an integer. The evaluator returned
`i64` — a number was the ONLY kind of thing a program could produce. B1
gives the language a SECOND kind of value: booleans (`true` / `false`).

### Why this changes the evaluator's return type

If a value can be an integer OR a boolean, the evaluator can no longer
return a bare `i64`. It has to return something that is "either an int or
a bool". That is a new enum:

    pub enum Value {
        Int(i64),
        Bool(bool),
    }

So `eval` now returns `Result<Value, String>` instead of
`Result<i64, String>`, and the environment is now
`HashMap<String, Value>` (variables can hold booleans too: `let b = true`).

Analogy: before, the evaluator handed back a number card every time. Now
it hands back a sealed box containing EITHER a number card OR a
true/false card. Whoever receives it must check which kind is inside
before using it.

### A new category of error: type mismatch

Once a value can be two things, you can write `1 + true` — add an integer
and a boolean. The parser accepts it (it is structurally fine), but it is
nonsense to run. This is a NEW kind of error:

- syntax error  = malformed code (caught by the parser)    e.g. `(1 + 2`
- runtime error = well-formed but impossible               e.g. `10 / 0`
- TYPE error    = well-formed but the wrong kind of value  e.g. `1 + true`

### Strict, not Python-style (a design decision)

We chose that booleans NEVER act as numbers. `1 + true` is an error, not
`2`. This is unlike:
- C-style, where `true`/`false` are literally `1`/`0`.
- Python-style, where `bool` secretly behaves as an int (`True + 1 == 2`).

Strict fits Rynix's "safety-flavoured" philosophy: it catches mistakes
instead of silently computing something surprising. It also sets up
cleaner `if`/`while` later (a condition must be an actual boolean).

### How strictness is enforced: the `as_int` helper

    fn as_int(value: Value) -> Result<i64, String> {
        match value {
            Value::Int(n) => Ok(n),
            Value::Bool(_) => Err("expected a number, found a boolean".to_string()),
        }
    }

Arithmetic (and unary minus) run each operand through `as_int`. If it is
an integer, we get the number; if it is a boolean, we get a type error.
So all the "booleans can't do arithmetic" rules live in ONE small place.

### Printing values: Display

A small `impl fmt::Display for Value` lets a value print as `15` or
`true` (instead of `Int(15)` / `Bool(true)`) when a program prints its
result.

### Files
- src/parser/ast.rs       — added Expr::Bool(bool).
- src/parser/parser.rs    — parse_factor turns the `true`/`false` tokens
                            (already produced by the lexer) into Expr::Bool.
- src/interpreter/eval.rs — the Value enum, Display, as_int, and the
                            refactor so eval/run/env all use Value.
- src/main.rs             — prints a Value (which can now be a boolean).

### Status
Rynix has two value types (int, bool) with strict type checking.
`let ready = true` works; `1 + true` is a clean type error. 63 passing
tests. Next: comparison operators (`<`, `==`, ...) that TAKE integers and
PRODUCE booleans — the groundwork for `if`/`while`.

---

## 18. Comparison operators (B2)

B1 made booleans EXIST (true / false literals). B2 adds the operators that
PRODUCE booleans by comparing integers: `<`, `<=`, `>`, `>=`, `==`, `!=`.
Now `3 < 5` evaluates to `true`. Together, B1 + B2 are the groundwork for
`if` / `while` (a condition is a boolean, and a comparison is how you make
one).

### Lexer: two-character operators

`<` and `>` are single characters, but `<=`, `>=`, `==`, `!=` are TWO. So
the lexer must look one character ahead. The helper:

    fn match_char(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) { self.advance(); true }
        else { false }
    }

`read_operator` reads the first char, then asks `match_char('=')`:
- `<` -> LessEqual if `=` follows, else Less
- `>` -> GreaterEqual / Greater
- `=` -> EqualEqual (==) / Equals (= assignment, which we already had)
- `!` -> BangEqual (!=); a lone `!` is a lex error for now

This is why `=` moved OUT of single_char_token: it is no longer always one
character wide.

### Parser: a new precedence level

Comparisons bind LOOSER than + and -. By the rule "looser = higher in the
grammar = built last", the comparison level sits ABOVE the arithmetic one:

    expression -> comparison
    comparison -> additive (COMPARE_OP additive)*
    additive   -> term (("+" | "-") term)*
    term       -> unary (("*" | "/") unary)*

So `1 + 2 < 3` parses as `(1 + 2) < 3`: each side of the `<` is a full
`additive`, so the arithmetic finishes first, THEN the comparison joins
the two results. (The old parse_expression body that did +/- is now
parse_additive; parse_expression just delegates to parse_comparison.)

### Evaluator: comparisons produce Value::Bool

This is where B1 and B2 meet. Comparison operands go through the same
strict `as_int` from B1, but the RESULT is a boolean:

    BinaryOp::Less  => Ok(Value::Bool(l < r)),
    BinaryOp::Equal => Ok(Value::Bool(l == r)),
    ... (<=, >, >=, !=)

Two things fall out for free from strict typing:
- `true < 5` is a type error (a boolean can't be compared as a number).
- `1 < 2 < 3` is ALSO a type error: it parses as `(1 < 2) < 3` = `true < 3`,
  and feeding a boolean into `<` fails. Many languages mishandle chained
  comparisons; Rynix catches it.

### Design choice: == and != on integers only (for now)

All six comparisons take two integers and produce a bool — uniform. `3 == 3`
works; `true == false` is a type error for now. Boolean equality is a small,
clean add-on for later.

### Files
- src/lexer/token.rs      — six new operator token kinds.
- src/lexer/lexer.rs      — match_char + read_operator (two-char lookahead);
                            `=` removed from single_char_token.
- src/parser/ast.rs       — six comparison variants on BinaryOp.
- src/parser/parser.rs    — parse_comparison level; parse_additive (renamed).
- src/interpreter/eval.rs — six comparison arms producing Value::Bool.
- src/main.rs             — demo: `x > y + 5`.

### Status
Rynix computes booleans from integer comparisons. `10 > 3` -> true;
`1 + 2 < 3` -> false; `true < 5` and `1 < 2 < 3` are clean type errors.
82 passing tests. Next: either a `print` statement, or `if`/`while` control
flow now that conditions (booleans) exist.

---

## 19. Control flow: if / else

Until now, EVERY statement ran, top to bottom, always. Control flow breaks
that: a block of statements runs only if a condition holds.

### The new idea: a block

A block is a group of statements treated as one unit, written `{ ... }`.
So far the only "block" was the whole program; now blocks nest inside
statements. The then-branch and else-branch of an `if` are each a block.
In the AST:

    If {
        condition: Expr,
        then_block: Vec<Stmt>,
        else_block: Option<Vec<Stmt>>,
    }

### The condition must be a boolean (B1 + B2 pay off)

`if x < 10 { ... }` works because `x < 10` produces a Bool. And strict
typing means `if 5 { ... }` is a clean TYPE ERROR — the condition isn't a
boolean. A new helper enforces it:

    fn as_bool(value: Value) -> Result<bool, String> {
        match value {
            Value::Bool(b) => Ok(b),
            Value::Int(_) => Err("expected a boolean, found a number".to_string()),
        }
    }

This is exactly why booleans and comparisons were built FIRST.

### `else if` is just a nested if

The grammar: `if expr block ("else" (if | block))?`. When the parser sees
`else` followed by `if`, it parses another whole if-statement as the else
branch. So `else if y { }` needs no new machinery — it falls out of the
recursion. `if` itself is a STATEMENT (it does something; it has no value).

### Flat scope (for now)

Running a block = running its statements in the CALLER's environment. We
refactored this into one shared `exec_block`, and `run` now just calls it
on the whole program. Because a block shares the environment, a variable
set inside an `if` stays visible afterwards — "flat scope". Proper block
scope (a variable vanishing when its block ends) is a deliberate later
step; it needs the environment to become nested.

### Files
- src/lexer/token.rs, src/lexer/lexer.rs — `{` and `}` tokens.
- src/parser/ast.rs — the If statement node.
- src/parser/parser.rs — parse_if_statement + parse_block (else-if too).
- src/interpreter/eval.rs — as_bool; exec_block; the If execution rule.

---

## 20. Control flow: while loops

`while` reuses everything `if` just built — the same boolean condition and
the same block. The only difference: run the block REPEATEDLY while the
condition stays true, instead of once.

The whole evaluator addition:

    Stmt::While { condition, body } => {
        while as_bool(eval(condition, env)?)? {
            exec_block(body, env)?;
        }
        Ok(None)
    }

The condition is RE-EVALUATED every pass (that's what makes it a loop). It
is strict (`while 1 { }` is a type error). And because the body runs in the
shared environment, a counter you mutate inside (`i = i + 1`) is what
eventually makes the condition false and ends the loop — forget it and you
get an infinite loop.

The lexer needed NO change: `while` was already a reserved keyword from the
start.

### Milestone: Turing-complete

With conditionals + loops + mutable state, Rynix can in principle compute
anything any language can. Everything from here (print, functions, data
types) is about expressiveness and ergonomics, not fundamental capability.

### Files
- src/parser/ast.rs — the While node.
- src/parser/parser.rs — parse_while_statement.
- src/interpreter/eval.rs — the While execution rule.

---

## 21. print — output

Until print, a loop did its work INVISIBLY (you only saw the final value).
`print` lets you watch it. `print` is a new keyword; `print <expression>`
is the statement (so both `print x` and `print(x)` work, the latter being
print of a parenthesized expression). The cost: `print` can no longer be a
variable name.

### Design choice: collect output, don't println! directly

The lazy way is to call Rust's `println!` inside the evaluator. We DON'T.
Instead the evaluator collects printed lines into a buffer that `run`
returns:

    pub struct Output {
        pub printed: Vec<String>,
        pub value: Option<Value>,
    }

The Print rule just records text:

    Stmt::Print(expr) => {
        let v = eval(expr, env)?;
        printed.push(format!("{}", v));
        Ok(None)
    }

Two reasons this is worth the small extra plumbing:
1. It makes output TESTABLE — a test can assert a program prints `1\n2\n3`.
2. It separates COMPUTING from WHERE OUTPUT GOES. The same program could
   later print to a file, a REPL, or a web page without touching the
   evaluator. Output as returned DATA, not a hard-wired side effect.

`main` walks `out.printed` and prints each line, then the final value (if
any). `print` is a statement, so it produces no value of its own.

### Files
- src/lexer/token.rs, src/lexer/lexer.rs — the `print` keyword.
- src/parser/ast.rs — the Print node.
- src/parser/parser.rs — parse_print_statement.
- src/interpreter/eval.rs — the Output struct; printed buffer threaded
  through exec/exec_block; the Print rule.

### Status
Rynix branches, loops, and prints. A loop can show each step:
`let i = 1; while i <= 3 { print i * i; i = i + 1 }` -> 1, 4, 9.
112 passing tests.

---

## 22. Block scoping

Earlier, `if`/`while` blocks used FLAT scope: one shared map, so a `let`
inside a block leaked out. Block scoping fixes that by making the
environment a STACK of scopes.

### The scope stack

    pub struct Env {
        scopes: Vec<HashMap<String, Value>>,
    }

- Entering a block pushes a new empty scope; leaving pops it.
- `let x = 5` (define) writes to the INNERMOST scope only. When the block
  ends and its scope is popped, that x is gone.
- Looking up `x` (get) searches innermost -> outermost, so an inner x
  SHADOWS an outer one.
- `x = 10` (assign) also searches outward and updates x WHERE IT ALREADY
  LIVES; error if it lives nowhere.

Key distinction: `let` creates in the current scope (local); `=` finds and
updates an existing variable (can reach outward). So inner blocks can use
and modify outer state without polluting it:

    let x = 1
    if true {
        let y = 2     ~ local; gone after the block ~
        x = 99        ~ reaches out; changes the outer x ~
    }
    x   ~ 99 ~
    y   ~ error: undefined ~

### Popping the scope even on error

    fn exec_scoped_block(statements, env, printed) -> Result<...> {
        env.push_scope();
        let result = exec_block(statements, env, printed);
        env.pop_scope();
        result
    }

Note it captures the result, pops, THEN returns — rather than using `?`,
which would exit early and leak a dangling scope whenever a statement
inside errored. The `if`/`while` bodies call this; the top-level program
runs directly in the one global scope. A `while` body gets a FRESH scope
each iteration, so loop-body locals reset every pass.

### Files
- src/interpreter/eval.rs — Env became a scope stack (define/get/assign +
  push/pop); exec_scoped_block; if/while bodies now scoped.

### Status
Variables are block-scoped: `let` inside a block is local and shadows; `=`
reaches outward. 115 passing tests. This is also the exact machinery
functions will use — a call runs the body in a fresh scope with the
parameters pre-defined.

---

## 23. Functions

Functions are the big expressiveness leap: named, reusable code with
parameters, a return value, and RECURSION. They reuse the scope stack from
block scoping — a call runs the body in a fresh scope with the parameters
pre-defined.

    fn add(a, b) {
        return a + b
    }
    print add(2, 3)    ~ 5 ~

Three new AST pieces: a Function statement (definition), a Return statement,
and a Call EXPRESSION (a call produces a value, so an identifier followed by
`(` at the factor level is a call). One new token: the comma `,`.

### The `return` signal (Flow)

A `return` can sit deep inside nested ifs and loops but must jump straight
out of the function. So running a statement now reports how control flows:

    enum Flow {
        Normal(Option<Value>),   // fell through; optional expression value
        Return(Value),           // a return fired -> unwind
    }

exec_block stops and propagates the moment it sees Flow::Return; if/while
pass it through; the CALL catches it and turns it into the call's value. A
function that falls off the end without a return yields 0 (our chosen
default — Rynix has no unit/null type).

### Call scoping: globals + params, not caller locals

A function must see the GLOBAL scope and its own parameters, NOT the caller's
locals (that would be dynamic scoping, usually a bug). Since scopes are a
stack, a call sets aside the caller's locals (keeping the global scope) and
pushes a fresh parameter scope:

    fn enter_call(&mut self) -> Vec<HashMap<String, Value>> {
        let caller_locals = self.scopes.split_off(1); // keep scopes[0] = global
        self.scopes.push(HashMap::new());             // parameter scope
        caller_locals
    }

...and restores the caller's scopes afterward. This also makes RECURSION
correct for free: each nested call saves and restores its own frame, so
every fact(n) has its own n.

### Hoisting + a registry

Functions live in a registry (name -> definition) kept separate from
variables. Before running, `run` scans the top level and registers every
`fn`, so a call may appear before the definition and mutual recursion works.
Functions are "named" (not first-class values you can pass around) — that is
a later upgrade.

### Files
- src/lexer/token.rs, src/lexer/lexer.rs — the comma token.
- src/parser/ast.rs — Call expression; Function and Return statements.
- src/parser/parser.rs — parse_function / parse_return / parse_call; a factor
  identifier followed by `(` becomes a call.
- src/interpreter/eval.rs — a FuncDef registry inside Env; the Flow signal;
  enter_call / leave_call; hoisting in run; the Call rule.

### Status
Rynix has functions and recursion. `fn fact(n) { if n <= 1 { return 1 }
return n * fact(n - 1) }` computes factorials. 131 passing tests. Rynix is
now a complete little programming language.

---

## 24. Running .ryx files (a real CLI)

Until now, the program Rynix ran was HARDCODED in main.rs — to change it you
edited Rust and recompiled. Now main.rs is a command-line runner: it takes a
path to a `.ryx` file, reads it, and runs it through the same lexer, parser,
and interpreter.

    cargo run -- examples/fib.ryx

(The `--` tells Cargo to pass `examples/fib.ryx` to OUR program, not to Cargo.)

### What a file extension really is

`.ryx` is not "official" or registered anywhere. A file extension is just a
naming CONVENTION — the characters after the last dot. The runner reads the
file's bytes and never looks at its name, so hello.ryx, hello.txt and
hello.banana would all run identically. `.ryx` is "the Rynix extension" only
because we say so (in the docs and our habits). Extensions matter for humans
(recognising the file), editors (syntax highlighting) and the OS (double-click
to open) — none of which the runner needs.

### The runner, in main.rs

- Read the args with `std::env::args()`. Expect exactly one (the file path);
  otherwise print a usage line and exit non-zero.
- Read the file with `std::fs::read_to_string(path)`; a read error exits cleanly.
- Lex -> parse -> run; print whatever the program printed.

### stdout vs stderr, and exit codes

Program OUTPUT goes to stdout (`println!`); ERRORS go to stderr (`eprintln!`)
and the process exits non-zero (`std::process::exit(1)`). This is the standard
Unix convention — it lets you pipe a program's real output somewhere while
still seeing errors, and it is how rustc / python / etc. behave. It makes
Rynix feel like a real tool.

### A semantic cleanup

main.rs used to echo the last expression's value as `Result: ...` — a scaffold
from before `print` existed. The file runner drops it: a script communicates
ONLY through `print`. (The value is still in run()'s Output; the runner just
ignores it. All 131 tests, which check run() directly, are unaffected.)

### The examples corpus

examples/factorial.ryx, examples/fib.ryx, examples/sum.ryx — real `.ryx`
programs you can run and read, and a nice demo surface for the repo.

### Files
- src/main.rs — the CLI (env::args, fs::read_to_string, run_source).
- examples/*.ryx — starter programs. No lexer/parser/eval changes.

### Status
Rynix runs `.ryx` files from the command line. It is no longer hardcoded — you
write a program in a text editor and run it. 131 tests (interpreter unchanged).
The runner itself is thin glue with no automated test; the examples are manual
smoke tests. End-to-end testing of whole `.ryx` programs would need a small
lib+bin crate split — a clean later improvement.

---

## 25. Strings (a third value type)

Until now a Rynix value was a number or a boolean. Strings add a third type,
and that one addition forces the most interesting change we have made to the
evaluator so far.

### The problem strings expose

The binary-operator evaluator used to COERCE both operands to i64 before it
even looked at the operator:

    let l = as_int(eval(left)?)?;   // both sides forced to a number FIRST
    let r = as_int(eval(right)?)?;
    match op { BinaryOp::Add => l + r, ... }

That is why `true == false` was a type error: the booleans were rejected by
as_int before `==` ran. Strings cannot survive that either -- `"a"` is not an
integer. So the fix is structural: evaluate both operands to VALUES, then
dispatch on the operator TOGETHER WITH the operand types.

    let l = eval(left)?;            // keep them as Values
    let r = eval(right)?;
    match (op, l, r) {
        (Add, Int(a), Int(b)) => Int(a + b),
        (Add, Str(a), Str(b)) => Str(a + b),   // same operator, different meaning
        ...
        (op, a, b) => Err("operator ... cannot be applied to ... and ..."),
    }

This is operator overloading in its simplest honest form: `+` means "add
numbers" or "join strings" depending on what it is given. The operator decides
which types it accepts, instead of the types being thrown away up front.

### Strict about mixed types

`"count: " + 5` is a TYPE ERROR, not an auto-conversion. This matches Rynix's
whole stance -- it never silently converts between int and bool either, so it
should not quietly stringify a number. The inconvenience points at a real
future feature (a `str(n)` builtin) rather than papering over the gap. The
error names the types: "operator + cannot be applied to string and number".

### Escapes are a LEXER job

A string literal is read by the lexer, which resolves escapes as it goes:
`\n` becomes a real newline, `\t` a tab, `\"` a quote, `\\` a backslash. The
token carries the DECODED characters, so the parser and evaluator never think
about backslashes. A raw newline or end-of-input before the closing quote is
an "unterminated string" error; an unknown escape like `\q` is rejected rather
than passed through silently.

### String comparisons

`==` and `!=` compare strings for equality; `< <= > >=` compare them
lexicographically -- character code by character code -- so "Apple" < "banana"
because 'A' (65) comes before 'b' (98). Equality still requires BOTH sides to
be the same type: comparing a string to a number is a type error.

### A gift from the type system

Adding `Value::Str` instantly broke two test helpers whose `match` on Value
only handled Int and Bool -- the compiler refused to build until a Str arm was
added to each. That is the point of exhaustive matching: introduce a new kind
of value and the compiler walks you to every place that must now reckon with
it. Nothing is silently forgotten.

### Files
- src/lexer/token.rs -- a Str(String) token kind (decoded contents).
- src/lexer/lexer.rs -- read_string: scan "...", resolve escapes, error on
  unterminated / unknown escape.
- src/parser/ast.rs, src/parser/parser.rs -- a Str expression node, parsed in
  the factor rule.
- src/interpreter/eval.rs -- a Str value; Display / as_int / as_bool arms; the
  (op, l, r) dispatch; type_name / op_symbol helpers for error messages.

### Status
Strings work end to end: literals, concatenation, comparison, escapes, and
passing them through variables and functions. 139 passing tests (8 new).
`.ryx` programs can now print labels, not just numbers.

---

## 26. str() -- the first builtin function

Everything you could call in Rynix so far was a user-defined `fn`, written in
Rynix and stored in the function registry. `str()` is the first BUILTIN: a
function the language provides, implemented in Rust, that you cannot write in
Rynix itself (there is no way to turn a number into its digit characters using
only Rynix's current operators).

### Builtins are an evaluator-only concern

The important realization: the GRAMMAR already supports calling a builtin. The
parser turns `str(5)` into the same `Expr::Call { name: "str", args: [5] }` it
would build for any call -- it has no idea whether `str` is user-defined or
built in. So this feature touches NO lexer, token, AST, or parser code. The
whole thing is one guard at the top of the evaluator's Call arm:

    Expr::Call { name, args } => {
        if name.as_str() == "str" {          // builtin, checked FIRST
            // arity check, then:
            let value = eval(&args[0], env)?;
            return Ok(Value::Str(format!("{}", value)));
        }
        // ... otherwise the existing user-function path, unchanged ...
    }

A builtin is purely an evaluation-time idea: the front end already knows how to
call things; the evaluator just recognizes one name as special.

### Display does the conversion

`str` accepts ANY value and returns its text, because `Value` already has a
Display impl (written for `print`, extended for strings). So
`format!("{}", value)` is the entire conversion -- `str(5)` -> "5",
`str(true)` -> "true", `str("hi")` -> "hi". That is the payoff of having put
"how a value renders" in one place: every new consumer of it (print, then
strings, now str) reuses the same arms.

### Why str() exists

We deliberately made `"n = " + 5` a type error when we added strings (strict,
no silent coercion). `str()` is the honest escape hatch: an EXPLICIT
conversion. `"n = " + str(n)` now works, and the strictness still stands --
nothing converts unless you ask.

### Details
- Arity: exactly one argument, else "str expects 1 argument, got N".
- Builtins are checked before user functions, so `str` is effectively a
  reserved name (a user `fn str` would be shadowed). A minor, documented limit.

### Files
- src/interpreter/eval.rs -- the builtin guard in the Call arm, plus tests.
  No other file changed.

### Status
`str()` works for numbers, booleans, and strings, and makes number-in-text
output natural. 144 passing tests (5 new).

---

## 27. First-class functions

A value is FIRST-CLASS if you can do with it everything you can do with any
other value: store it in a variable, pass it as an argument, return it. Numbers
and strings were already first-class. Functions were not -- you could define
`fib` and call `fib(10)`, but `let f = fib` failed. Now functions are values
too.

### The blocker: two namespaces

Rynix kept variables and functions in SEPARATE worlds. Variables live in the
scope stack (`env.get`); functions live in a separate registry
(`env.get_function`). So the name `fib` existed only in the registry, and
`let f = fib` looked `fib` up as a VARIABLE, didn't find one, and errored. To
be first-class, a function has to be able to live in the variable world -- it
has to be a `Value`.

### A function as a value (the name-handle)

We added `Value::Function(String)`: a function value is just the NAME of its
entry in the registry. Calling it means "look this name up in the registry and
invoke." This is the simplest representation that fits reality right now: every
function is a named, top-level registry entry, so a handle is enough. (When we
later add anonymous functions / lambdas, this will have to grow to carry the
actual definition -- a deliberate trade of simplicity-now for later work.)

### Two small evaluator changes

1. A bare name falls back to the registry. In the Identifier arm: if the name
   is not a variable but IS a registry function, it evaluates to
   `Value::Function(name)`. That one `else if` is what makes `let f = fib` work.

2. The call path resolves its target instead of always hitting the registry:

       let target = match env.get(name) {
           Some(Value::Function(target)) => target,           // a var holding a fn
           Some(_) => return Err("'...' is not a function"),  // a var holding a non-fn
           None => name.clone(),                              // not a var -> registry
       };

   This is what lets `f(x)` work when `f` is a variable or a PARAMETER holding a
   function -- which is exactly how a higher-order function calls the function
   passed to it.

### What this gives you

    fn square(n) { return n * n }
    fn apply(f, x) { return f(x) }
    print apply(square, 9)    ~ 81 ~

Store, pass, return, call. Note the precedence that falls out for free: because
variables are consulted before the registry, a local parameter named `square`
cleanly shadows a global `fn square`.

### Scope: what we deliberately did NOT build

- CLOSURES -- a function that remembers the local variables from where it was
  defined. That needs the scope STACK replaced with reference-counted
  environment chains, and there is nothing to capture yet (no nested fns). Its
  own later topic.
- ANONYMOUS functions / LAMBDAS -- function literals with no name. Needs real
  grammar changes. Also later.

So this is "first-class VALUES," honestly not "closures."

### Files
- src/interpreter/eval.rs -- Value::Function; Display/as_int/as_bool/type_name
  arms; the Identifier fallback and the call-target resolution. No front-end
  change (the grammar already parsed `let f = fib` and `f(x)`).

### Status
Functions are first-class values. 150 passing tests (6 new). Three features in
a row -- str, strings' concat paths, and this -- landed in the evaluator alone,
a sign the front end was factored well.

---

## 28. Modulo (`%`) -- a full-stack operator

The last three features (str, string operators, first-class functions) all
lived entirely in the evaluator. `%` is the opposite: a small operator that
touches EVERY phase of the pipeline. It is the clearest reminder of how one
character of syntax flows from raw text all the way to execution.

### One character, four phases
- LEXER: `%` becomes a `Percent` token (a single-character operator, like `+`).
- AST: a new `BinaryOp::Modulo`.
- PARSER: `%` is handled in `parse_term`, the SAME rule as `*` and `/`.
- EVALUATOR: a `(Modulo, Int, Int)` dispatch arm, with a `% 0` guard.

### Precedence is just placement

There is no precedence table in Rynix -- the grammar's LAYERS are the
precedence. By adding `%` to `parse_term` (where `*` and `/` live) rather than
`parse_additive` (where `+` and `-` live), `%` automatically binds tighter than
`+`. So `7 + 10 % 3` parses as `7 + (10 % 3)` = 8, and `20 % 7 % 4` as
`(20 % 7) % 4` (left-associative, like the other term operators).

### Remainder, not floored modulo

Rynix's `%` uses Rust's native `%`: the REMAINDER, whose sign follows the
DIVIDEND. So `-7 % 3 == -1` (not 2). This is what C, Java, and Rust do, and it
is the honest choice for us because it agrees with our truncating `/`:
`a == (a / b) * b + (a % b)` holds. (Python's floored modulo, where the sign
follows the divisor, would be inconsistent with how our `/` already rounds
toward zero.) `% 0` is a runtime error, exactly like `/ 0`.

### The compiler, again

Adding `BinaryOp::Modulo` made `op_symbol`'s `match` non-exhaustive until a `%`
arm was added -- the same exhaustiveness nudge we have seen at every type/op
addition.

### Files
- src/lexer/token.rs -- the Percent token kind.
- src/lexer/lexer.rs -- tokenize `%`.
- src/parser/ast.rs -- BinaryOp::Modulo.
- src/parser/parser.rs -- parse `%` in parse_term.
- src/interpreter/eval.rs -- the Modulo dispatch arm + op_symbol entry.

### Status
Modulo works across the whole pipeline. 158 passing tests (8 new: one per phase
plus the sign, by-zero, and type-error cases). FizzBuzz and primality checks
are now writable Rynix.

---

## 29. A REPL (and reshaping the driver)

Every feature until now changed the LANGUAGE -- the lexer, parser, or
evaluator. The REPL changes the DRIVER: the host program in main.rs that uses
the language. It is a Read-Eval-Print Loop: show a prompt, read a line, run it,
print the result, repeat.

    rynix> let x = 5
    rynix> x * x
    25

### The real problem: persistent state

`run()` builds a FRESH `Env` every call and discards it. That is fine for
running a whole file, but wrong for a REPL: `x` defined on one line must still
exist on the next. So the REPL cannot call `run()` per line.

The fix is a `Session`: a struct in eval.rs that owns ONE `Env` and exposes a
`run(program)` that evaluates each input INTO that same Env. State persists
because the Env is reused instead of rebuilt.

`Session` HAS to live in eval.rs, because it reaches into `Env`'s private
fields (the output buffer, the function registry). That is the encapsulation we
set up long ago paying off: the REPL cannot poke at the Env from outside and
corrupt it; it must go through a proper, checked entry point.

### A subtlety: the output buffer

Because the Env now lives across inputs, its `print` buffer would otherwise
ACCUMULATE every line's output forever. So `Session::run` clears the buffer at
the start of each input and takes just that input's output at the end. (`run`,
which builds a throwaway Env, never had to think about this.)

### The loop itself

In main.rs: print `rynix> `, read a line, and
- end-of-input (Ctrl+Z / Ctrl+D) or `exit`/`quit` -> leave;
- empty line -> skip;
- otherwise lex/parse/eval into the Session, print what it printed, then ECHO
  the last expression's value (so `2 + 3` shows `5` without `print`);
- an error prints the message and the loop KEEPS GOING -- a typo must not end
  the session.

How does the loop know which `cargo run` the user meant? By argument count:
no file argument -> REPL; one file argument -> run that file (unchanged).

### Testing something interactive

The loop reads a terminal, so it cannot be unit-tested. But `Session` CAN:
feed it two inputs in a row and assert that state persists, that output does
not leak between inputs, and that a bad input leaves the session usable. The
thin stdin loop stays a manual smoke test (like the file runner).

### Why error recovery just works

A line that errors keeps the loop alive AND leaves the Env uncorrupted --
because every scope we ever push gets popped even on error (exec_scoped_block,
leave_call). Groundwork from the scoping and function work pays off exactly
here.

### Files
- src/interpreter/eval.rs -- the `Session` type + its tests.
- src/main.rs -- argument dispatch (REPL vs file) and the loop.

### Status
Rynix is now interactive. 163 passing tests (5 new). This completes the five
features planned for this stretch: strings, str(), first-class functions,
modulo, and the REPL.

---

## 30. Boolean equality

A small gap we kept deferring: `==` and `!=` worked on numbers and strings but
not booleans, so `true == false` was a type error. Because our binary operator
dispatches on (operator, operand types), the fix is just two more arms:

    (Equal,    Bool(a), Bool(b)) => Bool(a == b),
    (NotEqual, Bool(a), Bool(b)) => Bool(a != b),

Now you can compare booleans and, usefully, the RESULTS of comparisons:
`(1 < 2) == (3 > 2)` is `true`. Cross-type comparison stays strict -- `1 == true`
is still a type error, because there is no arm for mixed types and it falls to
the catch-all. This is the payoff of type-dispatch again: extending an operator
to a new type is additive, never a rewrite.

---

## 31. len() -- measuring a value

`len(s)` returns the number of CHARACTERS in a string: `len("hello")` is 5.
Like `str()`, it is a builtin -- a guard at the top of the Call arm, with no
front-end change.

Two small decisions:
- It counts CHARACTERS, not bytes (`s.chars().count()`), so `len("a\tb")` is 3
  and a multi-byte character counts as one. That matches what a user sees.
- Wrong type is a clear error: `len(42)` reports "len expects a string, found a
  number" (reusing the `type_name` helper from the operator errors). Arity is
  checked too.

`len` only measures strings today. It is deliberately the same shape we will
reuse for ARRAYS next -- `len([1, 2, 3])` will slot in as one more match arm,
the way string concatenation and now len were each one arm.

---

## 32. Arrays -- the first compound type

Arrays are Rynix's first value that HOLDS other values, and the thing that
makes it usable for real DSA work. Built in two steps today: build (literals)
and read (indexing). Like modulo, this was full-stack -- every phase changed.

### The value
`Value::Array(Vec<Value>)`. Because an array holds `Value`s, two things come
for free: arrays NEST (`[[1, 2], [3, 4]]` is just arrays inside an array), and
EQUALITY is structural (Rust compares `Vec`s element by element, recursively).
Arrays are heterogeneous -- `[1, "two", true]` is fine -- because Rynix only
type-checks operations, not storage.

### Literals (new grammar)
`[e1, e2, ...]` in the parser's `factor` rule: consume `[`, parse
comma-separated expressions until `]`; empty `[]` allowed; no trailing comma.
Elements are expressions, evaluated when the literal runs, so `[x, x + 1]`
works.

### Printing
A top-level string prints bare (`hi`), but INSIDE an array we quote it:
`[1, "hi", true]`. Otherwise `[1, hi]` would be ambiguous -- is `hi` a string
or a variable? The array's Display quotes string elements and defers to normal
Display for everything else (so nested arrays and their strings format too).

### Indexing (a new postfix layer)
`a[i]` is a POSTFIX operator. In the grammar it sits between `unary` and
`factor`:

    unary   -> "-" unary | postfix
    postfix -> factor ("[" expression "]")*

So it binds very tightly and CHAINS: `m[1][0]` is `(m[1])[0]`, and it applies
to any factor, even a literal -- `[10, 20][1]` is 20.

Indexing fails loud, by the decisions we made:
- out-of-bounds -> a runtime error ("index 5 out of bounds for array of length
  3"), never a silent default;
- the index must be an INTEGER (`a[true]` is a type error);
- NO negative indices (`a[-1]` is just out of bounds);
- array-only for now (string character indexing isn't in).

### What extended for free
`len` grew one arm (`Array(items) => items.len()`), and `== / !=` grew two
(structural). The same additive pattern as every type we have added.

### Deferred (next step)
Element ASSIGNMENT (`a[i] = x`) and `push` -- arrays are READ-ONLY so far. Also
string indexing, and negative indices, if we ever want them.

### Files
- src/lexer/token.rs, src/lexer/lexer.rs -- `[` `]` tokens.
- src/parser/ast.rs -- Expr::Array and Expr::Index.
- src/parser/parser.rs -- array literals in factor; indexing in a new postfix rule.
- src/interpreter/eval.rs -- Value::Array; Display; literal + index evaluation;
  len and equality arms.

### Status
Arrays build, nest, print, measure, compare, and index. 185 passing tests
(15 new across the two steps). Rynix can now hold and read collections -- the
groundwork for real algorithms.

---

## 33. Mutable arrays -- element assignment and push

Yesterday arrays could be built and read. Today they became MUTABLE: you can
change an element and append. This is the write half, and it is the first time
Rynix changes PART of a compound value in place.

### The obstacle, and get_mut

Our `Env::get` CLONES the value out (so a variable read hands back a copy).
You cannot mutate through a copy. So mutation needed a second door:

    fn get_mut(&mut self, name: &str) -> Option<&mut Value> { ... }

It returns a MUTABLE reference to the stored value, so we can poke one array
element or push onto the Vec without rebuilding the whole array.

### Element assignment: generalized assignment

`a[i] = x` is just assignment with a richer left-hand side. The left of `=`
used to be only a variable name; now a statement also accepts an INDEX target.
The parser already knew how to parse `a[i]` (the Index expression), so a
statement simply checks for a trailing `= value` and, if the target is an
index into a named variable, builds an IndexAssign.

One detail the borrow checker forces: evaluate the index and the new value
FIRST, then take the `&mut` to the array -- you cannot evaluate expressions
while holding the mutable borrow.

Scope: single-level only (`a[i] = x`, `a` a variable). Nested `m[0][1] = x`
needs recursive mutable navigation into the inner array and is deferred.

### push: a mutating special-form

`push(a, x)` appends in place and returns the new length. Unlike `str`/`len`
(which take values), push's FIRST argument must be a plain array VARIABLE:

    push([1, 2], 3)   ~ error: push's first argument must be an array variable ~

That restriction is the honest consequence of our value model. Values are
copied, so to actually grow the array the user sees, push must mutate THAT
variable -- it reaches it by name via get_mut. Appending to a throwaway
expression would change a copy no one keeps, so we forbid it.

### The payoff

With element assignment and push, real algorithms are writable. A bubble sort
-- swap adjacent out-of-order elements, pass after pass -- now runs in Rynix
and prints a sorted array. That is the whole point of a compound type.

### Files
- src/parser/ast.rs -- Stmt::IndexAssign.
- src/parser/parser.rs -- a statement checks a parsed expression for a trailing
  `= value`, producing an element assignment when the target is an index.
- src/interpreter/eval.rs -- Env::get_mut; the IndexAssign execution; the push
  builtin.

### Status
Arrays are complete: build, read, assign, append, measure, compare. 193 passing
tests (8 new). Rynix can now express real DSA-level programs.

---

## 34. Making Rynix hard to break

Every test passed, yet a few small programs still crashed Rynix or gave wrong
answers. Tests only cover the cases we thought of. So before v1.0 we went
looking for the ones we had not.

### Integer overflow

An i64 cannot hold more than 9223372036854775807. In a debug build Rust panics
when `a + b` goes past that, which killed the whole interpreter. (A release
build is worse: it silently wraps around to a negative number.)

Rust has a checked version of each operation that returns an Option:

    a.checked_add(b)   // Some(sum), or None if it does not fit

We turn None into the error "integer overflow". The less obvious cases are in
negation, division and remainder. The smallest i64 has no positive partner, so
`-m`, `m / -1` and `m % -1` all overflow when m is that number.

### Newlines

The lexer skips newlines, so the parser could not see where a line ended:

    let y = x
    -3              ~ was read as: let y = x - 3 ~

That gives a wrong answer with no error, the worst kind of bug. Arrays made it
easier to hit, because a line starting with `[` looked like an index.

The rule now: a statement ends at the end of its line. An operator, `[` or `(`
at the start of a line does not continue the line above. The expression carries
on only inside ( ) or [ ], or when the line ends with an operator.

    let total = a +
        b                     ~ fine: the line ended with + ~
    let total = (a
        + b)                  ~ fine: inside brackets ~

We did not need a newline token. Every token already stores its line, so the
parser compares the current token's line with the previous token's line. It also
counts open brackets, and ignores newlines while that count is above 0.

One thing to watch: `+ b` on its own line is an error, but `- b` is legal,
because it is a valid statement (negative b). Its value is just thrown away.

### Recursion

A tree-walking interpreter uses Rust's own call stack: one Rynix call becomes
many nested Rust calls (exec_block, exec, eval, eval, ...). In a debug build
with a 1 MB stack, the usual size on Windows, Rynix died after about 44 nested
calls. A stack overflow is not an Err we can catch. It ends the process.

The fix has two halves, and each needs the other:
- main runs the interpreter on a thread with a 512 MB stack;
- Env counts active calls, and at 2000 we return a normal error.

The first try was a limit of 5000. Measuring a function with deeply nested
blocks showed it using 501 MB of the 512, so we lowered it to 2000, which uses
197 MB. Measure limits, do not guess them.

The counter goes up in enter_call and down in leave_call. leave_call runs even
when the body fails, so the REPL keeps working after runaway recursion.

### Files
- src/interpreter/eval.rs -- int_result, call_depth, MAX_CALL_DEPTH, STACK_SIZE.
- src/parser/parser.rs -- nesting and at_line_start.
- src/main.rs -- the interpreter thread.

### Status
205 passing tests (12 new). Still open before v1.0: print output that only
appears at the end, and runtime errors with no line number.

---

## 35. Talking to the user: print, input() and int()

### print, right away

print used to push each line into a buffer, and main showed the buffer when the
program ended. Two things were wrong with that. A long program looked frozen,
and a runtime error threw away everything printed before it. input() would also
have been unusable, because its prompt would appear after the program ended.

Now print writes to the screen at once. The buffer was there for a good reason,
though: tests need to check what was printed. So Env has a `capture` flag, and
only the tests turn it on.

This also made `run` pointless. It was a near copy of Session::run, so it is
gone, and files and REPL lines now go through the same code.

### input() always returns a string

    let name = input("Name? ")
    let age = int(input("Age? "))

If input() returned a number whenever the text looked like one, the type would
depend on what the user typed. `input("Name? ") + "!"` would work for Sam and
fail for 42. It is the same reasoning that made `"n = " + 5` an error:
conversions should be visible in the code.

Two details:

- The prompt has no newline after it, and Rust holds such output back. We call
  flush() so the prompt shows before the program starts waiting.
- read_line keeps the line ending, which is \r\n on Windows. We remove it, or
  every string would end in invisible characters.

### int() refuses to guess

int("42") is 42, and int(" 42 ") works too. int("abc") and int("3.5") are
errors. Returning 0 would hide the mistake and give wrong answers later on.

### Builtins got their own function

There are now five: str, int, len, push and input. They used to be a row of
`if` blocks inside eval. They now live in call_builtin, with one match arm each.

A call checks builtins first, so `fn len(x) { ... }` was accepted and then never
called. Defining a function with a builtin's name is now an error.

### Files
- src/interpreter/eval.rs -- capture and typed in Env, read_line, BUILTINS and
  call_builtin.
- src/main.rs -- files and REPL lines both use run_source.
- examples/numbers.ryx -- reads numbers, prints the total and the largest.

### Status
213 passing tests (8 new). Still open before v1.0: runtime errors with no line
number.

---

## 36. Errors that point at the problem

Before today a runtime error was only a sentence. Now every error, from any
phase, shows the file, the line, the column and the exact spot:

    error: index 3 out of bounds for array of length 3
     --> marks.ryx:4:17
      |
    4 |     print marks[i]
      |                 ^

### Why the position was missing

The lexer always knew the line and column of each token. The parser then built
the tree and threw them away, so the evaluator had nothing to report. The
information has to travel the whole way:

    token (line, column)  ->  tree node (pos)  ->  error (message, pos)

### One wrapper instead of many fields

Expr used to be an enum. Adding a position to each of its variants would have
meant the same field ten times. Instead the enum is now called ExprKind, and
Expr is a small struct around it:

    pub struct Expr {
        pub kind: ExprKind,
        pub pos: Pos,
    }

Two expressions compare equal when their kinds are equal, whatever their
positions. That is why we wrote PartialEq by hand rather than deriving it: the
parser tests compare trees, and where a tree was written should not matter.

### Which spot to point at

One expression can cover a whole line, so each error needs a decision:

- `a / 0` points at the operator, because the operation is what failed.
- `marks[i]` out of bounds points at the index, not at the array.
- `len(5)` points at the argument. `len()` points at the call.
- `if x + 1 { }` points at the start of the condition.
- A missing token at the end points just after the last real token, not at the
  blank lines below it.

### Small helpers do not need to know

as_int, as_bool and check_index still return a plain String error. They have no
idea where they are in the program, and they should not. The caller knows, so
the caller adds the position:

    let i = at(index.start(), check_index(i, items.len()))?;

The `?` operator then passes the full error up, as before.

### Naming tokens the way the user typed them

The parser used to print Rust's own names: "expected RightParen, found Print".
Now it says "expected ')', found 'print'". TokenKind implements Display, the
trait behind `{}`. `{:?}` uses Debug, which is meant for us, not for users.

### Two details in the drawing

- Tabs before the caret are kept as tabs. If they became single spaces, the
  caret would drift left on any line indented with tabs.
- In the REPL, a function typed on line 1 can fail on line 9. So the REPL keeps
  everything typed so far and numbers it like the lines of one file.

### Files
- src/error.rs -- new: Pos, Error, fail, at and render.
- src/lexer/token.rs -- pos() and Display. src/lexer/lexer.rs -- new errors.
- src/parser/ast.rs -- Expr and ExprKind. src/parser/parser.rs -- fills in pos.
- src/interpreter/eval.rs -- a position on every runtime error.
- src/main.rs -- renders errors for files and for the REPL.

### Status
228 passing tests (15 new). All that is left before v1.0 is the polish pass.

---

## 37. Version 1.0

### Trying to break it first

Unit tests check what we thought of. A bug hunt looks for what we did not, so
before the release about 35 strange programs went through Rynix. Three findings
were worth fixing:

- **An invisible character.** Some Windows editors put a byte order mark (BOM)
  at the start of a file. It cannot be seen, so the error said "unexpected
  character" and pointed at nothing. run_file now removes it.
- **`fn f(a, a)` was accepted.** The second value silently replaced the first.
  It is now an error that points at the second `a`.
- **`for` gave a confusing error.** The lexer has always reserved `for` and
  `const`, but the parser has no rule for them, so it said "expected a value,
  found 'for'". Now it says "'for' is reserved but not supported yet".

One problem stays, written down as a known limit: a single expression with
about 200,000 chained operators still crashes. Each operator is one level deeper
in the tree, and eval recurses once per level. Nobody writes that by hand, but
"known and written down" is different from "unknown".

### Unit tests and end-to-end tests

Every test so far called Rust functions inside the crate. None of them checked
main.rs: reading a file, the exit code, or what goes to stderr.

Cargo treats files in tests/ differently. Each one is a separate program that
only sees the finished result. tests/examples.rs uses that to run the real rynix
binary on real files:

    Command::new(env!("CARGO_BIN_EXE_rynix"))

Cargo fills in that path at compile time, after building the program. The tests
run every example and check its output, so an example can no longer break
without us noticing.

### What 1.0 means

It does not mean finished. It means that what is there works, is tested, and is
described honestly, including what is missing.

### The road here

    source -> lexer -> tokens -> parser -> tree -> interpreter -> output

- Lexer: characters become tokens, and each token knows its position.
- Parser: one function per precedence level, so the grammar decides what binds
  tighter.
- Interpreter: walks the tree. Types decide what an operator does, a stack of
  scopes holds variables, and a Flow signal carries `return` out of loops.
- Errors: positions travel from the token to the tree to the message.

### Files
- src/main.rs -- ignores a BOM.
- src/parser/parser.rs -- repeated parameters, reserved words.
- tests/examples.rs -- new, end-to-end tests.
- examples/bubble_sort.ryx -- new.

### Status
238 passing tests (10 new). Version 1.0.0.

---

## 38. for loops

    for i in 0..n { ... }       ~ 0, 1, ... n - 1 ~
    for x in nums { ... }       ~ each element ~

With `while`, a counter needs three separate pieces: the `let`, the condition
and `i = i + 1`. Forgetting the last one gives an infinite loop. `for` puts all
three in one place.

### Four decisions

- **One form for ranges and arrays.** C-style `for (i = 0; i < n; ...)` needs
  semicolons, and Rynix has none.
- **The end is not included.** `0..len(a)` is then exactly the valid indexes.
- **The loop uses a copy of the array.** `for x in a { push(a, x) }` ends. This
  is the same rule as assigning an array or passing it to a function.
- **The loop variable is local to each round.** It is gone after the loop, and
  assigning to it does not change how many rounds there are.

### A range is not a value

`let r = 0..5` is an error. The `..` is read only by parse_for_statement. That
keeps ranges out of printing, equality, len() and every other place that handles
values. In the tree it is a small enum:

    pub enum Items {
        Range(Expr, Expr),
        Each(Expr),
    }

Both ends are full expressions, so `0..n - 1` means `0..(n - 1)` with no
precedence rule for `..` at all.

### Iterators

A range and an array are different things, but the loop does the same with both:
take the next value, run the body. Rust's Iterator trait says exactly that, so
one function handles both:

    fn exec_for(name: &str, values: impl Iterator<Item = Value>, ...)

A Rust range produces numbers one at a time. `for i in 0..9000000000000000000`
starts at once and uses no extra memory, because no list is ever built.

### Clean up before passing the error on

    let result = exec_block(body, env);
    env.pop_scope();
    if let Flow::Return(v) = result? {

The `?` comes after pop_scope. With `exec_block(body, env)?` an error would skip
the pop, and in the REPL the loop variable would still exist on the next line.

### Files
- src/lexer/token.rs, src/lexer/lexer.rs -- `in` and `..`.
- src/parser/ast.rs -- Stmt::For and Items.
- src/parser/parser.rs -- parse_for_statement.
- src/interpreter/eval.rs -- exec_for.
- examples/bubble_sort.ryx -- uses for loops.

### Status
254 passing tests (16 new). Next: `break` and `continue`.

---

## 39. break and continue

`break` leaves the innermost loop. `continue` skips to its next round.

### Two more signals

`return` already had to travel out of nested blocks, and it did so as a value of
the Flow enum. `break` and `continue` travel the same way. They only stop
earlier:

    enum Flow {
        Normal(Option<Value>),
        Return(Value),      // stops at the call
        Break,              // stops at the nearest loop
        Continue,           // stops at the nearest loop
    }

An `if` passes on anything that is not Normal. That matters, because `break` is
nearly always inside an `if`. The loop is where the signal ends:

    match result? {
        Flow::Return(v) => return Ok(Flow::Return(v)),
        Flow::Break => break,
        Flow::Normal(_) | Flow::Continue => {}
    }

`continue` needs no code of its own in the loop. The block has already stopped
early, so all that is left is to start the next round. Scopes need nothing new
either, since every block pops its own scope on the way out.

### Catching a misplaced break before running

The parser counts how many loops it is inside. `break` with a count of 0 is an
error, even in code that would never run. Like the repeated parameter
check, it is about what a program means rather than how it is written. A type
checker does the same kind of work on a larger scale.

One case is easy to miss:

    while true {
        fn f() { break }
    }

The `break` is inside the loop on the page, but f can be called from anywhere.
So parse_function sets the count to 0 for its body and puts the old value back
afterwards. std::mem::replace does both in one step: it stores the new value
and returns the old one.

### unreachable!

Session::run and the call code can never receive a Break, because the parser
stops it. Rust still wants every case handled, so those arms say unreachable!.
It documents the promise, and would fail loudly if the parser ever broke it.

### A trap for users

    while i < 10 {
        if i == 5 { continue }
        i = i + 1
    }

This never ends. `continue` skips `i = i + 1` as well, so i stays 5. A `for`
loop does not have this problem, because it moves on by itself.

### Files
- src/lexer/token.rs, src/lexer/lexer.rs -- the two keywords.
- src/parser/ast.rs -- Stmt::Break and Stmt::Continue.
- src/parser/parser.rs -- counts loops.
- src/interpreter/eval.rs -- the two Flow signals.
- examples/primes.ryx -- new.

### Status
264 passing tests (10 new). Version 1.1.0. Next: closures and lambdas.
