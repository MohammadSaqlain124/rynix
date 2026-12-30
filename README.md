# Rynix

A small programming language I am building from scratch in Rust, with a
hand-written lexer, parser and interpreter and no external libraries.

The aim is a language you can write real algorithms in, with clear error
messages. Today it is an interpreter with strict types that are checked
while the program runs. Static type checking and a bytecode compiler are
planned, not built.

**Status:** version 1.1. A working tree-walking interpreter: arithmetic
(incl. modulo), variables, mutation, booleans, comparisons, `if`/`else`, `while` and `for` loops with `break` and `continue`, `print`, block scoping,
functions (first-class — values you can pass and return) with recursion,
strings, mutable arrays, and `str()`/`int()`/`len()`/`push()`/`input()`
builtins. Runs `.ryx` files or an interactive REPL. Errors show the exact line
and column.
See [`docs/DESIGN.md`](docs/DESIGN.md) for the language design and
[`docs/NOTES.md`](docs/NOTES.md) for the build journal.

## Run a program

Rynix runs `.ryx` source files:

```bash
cargo run -- examples/fib.ryx
```

See the [`examples/`](examples/) folder for starter programs
(`factorial.ryx`, `fib.ryx`, `sum.ryx`, `bubble_sort.ryx`, `primes.ryx`, and `numbers.ryx`,
which reads input).

Or start the interactive REPL — run with no file argument:

```bash
cargo run
```

State persists across lines, and bare expressions are echoed:

```
rynix> let x = 5
rynix> x * x
25
rynix> exit
```

## Example

```
fn fact(n) {
    if n <= 1 {
        return 1
    }
    return n * fact(n - 1)
}
print fact(5)              ~ 120 ~
print "half" + "baked"     ~ strings concatenate ~
print "fact(5) = " + str(fact(5))   ~ str() converts the number ~

fn apply(f, x) { return f(x) }
print apply(fact, 5)       ~ 120 — functions are first-class ~
print 17 % 5               ~ 2 — modulo ~

let nums = [10, 20, 30]
print nums[1]              ~ 20 — arrays ~
nums[0] = 99               ~ arrays are mutable ~
push(nums, 40)             ~ append ~
print nums                 ~ [99, 20, 30, 40] ~

for i in 0..3 {            ~ 0, 1, 2: the end is not included ~
    print i
}
for x in nums {            ~ or go through an array ~
    if x == 30 { break }   ~ leave the loop early ~
    print x
}
```

## Errors

Every error points at the exact spot:

```
error: index 3 out of bounds for array of length 3
 --> marks.ryx:4:17
  |
4 |     print marks[i]
  |                 ^
```

## How it works

```
source -> lexer -> tokens -> parser -> syntax tree -> interpreter -> output
```

| Path | What is in it |
|---|---|
| `src/lexer/` | turns text into tokens |
| `src/parser/` | turns tokens into a syntax tree |
| `src/interpreter/` | walks the tree and runs it |
| `src/error.rs` | positions, and drawing an error with its caret |
| `src/main.rs` | the file runner and the REPL |

## Known limits

- No floats, maps or closures yet.
- Arrays are copied when assigned or passed to a function, so a function
  cannot change its caller's array.
- An error shows where it happened, but not the chain of calls that led there.
- Recursion stops at 2,000 nested calls.

## Test

```bash
cargo test
```

There are 255 unit tests, plus 9 tests that run the real program on real files,
including everything in `examples/`.

## Author

Mohd Saqlain Hussain

## License

MIT, see [`LICENSE`](LICENSE).
