In Rust, privacy plus smart constructors enforce representation invariants **by convention**. In Rattle, types carry **machine-checked invariants** and **mathematical models**:

```rattle
#[derive(Drop)]
pub struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },
}

impl Model for Even {
    ghost Value = { ℕ };
    ghost Even = { λ n. n };
}
```

### How `ghost` Fields and `Model` Work Together

1. **Zero-byte `ghost` invariant**: `even` occupies **0 bytes** at runtime. Every constructor or mutation of `Even` must prove `n % 2 ≡ 0`, and every consumer automatically receives that fact!
2. **Clean contracts via `Model`**: Instead of exposing private field `self.n`, contracts view an `Even` directly as its `Value` (`ℕ`), so `Even::new()` simply promises `ensures { result ≡ 0 }`.
