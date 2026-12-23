Because Rattle forbids aliasing mutable references, contracts talk about references as **pure mathematical values** without pointer-aliasing boilerplate:

- **Shared borrow (`x: &T`)**: `x.now` is the value currently borrowed.
- **Mutable borrow (`x: &mut T`)**:
  - `x.old` is the value **when the call begins**.
  - `x.new` is the value **when the borrow ends**.
- **Conjunction (`×`)**: Joins multiple postcondition facts: `(a.new ≡ b.old) × (b.new ≡ a.old)`.

Look at `transfer` below: its contract proves **conservation of funds** (`from_acct.new + to_acct.new ≡ from_acct.old + to_acct.old`) and exact balance updates in 6 lines of safe code.
