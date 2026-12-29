# Rynix

A statically-typed, diagnostics-first programming language with a
hand-written compiler, written in Rust.

Rynix is designed to be a language you can write real algorithms in — up
to DSA level — with best-in-class error messages and time/space
complexity treated as a first-class concern.

**Status:** early development (v0.9) — a working, Turing-complete
tree-walking interpreter: arithmetic (incl. modulo), variables, mutation, booleans,
comparisons, `if`/`else`, `while` loops, `print`, block scoping,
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
(`factorial.ryx`, `fib.ryx`, `sum.ryx`, and `numbers.ryx`, which reads input).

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

## Test

```bash
cargo test
```

## License

MIT
