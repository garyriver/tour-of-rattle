By default, AnTT is **constructive** and accepts **zero axioms**. Nothing in `specs/` or `proofs/` can smuggle in `sorry`, `admit`, or `unsafeCoerce`.

When a proof genuinely relies on an external assumption, Rattle tracks it **all the way to the top-level Verdict**:

1. **Classical axioms**: Passing `--axiom Prim.Axiom.lem` (or `axioms = ["Prim.Axiom.lem"]` in `BUILD.bazel`) unlocks the **Law of Excluded Middle** (`P ⊎ ¬P`), and prints `Prim.Axiom.lem` in the final verdict.
2. **Foreign C/Rust functions (`extern "C"`)**: A foreign function's `requires`/`ensures` contract cannot be proved by Rattle, so Rattle records that contract as an **explicit axiom** in the caller's verdict (and withholds the standalone machine-code theorem for foreign objects).
