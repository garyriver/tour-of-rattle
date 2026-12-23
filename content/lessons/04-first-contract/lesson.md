A **contract** states what a function assumes (`requires`) and what it promises (`ensures`).

```rattle
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
```

### Reading an `ensures` Clause

- The expression inside `{ ... }` is an **AnTT proposition**. It exists only at verification time and adds **zero runtime cost**.
- `result` names the return value.
- Unsigned integers (`u8..u64`, `usize`) appear in contracts as mathematical natural numbers (`ℕ`).
- AnTT applies functions by juxtaposition: `specs.larger x y` means `specs::larger(x, y)`.
- `≡` is propositional equality ("is equal to"), not `==` (which returns a `Bool`).
- `#[total]` proves both **no panics** and **termination**.
