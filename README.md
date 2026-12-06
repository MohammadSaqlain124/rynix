# Rynix

A statically-typed, diagnostics-first programming language with a
hand-written compiler, written in Rust.

Rynix is designed to be a language you can write real algorithms in — up
to DSA level — with best-in-class error messages and time/space
complexity treated as a first-class concern.

**Status:** early development — a working tree-walking interpreter for
arithmetic, variables, mutation, and booleans (v0.5). Next: comparison
operators, then control flow. See [`docs/DESIGN.md`](docs/DESIGN.md) for
the language design and [`docs/NOTES.md`](docs/NOTES.md) for the build
journal.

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
