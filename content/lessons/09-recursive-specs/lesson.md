In Rattle contracts, both `Vec<T>` and `[T; N]` appear as **mathematical lists** (`List T`).

While `small` in `src/main.rt` mutates a heap-allocated `Vec<u32>` in a `for` loop, its specification `below` in `specs/Lib.antt` is a two-line structural recursion on `List ℕ`:

```antt
abbrev pub below : ℕ → List ℕ → List ℕ
below _ [] = []
below limit (x ∷ rest) = cond (ltb x limit) [ x ] [] ++ below limit rest
```

### Why Functional Models Shine

Callers of `small` never care *how* `kept` grew in memory—they get the pure equation `result ≡ specs.below limit items.now`, which composes effortlessly across functions.
