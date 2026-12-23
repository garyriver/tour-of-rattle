Welcome to **A Tour of Rattle**.

[Rattle](https://github.com/anthropics/rattle) is Anthropic's experimental, dependently-typed systems programming language. It combines **Rust's ownership model** with **AnTT**, a cubical type-theory proof assistant that verifies programs all the way down to **x86-64 Linux machine code**.

### Starting with `#![dialect(Rust)]`

The fastest way to enter Rattle is the **Rust dialect**. Add `#![dialect(Rust)]` at the top of `src/main.rt`:

- Arithmetic overflow and out-of-bounds indexing panic instead of requiring a proof.
- Custom `struct` and `enum` types can go out of scope automatically.
- `main` defaults to `#[unconfined]`, so it can call `println!` and perform standard I/O.

Even with **zero contracts and zero handwritten proofs**, a proved build (`rattle-run --proved`) still verifies that the program's MIR and compiled binary have **no undefined behavior** (memory safety).
