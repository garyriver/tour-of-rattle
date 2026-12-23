When `default_tactic` cannot close a goal on its own, Rattle's workflow is interactive:

1. **Inline assertions (`prove! { P };`)**: States an intermediate fact once inside a function body. It adds a goal named `prove`, and every subsequent step in that function receives `known.prove`, at **zero runtime cost**.
2. **Proof holes (`?`)**: In `proofs/Lib.antt`, write `?` for any proof you haven't finished yet. The compiler prints:
   - The exact generated goal name (such as `half_sum-prove-goal`),
   - Every hypothesis in `known` (with its unfolded type), and
   - The exact target proposition after `⊢`.
