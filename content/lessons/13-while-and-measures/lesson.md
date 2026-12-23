Unlike `for x in slice`, a `while` or `loop` can run forever unless you supply a **decreasing natural-number measure** in `proofs/Invariants.antt`:

```antt
abbrev pub find {𝓁} : find-given {𝓁, _}
find = record {
  loop-i = λ now. (j : ℕ) → j < now.i → get_elem? now.items.now j ≢ Some now.key;
  loop-i-measure = λ now. length now.items - now.i;
}
```

### Two Halves of Total Search

1. **Invariant (`loop-i`)**: Every index `j < i` checked so far did **not** contain `key`. If the loop exits at `i == items.len()`, no index anywhere in `items` contains `key` (`ensures miss`).
2. **Measure (`loop-i-measure`)**: `length now.items - now.i` starts non-negative and strictly decreases on `i += 1` while `i < items.len()`, proving `#[total]` termination!
