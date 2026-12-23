A loop forgets everything about earlier turns **except what its invariant states**.

In `proofs/Invariants.antt`, a `for &x in items` loop exposes `now.x-iterator`: the list of elements **still waiting to be visited**.

Look at the classic accumulator pattern for counting zeros:

```antt
loop-x = λ now.
  (now.count + zeros now.x-iterator ≡ zeros now.items.now)
  × (zeros now.items.now ≤ length now.items.now);
```

- **On entry**: `now.count = 0` and `now.x-iterator = now.items.now`, so both sides equal `zeros items`.
- **Each turn**: `now.x-iterator` peels off `x ∷ rest`, transferring `1` (if `x == 0`) into `now.count`.
- **On exit**: `now.x-iterator = []`, so `zeros [] = 0`, leaving `now.count ≡ zeros items`!
- Notice also that `for` loops over slices automatically prove termination by the decreasing length of `x-iterator`.
