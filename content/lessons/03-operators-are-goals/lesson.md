In Rust, `a + b` can wrap in release builds and `xs[i]` inserts a runtime bounds check that panics.

In plain Rattle, **nothing checks arithmetic or indexing at runtime**. Instead, every partial operator generates a **compile-time proof obligation**:

| Expression | Proof Obligation |
|---|---|
| `a + b`, `a - b`, `a * b` | Result fits in the target integer range (no overflow/underflow) |
| `a / b`, `a % b` | `b != 0` (and no signed `MIN / -1` overflow) |
| `xs[i]` | `i < length xs.now` |
| `n as u8` | `n` fits inside `0..=255` |

Notice how `midpoint` widens `a` and `b` to `u16` before adding. Because `255 + 255 = 510 < 65536`, and `510 / 2 = 255 < 256`, the default `auto` tactic discharges both the `+` overflow goal and the `as u8` cast goal automatically!
