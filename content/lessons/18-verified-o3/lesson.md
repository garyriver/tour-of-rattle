Most verified compilers either target C or sacrifice aggressive optimizations. Rattle includes a **self-hosted, formally verified `-O3` backend** competitive with LLVM `-O3`, proved against an operational model of **x86-64 TSO** and **Linux**.

### Proofs Unlock Cleaner Machine Code

Look at `dot4` below:

1. `requires { (4 ≤ length a.now) × (4 ≤ length b.now) }` proves all **eight slice accesses** (`a[0..4]`, `b[0..4]`) are in bounds.
2. Widening products to `u64` before summing proves **none of the multiplications or additions overflow** (`4 * 255 * 255 = 260,100 < 2^64`).
3. Open the **x86-64 O3 ASM** tab below: there are **zero `cmp`/panic bounds-check branches**—just straight-line loads and arithmetic!
