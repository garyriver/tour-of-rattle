AnTT combines a small cubical kernel with fast proof-producing tactics:

| Tactic | What It Solves |
|---|---|
| `refl` | Definitional equality (when both sides compute to the same normal form) |
| `omega` | Linear arithmetic over `ℕ` and `ℤ` (`<`, `≤`, `+`, `-`, constants) |
| `cc` | Congruence closure over uninterpreted functions and equalities |
| `simp L` | Conditional term rewriting using equation ruleset `L` |
| `grind_qf` | Quantifier-free arithmetic + congruence + case splits from known facts |
| `grind L` | Full search instantiating quantified lemmas from ruleset `L` |

### Tactics Do No Induction

In AnTT, `0 + x` computes to `x` (if `+` splits on its first argument), whereas `x + 0` is **stuck** on variable `x`. Tactics never guess induction—instead, you prove recursive facts by pattern matching in `proofs/Lib.antt` and add them to `default_tactic`.
