# Rynix

A statically-typed, diagnostics-first programming language with a
hand-written compiler, written in Rust.

Rynix is designed to be a language you can write real algorithms in — up
to DSA level — with best-in-class error messages and time/space
complexity treated as a first-class concern.

**Status:** early development (v0.6) — a working, Turing-complete
tree-walking interpreter: arithmetic, variables, mutation, booleans,
comparisons, `if`/`else`, `while` loops, `print`, and block-scoped
variables. Next: functions. See [`docs/DESIGN.md`](docs/DESIGN.md) for the
language
design and [`docs/NOTES.md`](docs/NOTES.md) for the build journal.

## Example

```
let i = 1
while i <= 3 {
    print i * i
    i = i + 1
}
~ prints 1, 4, 9 ~
```

## Build & run

```bash
cargo run
```

## Test

```bash
cargo test
```

## License

MIT
